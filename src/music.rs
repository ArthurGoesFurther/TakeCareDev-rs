//! The intro's tune: "Reznik's Lullaby" by Milka, bundled as an MP3 and decoded on demand.
use crate::sound::RATE;
use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::DecoderOptions;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

const MP3: &[u8] = include_bytes!("../assets/intro.mp3");
const VOLUME: f32 = 0.8;

/// The whole track from 0:00 as 16-bit mono PCM at `sound::RATE`; empty if it cannot be decoded.
pub fn render() -> Vec<i16> {
    let (mono, rate) = decode().unwrap_or_default();
    if mono.is_empty() {
        return vec![];
    }
    // Linear resampling to the rate every player here understands.
    let step = rate as f64 / RATE as f64;
    let count = (mono.len() as f64 / step) as usize;
    (0..count)
        .map(|i| {
            let pos = i as f64 * step;
            let (k, frac) = (pos as usize, (pos.fract()) as f32);
            let a = mono[k];
            let b = *mono.get(k + 1).unwrap_or(&a);
            ((a + (b - a) * frac) * VOLUME).clamp(-1.0, 1.0)
        })
        .map(|v| (v * i16::MAX as f32) as i16)
        .collect()
}

/// Mono samples and their sample rate.
fn decode() -> Option<(Vec<f32>, u32)> {
    let source = MediaSourceStream::new(Box::new(std::io::Cursor::new(MP3)), Default::default());
    let mut hint = Hint::new();
    hint.with_extension("mp3");
    let mut format = symphonia::default::get_probe()
        .format(&hint, source, &FormatOptions::default(), &MetadataOptions::default())
        .ok()?
        .format;
    let track = format.default_track()?;
    let (id, rate) = (track.id, track.codec_params.sample_rate?);
    let mut decoder = symphonia::default::get_codecs().make(&track.codec_params, &DecoderOptions::default()).ok()?;
    let mut mono = Vec::new();
    while let Ok(packet) = format.next_packet() {
        if packet.track_id() != id {
            continue;
        }
        // A damaged frame is skipped, not fatal.
        let Ok(audio) = decoder.decode(&packet) else { continue };
        let channels = audio.spec().channels.count();
        let mut buf = SampleBuffer::<f32>::new(audio.capacity() as u64, *audio.spec());
        buf.copy_interleaved_ref(audio);
        mono.extend(buf.samples().chunks(channels).map(|frame| frame.iter().sum::<f32>() / channels as f32));
    }
    Some((mono, rate))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn track_decodes_from_the_start_and_is_audible() {
        let pcm = render();
        assert!(pcm.len() as f32 / RATE as f32 > 180.0, "only {} s", pcm.len() as f32 / RATE as f32);
        let peak = pcm.iter().map(|s| s.unsigned_abs()).max().unwrap_or(0);
        assert!(peak > 3_000, "peak {peak}");
    }
}
