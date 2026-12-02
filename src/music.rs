//! The intro's 8-bit tune, synthesized from a tiny score: a mellow triangle lead, a quiet pulse arpeggio,
//! a triangle bass and a soft snare, all rolled off so nothing is shrill. 16 bars at 120 bpm = 32 seconds, no audio files.
use crate::sound::RATE;

const EIGHTH: f32 = 0.25; // seconds, at 120 bpm
const BAR: f32 = 8.0 * EIGHTH;
pub const BARS: usize = 16;
pub const LENGTH_SEC: f32 = BARS as f32 * BAR;

#[derive(Clone, Copy)]
enum Wave {
    Pulse(f32),
    Triangle,
    Noise,
}

struct Note {
    start: f32,
    len: f32,
    freq: f32,
    wave: Wave,
    vol: f32,
    attack: f32,
    release: f32,
}

fn hz(midi: f32) -> f32 {
    440.0 * 2f32.powf((midi - 69.0) / 12.0)
}

/// (bass root, chord tones for the arpeggio)
type Chord = (f32, [f32; 4]);
const C: Chord = (36.0, [60.0, 64.0, 67.0, 72.0]);
const G: Chord = (43.0, [59.0, 62.0, 67.0, 71.0]);
const AM: Chord = (45.0, [57.0, 60.0, 64.0, 69.0]);
const F: Chord = (41.0, [53.0, 57.0, 60.0, 65.0]);

/// Bars 1-6 stay calm (the office), 7-8 lead into the numbers, 9-16 are the bright part.
const HARMONY: [Chord; BARS] = [C, C, G, G, AM, AM, F, F, C, C, G, G, AM, F, G, C];

/// Melody as (midi note, length in eighths); every bar adds up to 8.
const LEAD: [&[(f32, u32)]; BARS] = [
    &[(76.0, 2), (72.0, 1), (76.0, 1), (79.0, 2), (76.0, 2)],
    &[(77.0, 2), (76.0, 1), (74.0, 1), (72.0, 4)],
    &[(74.0, 2), (71.0, 1), (74.0, 1), (79.0, 2), (74.0, 2)],
    &[(77.0, 2), (76.0, 1), (74.0, 1), (71.0, 4)],
    &[(72.0, 2), (76.0, 1), (81.0, 1), (79.0, 2), (76.0, 2)],
    &[(77.0, 2), (76.0, 1), (72.0, 1), (69.0, 4)],
    &[(72.0, 2), (69.0, 1), (72.0, 1), (77.0, 2), (72.0, 2)],
    &[(76.0, 2), (74.0, 1), (72.0, 1), (74.0, 4)],
    &[(79.0, 1), (76.0, 1), (79.0, 1), (84.0, 1), (83.0, 2), (79.0, 2)],
    &[(81.0, 2), (79.0, 1), (76.0, 1), (79.0, 4)],
    &[(79.0, 1), (74.0, 1), (79.0, 1), (83.0, 1), (81.0, 2), (79.0, 2)],
    &[(77.0, 2), (79.0, 1), (81.0, 1), (83.0, 4)],
    &[(81.0, 2), (79.0, 1), (76.0, 1), (72.0, 2), (76.0, 2)],
    &[(77.0, 2), (81.0, 2), (84.0, 2), (81.0, 2)],
    &[(83.0, 2), (81.0, 1), (79.0, 1), (77.0, 2), (74.0, 2)],
    &[(79.0, 2), (84.0, 6)],
];

const ARP_ORDER: [usize; 8] = [0, 1, 2, 3, 2, 1, 2, 1];

fn score() -> Vec<Note> {
    let mut notes = vec![];
    for bar in 0..BARS {
        let t0 = bar as f32 * BAR;
        let (root, tones) = HARMONY[bar];
        let mut at = t0;
        for &(midi, eighths) in LEAD[bar] {
            let len = eighths as f32 * EIGHTH;
            notes.push(Note { start: at, len: len * 0.95, freq: hz(midi), wave: Wave::Triangle, vol: 0.20, attack: 0.012, release: 0.08 });
            at += len;
        }
        for (i, &tone) in ARP_ORDER.iter().enumerate() {
            let start = t0 + i as f32 * EIGHTH;
            notes.push(Note { start, len: EIGHTH * 0.8, freq: hz(tones[tone] - 12.0), wave: Wave::Pulse(0.25), vol: 0.035, attack: 0.01, release: 0.05 });
        }
        for beat in 0..4 {
            let start = t0 + beat as f32 * 2.0 * EIGHTH;
            let midi = if beat % 2 == 0 { root } else { root + 7.0 };
            notes.push(Note { start, len: 2.0 * EIGHTH * 0.9, freq: hz(midi), wave: Wave::Triangle, vol: 0.26, attack: 0.01, release: 0.06 });
        }
        // A soft tick on beats 2 and 4 keeps time; no hi-hat, which would hiss.
        for beat in [1, 3] {
            notes.push(Note { start: t0 + beat as f32 * 2.0 * EIGHTH, len: 0.08, freq: 0.0, wave: Wave::Noise, vol: 0.05, attack: 0.004, release: 0.03 });
        }
    }
    notes
}

fn sample(wave: Wave, freq: f32, t: f32, i: usize) -> f32 {
    match wave {
        Wave::Pulse(duty) => {
            if (t * freq).fract() < duty { 1.0 } else { -1.0 }
        }
        Wave::Triangle => 4.0 * ((t * freq).fract() - 0.5).abs() - 1.0,
        Wave::Noise => {
            let h = (i as u32).wrapping_mul(1_103_515_245).wrapping_add(12_345);
            if (h >> 16) & 1 == 0 { 1.0 } else { -1.0 }
        }
    }
}

/// The whole tune as 16-bit mono PCM at `sound::RATE`.
pub fn render() -> Vec<i16> {
    let total = ((LENGTH_SEC + 0.4) * RATE as f32) as usize;
    let mut mix = vec![0f32; total];
    for n in score() {
        let first = (n.start * RATE as f32) as usize;
        let count = (n.len * RATE as f32) as usize;
        for k in 0..count {
            let Some(slot) = mix.get_mut(first + k) else { break };
            let t = k as f32 / RATE as f32;
            let attack = (t / n.attack).min(1.0);
            let release = ((n.len - t) / n.release).clamp(0.0, 1.0);
            let shape = match n.wave {
                Wave::Noise => (1.0 - t / n.len).powi(2),
                _ => 1.0 - 0.35 * t / n.len,
            };
            *slot += sample(n.wave, n.freq, t, first + k) * n.vol * attack * release * shape;
        }
    }
    // Two one-pole low-pass stages (about 2 kHz) take the zing off the square-ish voices.
    let alpha = 1.0 - (-std::f32::consts::TAU * 2000.0 / RATE as f32).exp();
    let (mut a, mut b) = (0.0f32, 0.0f32);
    for v in mix.iter_mut() {
        a += alpha * (*v - a);
        b += alpha * (a - b);
        *v = b;
    }
    const MASTER: f32 = 0.42;
    mix.iter().map(|v| ((v * MASTER).clamp(-1.0, 1.0) * i16::MAX as f32) as i16).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_bar_of_the_melody_has_eight_eighths() {
        for (i, bar) in LEAD.iter().enumerate() {
            assert_eq!(bar.iter().map(|(_, e)| e).sum::<u32>(), 8, "bar {}", i + 1);
        }
    }

    #[test]
    fn tune_is_audible_and_not_clipping() {
        let pcm = render();
        assert!(pcm.len() as f32 / RATE as f32 >= LENGTH_SEC);
        let peak = pcm.iter().map(|s| s.unsigned_abs()).max().unwrap_or(0);
        assert!(peak > 3_000 && peak < 30_000, "peak {peak}");
    }
}
