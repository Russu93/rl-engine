//! Тесты звука: валидность WAV, пресеты, громкость и коалесинг шагов.

use super::player::{
    channel_volume, enabled, music_volume, set_enabled, set_music_volume, set_ui_volume,
    set_volume, toggle, ui_volume, volume, VOLUME_TEST_LOCK,
};
use super::presets::{channel, is_step, preset, Channel, DEFAULT_VOLUME, Sfx};
use super::synth::render_wav;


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
            let wav = render_wav(preset(sfx), DEFAULT_VOLUME);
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

    #[test]
    fn volume_is_dynamic_and_clamped() {
        let _guard = VOLUME_TEST_LOCK.lock().unwrap();
        let before = volume();
        // Громкость эффектов меняется на лету и зажимается в 0.0..=1.0.
        assert_eq!(set_volume(0.5), 0.5);
        assert_eq!(volume(), 0.5);
        assert_eq!(set_volume(5.0), 1.0);
        assert_eq!(volume(), 1.0);
        assert_eq!(set_volume(-1.0), 0.0);
        assert_eq!(volume(), 0.0);
        // NaN не ломает громкость — откатывается к значению по умолчанию.
        assert_eq!(set_volume(f32::NAN), DEFAULT_VOLUME);
        set_volume(before); // возвращаем как было
    }

    #[test]
    fn music_volume_is_separate_from_sfx() {
        let before_sfx = volume();
        let before_music = music_volume();
        // Громкость музыки живёт отдельно и не трогает громкость эффектов.
        assert_eq!(set_music_volume(0.75), 0.75);
        assert_eq!(music_volume(), 0.75);
        assert_eq!(volume(), before_sfx, "музыка не должна менять громкость эффектов");
        assert_eq!(set_music_volume(2.0), 1.0);
        assert_eq!(set_music_volume(-2.0), 0.0);
        set_music_volume(before_music);
    }

    #[test]
    fn channel_assigns_menu_sounds_to_ui() {
        // Меню — канал интерфейса, остальные эффекты — игровой канал.
        assert_eq!(channel(Sfx::MenuMove), Channel::Ui);
        assert_eq!(channel(Sfx::MenuSelect), Channel::Ui);
        assert_eq!(channel(Sfx::Step), Channel::Sfx);
        assert_eq!(channel(Sfx::Attack), Channel::Sfx);
        assert_eq!(channel(Sfx::Pickup), Channel::Sfx);
    }

    #[test]
    fn ui_volume_is_separate_from_sfx_and_music() {
        let _guard = VOLUME_TEST_LOCK.lock().unwrap();
        let before_sfx = volume();
        let before_music = music_volume();
        let before_ui = ui_volume();
        // Громкость интерфейса живёт отдельно: эффекты и музыка не меняются.
        assert_eq!(set_ui_volume(0.6), 0.6);
        assert_eq!(ui_volume(), 0.6);
        assert_eq!(volume(), before_sfx, "интерфейс не трогает эффекты");
        assert_eq!(music_volume(), before_music, "интерфейс не трогает музыку");
        // Зажим в 0.0..=1.0 и откат NaN — как у остальных каналов.
        assert_eq!(set_ui_volume(3.0), 1.0);
        assert_eq!(set_ui_volume(-1.0), 0.0);
        assert_eq!(set_ui_volume(f32::NAN), DEFAULT_VOLUME);
        set_ui_volume(before_ui);
    }

    #[test]
    fn channel_volume_follows_channel() {
        let _guard = VOLUME_TEST_LOCK.lock().unwrap();
        let before_sfx = volume();
        let before_ui = ui_volume();
        // Меню слышит громкость интерфейса, шаг — громкость эффектов.
        set_ui_volume(0.1);
        set_volume(0.9);
        assert_eq!(channel_volume(Sfx::MenuMove), 0.1);
        assert_eq!(channel_volume(Sfx::Step), 0.9);
        set_ui_volume(before_ui);
        set_volume(before_sfx);
    }

    #[test]
    fn new_sfx_presets_are_distinct() {
        // Шаги по разным поверхностям и новые события звучат по-разному.
        assert_ne!(preset(Sfx::Step), preset(Sfx::StepSoft));
        assert_ne!(preset(Sfx::Step), preset(Sfx::StepWet));
        assert!(!preset(Sfx::Wait).is_empty());
        assert!(!preset(Sfx::Spell).is_empty());
        assert!(is_step(Sfx::Step) && is_step(Sfx::StepSoft) && is_step(Sfx::StepWet));
        assert!(!is_step(Sfx::Pickup));
    }
