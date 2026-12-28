//! Short tunes, synthesised.

use std::{f32::consts::TAU, sync::OnceLock};

use crate::{desk, loaf::Moment};

const RATE: u32 = 22_050;

/// A note's pitch, when it starts and how long it rings.
type Tune = &'static [(f32, f32, f32)];

#[rustfmt::skip]
const TUNES: [Tune; 4] = [
    &[(392.0, 0.0, 0.12), (523.0, 0.13, 0.12), (659.0, 0.26, 0.22)],
    &[(659.0, 0.0, 0.14), (784.0, 0.16, 0.14), (1047.0, 0.32, 0.18), (784.0, 0.52, 0.3)],
    &[(523.0, 0.0, 0.12), (659.0, 0.13, 0.12), (784.0, 0.26, 0.12), (1047.0, 0.39, 0.16), (784.0, 0.56, 0.1), (1047.0, 0.68, 0.4)],
    &[(330.0, 0.0, 0.1), (262.0, 0.12, 0.2)],
];

/// A whole WAV file in memory.
fn wave(tune: Tune) -> Vec<u8> {
    let seconds = tune.iter().map(|(_, at, length)| at + length).fold(0.0, f32::max);
    let mut samples = vec![0.0f32; (seconds * RATE as f32) as usize + 1];
    for &(pitch, at, length) in tune {
        let start = (at * RATE as f32) as usize;
        for index in 0..(length * RATE as f32) as usize {
            let time = index as f32 / RATE as f32;
            let triangle = (TAU * pitch * time).sin().asin() * 4.0 / TAU;
            let loudness = 0.16 * (time / 0.01).min(1.0) * (1.0 - time / length);
            samples[start + index] += triangle * loudness;
        }
    }
    let bytes = samples.len() as u32 * 2;
    let mut file = b"RIFF".to_vec();
    file.extend((36 + bytes).to_le_bytes());
    file.extend(b"WAVEfmt ");
    file.extend(16u32.to_le_bytes());
    file.extend(1u16.to_le_bytes());
    file.extend(1u16.to_le_bytes());
    file.extend(RATE.to_le_bytes());
    file.extend((RATE * 2).to_le_bytes());
    file.extend(2u16.to_le_bytes());
    file.extend(16u16.to_le_bytes());
    file.extend(b"data");
    file.extend(bytes.to_le_bytes());
    for sample in samples {
        file.extend(((sample.clamp(-1.0, 1.0) * f32::from(i16::MAX)) as i16).to_le_bytes());
    }
    file
}

pub fn play(moment: &Moment) {
    static WAVES: OnceLock<[Vec<u8>; 4]> = OnceLock::new();
    let waves = WAVES.get_or_init(|| TUNES.map(wave));
    let index = match moment {
        Moment::Focus => 0,
        Moment::Break => 1,
        Moment::Done => 2,
        Moment::Stray { .. } => 3,
    };
    desk::play(&waves[index]);
}
