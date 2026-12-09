//! Синтезированные звуки игры: WAV-данные генерируются в коде,
//! без внешних файлов. Все — 16-бит PCM mono 44.1 kHz.
//! Если аудиоустройство недоступно, звук просто не играет.

use macroquad::audio::{load_sound_from_bytes, play_sound_once, set_sound_volume, Sound};

const RATE: u32 = 44100;

/// Виды звуков (порядок совпадает с загрузкой в `load_all`).
#[derive(Clone, Copy)]
pub enum SfxKind {
    Shot,
    Hit,
    Hurt,
    Death,
    Jump,
    Card,
    RoundEnd,
    Explode,
    Block,
    Ui,
    Join,
}

pub struct Sfx {
    sounds: [Option<Sound>; 11],
}

impl Sfx {
    pub fn empty() -> Self {
        Sfx {
            sounds: Default::default(),
        }
    }

    pub fn play(&self, kind: SfxKind) {
        if let Some(s) = &self.sounds[kind as usize] {
            play_sound_once(s);
        }
    }
}

/// Синтезирует и загружает все звуки. Ошибки аудио-бэкенда не фатальны.
pub async fn load_all() -> Sfx {
    // (сэмплы, громкость) — порядок соответствует SfxKind
    let defs: Vec<(Vec<f32>, f32)> = vec![
        // выстрел: ниспадающий тон + шум
        (
            mix(
                &sweep(0.10, 680.0, 170.0, 20.0),
                &shaped(&noise(0.07), 22.0, 0.35),
            ),
            0.30,
        ),
        // попадание: короткий щелчок
        (sweep(0.06, 330.0, 240.0, 32.0), 0.25),
        // урон: низкий удар
        (sweep(0.14, 170.0, 75.0, 13.0), 0.30),
        // смерть: длинный нисходящий свип + шум
        (
            mix(
                &sweep(0.50, 390.0, 55.0, 5.0),
                &shaped(&noise(0.30), 9.0, 0.25),
            ),
            0.40,
        ),
        // прыжок: восходящий блип
        (sweep(0.10, 240.0, 470.0, 15.0), 0.20),
        // выбор карты: аккорд из двух нот
        (
            mix(
                &sweep(0.22, 659.0, 659.0, 6.0),
                &shift(&sweep(0.24, 988.0, 988.0, 5.5), 0.07),
            ),
            0.35,
        ),
        // конец раунда: арпеджио
        (arpeggio(&[523.0, 659.0, 784.0], 0.13), 0.40),
        // взрыв: шум + низкий бас
        (
            mix(
                &shaped(&noise(0.35), 7.5, 1.0),
                &sweep(0.30, 95.0, 40.0, 6.0),
            ),
            0.40,
        ),
        // блок: металлический звон
        (sweep(0.13, 1250.0, 950.0, 22.0), 0.30),
        // UI-блип
        (sweep(0.045, 820.0, 820.0, 42.0), 0.25),
        // подключение: восходящая пара нот
        (
            mix(
                &sweep(0.14, 440.0, 440.0, 8.0),
                &shift(&sweep(0.16, 880.0, 880.0, 7.0), 0.08),
            ),
            0.30,
        ),
    ];

    let mut sfx = Sfx::empty();
    for (i, (samples, vol)) in defs.into_iter().enumerate() {
        let data = wav(&samples);
        if let Ok(s) = load_sound_from_bytes(&data).await {
            set_sound_volume(&s, vol);
            sfx.sounds[i] = Some(s);
        }
    }
    sfx
}

// ---------- синтез ----------

/// Синус со свипом частоты f0->f1 и экспоненциальным затуханием `decay`.
fn sweep(dur: f32, f0: f32, f1: f32, decay: f32) -> Vec<f32> {
    let n = (dur * RATE as f32) as usize;
    let mut phase = 0.0f32;
    (0..n)
        .map(|i| {
            let t = i as f32 / RATE as f32;
            let k = i as f32 / n as f32;
            let f = f0 + (f1 - f0) * k;
            phase += 2.0 * std::f32::consts::PI * f / RATE as f32;
            phase.sin() * (-decay * t).exp()
        })
        .collect()
}

/// Детерминированный шум (LCG).
fn noise(dur: f32) -> Vec<f32> {
    let n = (dur * RATE as f32) as usize;
    let mut state = 12345u32;
    (0..n)
        .map(|_| {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            ((state >> 8) as f32) / 8388608.0 - 1.0
        })
        .collect()
}

/// Огибающая exp-затухания + усиление.
fn shaped(base: &[f32], decay: f32, gain: f32) -> Vec<f32> {
    base.iter()
        .enumerate()
        .map(|(i, &x)| {
            let t = i as f32 / RATE as f32;
            x * (-decay * t).exp() * gain
        })
        .collect()
}

/// Сумма двух звуков с мягким клиппингом.
fn mix(a: &[f32], b: &[f32]) -> Vec<f32> {
    let n = a.len().max(b.len());
    (0..n)
        .map(|i| {
            let x = a.get(i).copied().unwrap_or(0.0) + b.get(i).copied().unwrap_or(0.0);
            x / (1.0 + x.abs() * 0.3)
        })
        .collect()
}

/// Сдвиг звука по времени (тишина в начале).
fn shift(a: &[f32], pause: f32) -> Vec<f32> {
    let pad = (pause * RATE as f32) as usize;
    let mut v = vec![0.0f32; pad];
    v.extend_from_slice(a);
    v
}

/// Арпеджио: ноты подряд, каждая с экспоненциальным затуханием.
fn arpeggio(freqs: &[f32], note_dur: f32) -> Vec<f32> {
    let mut v = Vec::new();
    for &f in freqs {
        v.extend(sweep(note_dur * 1.6, f, f, 7.0));
    }
    v
}

/// WAV: RIFF, PCM 16-бит, mono.
fn wav(samples: &[f32]) -> Vec<u8> {
    let n = samples.len() as u32;
    let data_size = n * 2;
    let mut v = Vec::with_capacity(44 + data_size as usize);
    v.extend_from_slice(b"RIFF");
    v.extend_from_slice(&(36 + data_size).to_le_bytes());
    v.extend_from_slice(b"WAVE");
    v.extend_from_slice(b"fmt ");
    v.extend_from_slice(&16u32.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes()); // PCM
    v.extend_from_slice(&1u16.to_le_bytes()); // mono
    v.extend_from_slice(&RATE.to_le_bytes());
    v.extend_from_slice(&(RATE * 2).to_le_bytes());
    v.extend_from_slice(&2u16.to_le_bytes());
    v.extend_from_slice(&16u16.to_le_bytes());
    v.extend_from_slice(b"data");
    v.extend_from_slice(&data_size.to_le_bytes());
    for &s in samples {
        let x = (s.clamp(-1.0, 1.0) * 32767.0) as i16;
        v.extend_from_slice(&x.to_le_bytes());
    }
    v
}