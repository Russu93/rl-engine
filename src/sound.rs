//! Процедурные 8-битные звуки движка — «пики» в стиле ретро-консолей.
//!
//! Модуль не тянет внешних аудио-библиотек: звук синтезируется прямо в коде
//! (меандр, 16-бит PCM, 22050 Гц) в буфер WAV, а воспроизводится системным
//! плеером:
//!
//!   * macOS — `afplay` (есть всегда);
//!   * Linux — `paplay` (PulseAudio) или `aplay` (ALSA);
//!   * если плеер не найден — звук молча отключается.
//!
//! Звуки проигрываются в отдельном фоновом потоке через очередь, поэтому
//! игровой цикл никогда не ждёт окончания звука. Очередь ограничена, а
//! одинаковые звуки шага объединяются (коалесцируются): пока шаг играет или
//! ждёт в очереди, новые шаги молча отбрасываются — поэтому при быстрых
//! нажатиях клавиш движения не возникает «хвоста» звуков.
//!
//! Включение и выключение:
//!
//!   * [`set_enabled`] / [`toggle`] / [`enabled`] — программно;
//!   * переменная окружения `RL_SFX=off` (также `0`, `false`, `mute`, `no`) —
//!     полностью отключает звук при запуске игры;
//!   * клавиша `M` в игре — переключение на лету.
//!
//! Внутри `cargo test` воспроизведение отключено (`cfg!(test)`), поэтому
//! тесты остаются тихими и быстрыми; синтез WAV при этом тестируется
//! напрямую через [`render_wav`].

use std::collections::VecDeque;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Condvar, Mutex, OnceLock};

/// Частота дискретизации синтезируемого звука (Гц).
pub const SAMPLE_RATE: u32 = 22050;

/// Громкость по умолчанию (доля от максимума, 0.0..=1.0).
pub const VOLUME: f32 = 0.22;

/// Размер очереди воспроизведения: сколько звуков максимум ждут плеер.
const QUEUE_CAPACITY: usize = 4;

/// Игровые звуковые эффекты.
///
/// Каждый вариант — короткая мелодия из нескольких нот (см. [`preset`]).
/// Логика игры не проигрывает звук напрямую: [`Game::step`](crate::game::Game::step)
/// складывает эффекты в очередь [`Game::drain_sfx`](crate::game::Game::drain_sfx),
/// а экранный слой вызывает [`play`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sfx {
    /// Шаг игрока — тихий низкий «тук».
    Step,
    /// Подбор предмета — восходящее арпеджио (монетка).
    Pickup,
    /// Удар игрока по врагу — короткий «шлёпок» вниз.
    Attack,
    /// Игрока ударили — тревожный нисходящий тон.
    Hurt,
    /// Враг повержен — короткое нисходящее арпеджио.
    Kill,
    /// Победа — фанфара вверх (до-ми-соль-до).
    Victory,
    /// Поражение — траурное нисходящее арпеджио.
    Defeat,
    /// Перемещение по пунктам меню — короткий тик.
    MenuMove,
    /// Выбор пункта меню / нажатие кнопки — двойной блип вверх.
    MenuSelect,
}

impl Sfx {
    /// Все эффекты по порядку (удобно для тестов и документации).
    pub const ALL: [Sfx; 9] = [
        Sfx::Step,
        Sfx::Pickup,
        Sfx::Attack,
        Sfx::Hurt,
        Sfx::Kill,
        Sfx::Victory,
        Sfx::Defeat,
        Sfx::MenuMove,
        Sfx::MenuSelect,
    ];
}

/// Ноты пресета: пары `(частота в Гц, длительность в миллисекундах)`.
///
/// Частоты — из первой-второй октав (до ~1046 Гц), длительности короткие:
/// весь эффект звучит от 20 мс (шаг) до ~0.6 с (фанфара победы).
pub fn preset(sfx: Sfx) -> &'static [(f32, u32)] {
    match sfx {
        // Шаг: едва заметный низкий тик, чтобы не раздражать при ходьбе.
        Sfx::Step => &[(140.0, 22)],
        // Подбор: «дзынь» вверх — C5, A5, E6.
        Sfx::Pickup => &[(523.25, 45), (880.0, 45), (1318.51, 90)],
        // Удар: короткий резкий тон вниз.
        Sfx::Attack => &[(247.0, 40), (165.0, 55)],
        // Боль: тревожное снижение.
        Sfx::Hurt => &[(330.0, 55), (220.0, 75)],
        // Враг повержен: нисходящее арпеджио.
        Sfx::Kill => &[(523.25, 50), (392.0, 50), (261.63, 100)],
        // Победа: фанфара C5-E5-G5-C6.
        Sfx::Victory => &[(523.25, 110), (659.25, 110), (783.99, 110), (1046.5, 260)],
        // Поражение: медленное нисходящее G4-E4-C4-G3.
        Sfx::Defeat => &[(392.0, 140), (329.63, 140), (261.63, 140), (196.0, 320)],
        // Навигация по меню: короткий тик.
        Sfx::MenuMove => &[(660.0, 26)],
        // Выбор в меню: двойной блип вверх.
        Sfx::MenuSelect => &[(880.0, 45), (1320.0, 70)],
    }
}

/// Глобальный выключатель звука (по умолчанию включён).
static ENABLED: AtomicBool = AtomicBool::new(true);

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
    let q = queue();
    let mut items = q.mutex.lock().unwrap();
    // Коалесинг шагов: пока шаг ждёт в очереди или играет, новый шаг
    // молча отбрасывается — быстрые нажатия не копят «хвост» звуков.
    if sfx == Sfx::Step
        && (items.contains(&Sfx::Step) || PLAYING_STEP.load(Ordering::Relaxed))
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
    if sfx == Sfx::Step {
        PLAYING_STEP.store(true, Ordering::Relaxed);
    }
    let wav = render_wav(preset(sfx), VOLUME);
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

/// Синтезирует WAV-файл из последовательности нот.
///
/// Формат: PCM, 16 бит, моно, [`SAMPLE_RATE`] Гц. Каждая нота — меандр
/// (square wave) с короткой атакой (2 мс) и спадом (6 мс), чтобы не было
/// щелчков на границах. Между нотами — пауза 10 мс. Громкость
/// ограничивается диапазоном `0.0..=1.0`.
///
/// Возвращает полный WAV-файл (44-байтный заголовок + данные).
pub fn render_wav(notes: &[(f32, u32)], volume: f32) -> Vec<u8> {
    let volume = volume.clamp(0.0, 1.0);
    let mut samples: Vec<i16> = Vec::new();

    for &(freq, ms) in notes {
        let n = (SAMPLE_RATE as u64 * ms as u64 / 1000) as usize;
        if n == 0 {
            continue;
        }
        let period = SAMPLE_RATE as f32 / freq.max(1.0);
        let attack = (SAMPLE_RATE as f32 * 0.002) as usize; // 2 мс
        let release = (SAMPLE_RATE as f32 * 0.006) as usize; // 6 мс
        for i in 0..n {
            // Меандр: первая половина периода +1, вторая -1.
            let phase = (i as f32 / period).fract();
            let wave = if phase < 0.5 { 1.0 } else { -1.0 };
            // Огибающая: линейная атака и спад.
            let mut env = 1.0f32;
            if i < attack {
                env *= i as f32 / attack as f32;
            }
            if i + release > n {
                env *= (n - i) as f32 / release as f32;
            }
            samples.push((wave * env * volume * i16::MAX as f32) as i16);
        }
        // Короткая пауза между нотами.
        let gap = (SAMPLE_RATE as u64 * 10 / 1000) as usize;
        samples.extend(std::iter::repeat(0i16).take(gap));
    }

    encode_wav(&samples)
}

/// Упаковывает сэмплы в WAV-файл (PCM 16-бит, моно, [`SAMPLE_RATE`] Гц).
fn encode_wav(samples: &[i16]) -> Vec<u8> {
    let data_len = samples.len() * 2;
    let mut out = Vec::with_capacity(44 + data_len);

    // --- Заголовок RIFF/WAVE (44 байта) ---
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&((36 + data_len) as u32).to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes()); // размер fmt-блока
    out.extend_from_slice(&1u16.to_le_bytes()); // формат: PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // каналов: 1 (моно)
    out.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    out.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes()); // байт/сек
    out.extend_from_slice(&2u16.to_le_bytes()); // выравнивание блока
    out.extend_from_slice(&16u16.to_le_bytes()); // бит на сэмпл
    out.extend_from_slice(b"data");
    out.extend_from_slice(&(data_len as u32).to_le_bytes());

    // --- Данные: сэмплы little-endian ---
    for &s in samples {
        out.extend_from_slice(&s.to_le_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wav_header_is_valid() {
        let wav = render_wav(&[(440.0, 100)], 0.2);
        // Сигнатуры RIFF/WAVE.
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
        assert_eq!(&wav[12..16], b"fmt ");
        assert_eq!(&wav[36..40], b"data");
        // Размер data-блока = длина файла минус 44 байта заголовка.
        let data_len = u32::from_le_bytes([wav[40], wav[41], wav[42], wav[43]]) as usize;
        assert_eq!(data_len, wav.len() - 44);
        // 100 мс при 22050 Гц = 2205 сэмплов + пауза 10 мс (220) = 2425.
        assert_eq!(data_len, (2205 + 220) * 2);
    }

    #[test]
    fn all_presets_produce_audio() {
        for sfx in Sfx::ALL {
            let wav = render_wav(preset(sfx), VOLUME);
            assert!(wav.len() > 44, "пустой звук для {:?}", sfx);
        }
    }

    #[test]
    fn square_wave_has_both_polarities() {
        // Меандр обязан иметь и положительные, и отрицательные сэмплы.
        let wav = render_wav(&[(440.0, 50)], 0.5);
        let data = &wav[44..];
        let mut has_pos = false;
        let mut has_neg = false;
        for chunk in data.chunks_exact(2) {
            let s = i16::from_le_bytes([chunk[0], chunk[1]]);
            if s > 0 {
                has_pos = true;
            }
            if s < 0 {
                has_neg = true;
            }
        }
        assert!(has_pos && has_neg, "меандр должен иметь обе полярности");
    }

    #[test]
    fn volume_is_clamped() {
        // Громкость больше 1.0 не должна переполнять i16.
        let loud = render_wav(&[(440.0, 30)], 5.0);
        let normal = render_wav(&[(440.0, 30)], 1.0);
        assert_eq!(loud, normal);
        // Нулевая громкость — тишина.
        let silent = render_wav(&[(440.0, 30)], 0.0);
        assert!(silent[44..].iter().all(|&b| b == 0));
    }

    #[test]
    fn toggle_flips_state() {
        let before = enabled();
        let now = toggle();
        assert_eq!(now, !before);
        set_enabled(before); // возвращаем как было
        assert_eq!(enabled(), before);
    }
}
