//! Воспроизведение звука: очередь эффектов, фоновый поток-плеер, громкость
//! и переключатели включения.
//!
//! [`play`] неблокирующ: эффект ставится в очередь, а фоновый поток
//! синтезирует WAV ([`super::synth`]) и отдаёт его системному плееру. Шаги
//! коалесцируются, чтобы при быстрых нажатиях не копилось «хвост» звуков.

use super::presets::{is_step, preset, DEFAULT_VOLUME, Sfx};
use super::synth::render_wav;
use std::collections::VecDeque;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Condvar, Mutex, OnceLock};

/// Размер очереди воспроизведения: сколько звуков максимум ждут плеер.
const QUEUE_CAPACITY: usize = 4;

/// Глобальный выключатель звука (по умолчанию включён).
static ENABLED: AtomicBool = AtomicBool::new(true);

/// Громкость звуковых эффектов (доля 0.0..=1.0, хранится как биты f32).
static SFX_VOLUME: std::sync::atomic::AtomicU32 =
    std::sync::atomic::AtomicU32::new(DEFAULT_VOLUME.to_bits());

/// Громкость фоновой музыки (доля 0.0..=1.0).
///
/// Сейчас музыки в движке нет — громкость хранится вперёд: будущий
/// музыкальный слой ([`set_music_volume`]) уже может на неё влиять, а
/// эффекты её не слышат.
static MUSIC_VOLUME: std::sync::atomic::AtomicU32 =
    std::sync::atomic::AtomicU32::new(DEFAULT_VOLUME.to_bits());

/// Громкость звуков интерфейса (меню и диалоги, доля 0.0..=1.0).
static UI_VOLUME: std::sync::atomic::AtomicU32 =
    std::sync::atomic::AtomicU32::new(DEFAULT_VOLUME.to_bits());

/// Включён ли звук сейчас.
pub fn enabled() -> bool {
    ENABLED.load(Ordering::Relaxed)
}

/// Включает или выключает звук.
pub fn set_enabled(on: bool) {
    ENABLED.store(on, Ordering::Relaxed);
}

/// Переключает звук и возвращает новое состояние (`true` — включён).
pub fn toggle() -> bool {
    let now = !enabled();
    set_enabled(now);
    now
}

/// Стартовая громкость из переменной окружения `RL_VOLUME` (0.0..=1.0).
///
/// Читается один раз за процесс; некорректное значение игнорируется.
fn env_volume() -> f32 {
    static FLAG: OnceLock<f32> = OnceLock::new();
    *FLAG.get_or_init(|| {
        std::env::var("RL_VOLUME")
            .ok()
            .and_then(|v| v.trim().parse::<f32>().ok())
            .filter(|v| v.is_finite())
            .unwrap_or(DEFAULT_VOLUME)
            .clamp(0.0, 1.0)
    })
}

/// Флаг «громкость задавал пользователь»: если да, `RL_VOLUME` не применяется.
static USER_SET_VOLUME: AtomicBool = AtomicBool::new(false);

/// Мьютекс для тестов громкости: глобальные атомарки делятся между всеми
/// тестами процесса, поэтому тесты, трогающие громкость, идут по очереди.
#[cfg(test)]
pub(crate) static VOLUME_TEST_LOCK: Mutex<()> = Mutex::new(());

/// Текущая громкость звуковых эффектов (0.0..=1.0).
pub fn volume() -> f32 {
    f32::from_bits(SFX_VOLUME.load(Ordering::Relaxed))
}

/// Устанавливает громкость звуковых эффектов (значения вне 0.0..=1.0
/// зажимаются). Возвращает фактически установленную громкость.
pub fn set_volume(v: f32) -> f32 {
    let v = if v.is_finite() { v.clamp(0.0, 1.0) } else { DEFAULT_VOLUME };
    USER_SET_VOLUME.store(true, Ordering::Relaxed);
    SFX_VOLUME.store(v.to_bits(), Ordering::Relaxed);
    v
}

/// Текущая громкость музыки (0.0..=1.0).
pub fn music_volume() -> f32 {
    f32::from_bits(MUSIC_VOLUME.load(Ordering::Relaxed))
}

/// Устанавливает громкость музыки (значения вне 0.0..=1.0 зажимаются).
///
/// Возвращает фактически установленную громкость.
pub fn set_music_volume(v: f32) -> f32 {
    let v = if v.is_finite() { v.clamp(0.0, 1.0) } else { DEFAULT_VOLUME };
    MUSIC_VOLUME.store(v.to_bits(), Ordering::Relaxed);
    v
}

/// Текущая громкость звуков интерфейса (0.0..=1.0).
pub fn ui_volume() -> f32 {
    f32::from_bits(UI_VOLUME.load(Ordering::Relaxed))
}

/// Устанавливает громкость звуков интерфейса (значения вне 0.0..=1.0
/// зажимаются). Возвращает фактически установленную громкость.
pub fn set_ui_volume(v: f32) -> f32 {
    let v = if v.is_finite() { v.clamp(0.0, 1.0) } else { DEFAULT_VOLUME };
    UI_VOLUME.store(v.to_bits(), Ordering::Relaxed);
    v
}

/// Громкость канала, к которому относится эффект.
///
/// [`channel`] решает, из какого канала брать громкость: интерфейс —
/// [`ui_volume`], музыка — [`music_volume`], всё остальное — [`volume`].
pub(super) fn channel_volume(sfx: Sfx) -> f32 {
    match super::presets::channel(sfx) {
        super::presets::Channel::Ui => ui_volume(),
        super::presets::Channel::Music => music_volume(),
        super::presets::Channel::Sfx => volume(),
    }
}

/// Отключён ли звук переменной окружения `RL_SFX`.
///
/// Читается один раз за процесс. Значения `off`, `0`, `false`, `mute`, `no`
/// (без учёта регистра) выключают звук полностью.
fn env_disabled() -> bool {
    static FLAG: OnceLock<bool> = OnceLock::new();
    *FLAG.get_or_init(|| {
        matches!(
            std::env::var("RL_SFX")
                .unwrap_or_default()
                .to_ascii_lowercase()
                .as_str(),
            "off" | "0" | "false" | "mute" | "no"
        )
    })
}

/// Состояние очереди воспроизведения: дек звуков и условная переменная
/// для фонового потока-плеера.
struct Queue {
    mutex: Mutex<VecDeque<Sfx>>,
    condvar: Condvar,
}

/// Очередь воспроизведения и фоновый поток-плеер (создаются лениво).
static QUEUE: OnceLock<&'static Queue> = OnceLock::new();

/// Играет ли плеер сейчас звук шага (для коалесинга быстрых нажатий).
static PLAYING_STEP: AtomicBool = AtomicBool::new(false);

/// Системный аудио-плеер (определяется один раз за процесс).
static PLAYER: OnceLock<Option<&'static str>> = OnceLock::new();

/// Счётчик для уникальных имён временных WAV-файлов.
static FILE_COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Проигрывает звуковой эффект, если звук включён.
///
/// Вызов неблокирующий: эффект ставится в очередь, а реальное
/// воспроизведение идёт в фоновом потоке. Если очередь переполнена
/// (например, игрок зажал клавишу), эффект отбрасывается.
///
/// В тестах (`cargo test`) воспроизведение отключено, чтобы тесты были
/// тихими; синтез WAV тестируется напрямую.
pub fn play(sfx: Sfx) {
    // В тестах не трогаем звуковую карту и не плодим процессы.
    if cfg!(test) {
        return;
    }
    if !enabled() || env_disabled() {
        return;
    }
    // Стартовая громкость из `RL_VOLUME` применяется один раз за процесс,
    // только если пользователь ещё не задавал громкость сам.
    static ENV_APPLIED: AtomicBool = AtomicBool::new(false);
    if !ENV_APPLIED.swap(true, Ordering::Relaxed) && !USER_SET_VOLUME.load(Ordering::Relaxed) {
        set_volume(env_volume());
    }
    let q = queue();
    let mut items = q.mutex.lock().unwrap();
    // Коалесинг шагов: пока шаг ждёт в очереди или играет, новый шаг
    // молча отбрасывается — быстрые нажатия не копят «хвост» звуков.
    if is_step(sfx)
        && (items.iter().any(|s| is_step(*s)) || PLAYING_STEP.load(Ordering::Relaxed))
    {
        return;
    }
    items.push_back(sfx);
    // Ограничение очереди: самые старые звуки отбрасываются, чтобы не
    // проигрывать «хвост» давних событий.
    while items.len() > QUEUE_CAPACITY {
        items.pop_front();
    }
    drop(items);
    q.condvar.notify_one();
}

/// Возвращает состояние очереди, при первом обращении запуская поток-плеер.
fn queue() -> &'static Queue {
    QUEUE.get_or_init(|| {
        // Утечка единственного экземпляра в кучу: получаем ссылку 'static,
        // которую может безопасно захватить фоновый поток-плеер.
        let q: &'static Queue = Box::leak(Box::new(Queue {
            mutex: Mutex::new(VecDeque::new()),
            condvar: Condvar::new(),
        }));
        std::thread::spawn(move || {
            // Поток живёт столько же, сколько процесс: читает звуки из
            // очереди и проигрывает их строго по одному.
            loop {
                let sfx = {
                    let mut items = q.mutex.lock().unwrap();
                    loop {
                        if let Some(s) = items.pop_front() {
                            break s;
                        }
                        items = q.condvar.wait(items).unwrap();
                    }
                };
                play_blocking(sfx);
            }
        });
        q
    })
}

/// Синхронно проигрывает один эффект: синтезирует WAV, пишет во временный
/// файл, запускает системный плеер и ждёт его завершения.
fn play_blocking(sfx: Sfx) {
    let Some(player) = *PLAYER.get_or_init(detect_player) else {
        return; // системный плеер не найден — звук отключён
    };
    if is_step(sfx) {
        PLAYING_STEP.store(true, Ordering::Relaxed);
    }
    // Громкость берётся из канала эффекта: интерфейс отдельно от эффектов.
    let wav = render_wav(preset(sfx), channel_volume(sfx));
    // Уникальное имя: pid + счётчик, чтобы не пересекаться с другими
    // процессами и параллельными вызовами.
    let path = std::env::temp_dir().join(format!(
        "rl_engine_sfx_{}_{}.wav",
        std::process::id(),
        FILE_COUNTER.fetch_add(1, Ordering::Relaxed)
    ));
    if std::fs::write(&path, &wav).is_err() {
        // Флаг шага обязан быть сброшен на всех ветках выхода.
        if sfx == Sfx::Step {
            PLAYING_STEP.store(false, Ordering::Relaxed);
        }
        return;
    }

    let mut cmd = Command::new(player);
    // aplay без -q печатает служебную сводку в stderr — заглушаем.
    if player == "aplay" {
        cmd.arg("-q");
    }
    // Ждём окончания проигрывания, чтобы не плодить параллельные процессы:
    // очередь и так гарантирует порядок «один звук за раз».
    let _ = cmd
        .arg(&path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    // Временный файл больше не нужен.
    let _ = std::fs::remove_file(&path);
    if sfx == Sfx::Step {
        PLAYING_STEP.store(false, Ordering::Relaxed);
    }
}

/// Определяет системный плеер для текущей ОС.
///
/// * macOS — `afplay`;
/// * Linux — `paplay`, если есть, иначе `aplay`;
/// * остальные ОС — звук недоступен (`None`).
fn detect_player() -> Option<&'static str> {
    if cfg!(target_os = "macos") {
        return Some("afplay");
    }
    if cfg!(target_os = "linux") {
        for player in ["paplay", "aplay"] {
            if has_program(player) {
                return Some(player);
            }
        }
    }
    None
}

/// Есть ли программа `name` в `PATH` (проверка через `sh -c command -v`).
fn has_program(name: &str) -> bool {
    Command::new("sh")
        .arg("-c")
        .arg(format!("command -v {} >/dev/null 2>&1", name))
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}
