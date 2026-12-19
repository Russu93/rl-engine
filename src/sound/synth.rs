//! Синтез WAV из нот: [`render_wav`] строит меандр с огибающей,
//! [`encode_wav`](fn.encode_wav.html) упаковывает сэмплы в WAV-контейнер.

use super::presets::SAMPLE_RATE;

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
