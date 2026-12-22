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
//!   * [`set_enabled`](crate::sound::set_enabled) / [`toggle`](crate::sound::toggle) / [`enabled`](crate::sound::enabled) — программно;
//!   * переменная окружения `RL_SFX=off` (также `0`, `false`, `mute`, `no`) —
//!     полностью отключает звук при запуске игры;
//!   * клавиша `M` в игре — переключение на лету.
//!
//! Звук живёт в трёх независимых каналах громкости:
//!
//!   * [`set_volume`](crate::sound::set_volume) / [`volume`](crate::sound::volume) — игровые эффекты (шаг, удар, подбор…);
//!   * [`set_ui_volume`](crate::sound::set_ui_volume) / [`ui_volume`](crate::sound::ui_volume) — звуки интерфейса (меню, диалоги);
//!   * [`set_music_volume`](crate::sound::set_music_volume) / [`music_volume`](crate::sound::music_volume) — музыка (слой зарезервирован).
//!
//! [`play`](crate::sound::play) сам берёт громкость канала, к которому
//! относится эффект ([`channel`](crate::sound::channel)).
//!
//! Внутри `cargo test` воспроизведение отключено (`cfg!(test)`), поэтому
//! тесты остаются тихими и быстрыми; синтез WAV при этом тестируется
//! напрямую через [`render_wav`](crate::sound::render_wav).
//!
//! Модуль разбит на: `presets` — описание эффектов, их нот и каналов,
//! `player` — очередь и фоновый плеер, `synth` — синтез WAV-файлов.

mod presets;
mod player;
mod synth;

pub use presets::{channel, preset, Channel, DEFAULT_VOLUME, SAMPLE_RATE, Sfx};
pub use player::{
    enabled, music_volume, play, set_enabled, set_music_volume, set_ui_volume, set_volume,
    toggle, ui_volume, volume,
};
pub use synth::render_wav;

#[cfg(test)]
pub(crate) use player::VOLUME_TEST_LOCK;

#[cfg(test)]
pub(crate) mod tests;
