//! Audio decoding to the form tinyasr wants: mono f32 in [-1, 1] at 16 kHz.
//!
//! WAV is read directly (RIFF/WAVE chunk parsing + linear resample). Any other
//! format is handed to `ffmpeg`, which transcodes to 16 kHz mono s16le.

use std::io::{Read, Write};
use std::process::{Command, Stdio};

/// Decode audio bytes to mono 16 kHz f32 samples in [-1, 1].
pub fn decode_audio(bytes: &[u8]) -> Result<Vec<f32>, String> {
    if bytes.is_empty() {
        return Err("empty audio payload".into());
    }
    if is_wav(bytes) {
        decode_wav(bytes)
    } else {
        decode_via_ffmpeg(bytes)
    }
}

fn is_wav(bytes: &[u8]) -> bool {
    bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WAVE"
}

/// Decode a WAV file directly, without spawning ffmpeg.
pub fn decode_wav(bytes: &[u8]) -> Result<Vec<f32>, String> {
    if bytes.len() < 12 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err("not a WAV file".into());
    }

    let mut pos = 12usize;
    let mut fmt: Option<WavFmt> = None;
    let mut data: Option<&[u8]> = None;

    while pos + 8 <= bytes.len() {
        let id = &bytes[pos..pos + 4];
        let size = u32::from_le_bytes([
            bytes[pos + 4],
            bytes[pos + 5],
            bytes[pos + 6],
            bytes[pos + 7],
        ]) as usize;
        let start = pos + 8;
        let end = start.saturating_add(size).min(bytes.len());
        match id {
            b"fmt " => fmt = Some(parse_fmt(&bytes[start..end])?),
            b"data" => data = Some(&bytes[start..end]),
            _ => {}
        }
        if fmt.is_some() && data.is_some() {
            break;
        }
        // Chunks are word-aligned (padded to an even size).
        pos = end + (size & 1);
    }

    let fmt = fmt.ok_or("WAV missing fmt chunk")?;
    let data = data.ok_or("WAV missing data chunk")?;

    let interleaved = decode_samples(data, &fmt)?;
    let mono = mixdown(&interleaved, fmt.channels as usize);
    Ok(resample_16k(&mono, fmt.sample_rate))
}

#[derive(Debug, Clone, Copy)]
struct WavFmt {
    channels: u16,
    sample_rate: u32,
    bits_per_sample: u16,
    /// 1 = PCM, 3 = IEEE float.
    format: u16,
}

fn parse_fmt(body: &[u8]) -> Result<WavFmt, String> {
    if body.len() < 16 {
        return Err("WAV fmt chunk too short".into());
    }
    let mut format = u16::from_le_bytes([body[0], body[1]]);
    let channels = u16::from_le_bytes([body[2], body[3]]);
    let sample_rate = u32::from_le_bytes([body[4], body[5], body[6], body[7]]);
    let bits_per_sample = u16::from_le_bytes([body[14], body[15]]);

    // WAVE_FORMAT_EXTENSIBLE: the real format is the first two bytes of SubFormat.
    if format == 0xFFFE && body.len() >= 26 {
        format = u16::from_le_bytes([body[24], body[25]]);
    }

    if channels == 0 {
        return Err("WAV has zero channels".into());
    }
    if sample_rate == 0 {
        return Err("WAV has zero sample rate".into());
    }
    Ok(WavFmt {
        channels,
        sample_rate,
        bits_per_sample,
        format,
    })
}

/// Decode the `data` chunk into interleaved f32 samples.
fn decode_samples(data: &[u8], fmt: &WavFmt) -> Result<Vec<f32>, String> {
    match fmt.format {
        3 => decode_float(data, fmt.bits_per_sample),
        1 => decode_pcm(data, fmt.bits_per_sample),
        tag => Err(format!("unsupported WAV format tag {tag}")),
    }
}

fn decode_pcm(data: &[u8], bits: u16) -> Result<Vec<f32>, String> {
    match bits {
        8 => Ok(data.iter().map(|&b| (b as f32 - 128.0) / 128.0).collect()),
        16 => {
            let mut out = Vec::with_capacity(data.len() / 2);
            for c in data.as_chunks::<2>().0 {
                out.push(i16::from_le_bytes([c[0], c[1]]) as f32 / 32768.0);
            }
            Ok(out)
        }
        24 => {
            let mut out = Vec::with_capacity(data.len() / 3);
            for c in data.as_chunks::<3>().0 {
                let v = (c[0] as i32) | ((c[1] as i32) << 8) | ((c[2] as i32) << 16);
                // Sign-extend from 24 bits.
                let v = (v << 8) >> 8;
                out.push(v as f32 / 8_388_608.0);
            }
            Ok(out)
        }
        32 => {
            let mut out = Vec::with_capacity(data.len() / 4);
            for c in data.as_chunks::<4>().0 {
                out.push(i32::from_le_bytes([c[0], c[1], c[2], c[3]]) as f32 / 2_147_483_648.0);
            }
            Ok(out)
        }
        b => Err(format!("unsupported WAV bit depth {b}")),
    }
}

fn decode_float(data: &[u8], bits: u16) -> Result<Vec<f32>, String> {
    match bits {
        32 => {
            let mut out = Vec::with_capacity(data.len() / 4);
            for c in data.as_chunks::<4>().0 {
                out.push(f32::from_le_bytes([c[0], c[1], c[2], c[3]]));
            }
            Ok(out)
        }
        64 => {
            let mut out = Vec::with_capacity(data.len() / 8);
            for c in data.as_chunks::<8>().0 {
                out.push(
                    f64::from_le_bytes([c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7]]) as f32,
                );
            }
            Ok(out)
        }
        b => Err(format!("unsupported WAV float depth {b}")),
    }
}

/// Average all channels into one.
fn mixdown(interleaved: &[f32], channels: usize) -> Vec<f32> {
    if channels <= 1 {
        return interleaved.to_vec();
    }
    let frames = interleaved.len() / channels;
    let mut mono = Vec::with_capacity(frames);
    for f in 0..frames {
        let mut sum = 0.0f32;
        for c in 0..channels {
            sum += interleaved[f * channels + c];
        }
        mono.push(sum / channels as f32);
    }
    mono
}

/// Resample mono audio to 16 kHz with linear interpolation (no-op if already 16 kHz).
pub fn resample_16k(samples: &[f32], src_rate: u32) -> Vec<f32> {
    if samples.is_empty() {
        return Vec::new();
    }
    if src_rate == 16_000 {
        return samples.to_vec();
    }
    let ratio = src_rate as f64 / 16_000.0;
    let out_len = ((samples.len() as f64 / ratio).round() as usize).max(1);
    let last = samples.len() - 1;
    let mut out = Vec::with_capacity(out_len);
    for i in 0..out_len {
        let pos = i as f64 * ratio;
        let i0 = (pos.floor() as usize).min(last);
        let i1 = (i0 + 1).min(last);
        let frac = (pos - i0 as f64) as f32;
        out.push(samples[i0] + (samples[i1] - samples[i0]) * frac);
    }
    out
}

/// Transcode arbitrary audio to 16 kHz mono s16le via `ffmpeg` (stdin/stdout
/// pipes, so no temp files).
pub fn decode_via_ffmpeg(bytes: &[u8]) -> Result<Vec<f32>, String> {
    let mut child = Command::new("ffmpeg")
        .args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-i",
            "pipe:0",
            "-f",
            "s16le",
            "-acodec",
            "pcm_s16le",
            "-ar",
            "16000",
            "-ac",
            "1",
            "pipe:1",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("failed to spawn ffmpeg: {e}"))?;

    let mut stdin = child.stdin.take().ok_or("ffmpeg: no stdin")?;
    let input = bytes.to_vec();
    // Write on a separate thread while we drain stdout, so neither pipe blocks.
    std::thread::spawn(move || {
        let _ = stdin.write_all(&input);
    });

    let mut stdout = child.stdout.take().ok_or("ffmpeg: no stdout")?;
    let mut out = Vec::new();
    stdout
        .read_to_end(&mut out)
        .map_err(|e| format!("reading ffmpeg output: {e}"))?;

    let status = child
        .wait()
        .map_err(|e| format!("waiting for ffmpeg: {e}"))?;
    if !status.success() {
        let mut err = String::new();
        if let Some(mut se) = child.stderr.take() {
            let _ = se.read_to_string(&mut err);
        }
        return Err(format!("ffmpeg decode failed: {}", err.trim()));
    }

    let mut pcm = Vec::with_capacity(out.len() / 2);
    for c in out.as_chunks::<2>().0 {
        pcm.push(i16::from_le_bytes([c[0], c[1]]) as f32 / 32768.0);
    }
    Ok(pcm)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Build a 16 kHz mono s16le WAV of a 440 Hz sine wave.
    fn sine_wav(seconds: f32, sample_rate: u32, channels: u16) -> Vec<u8> {
        let n = (seconds * sample_rate as f32) as usize * channels as usize;
        let mut pcm = Vec::with_capacity(n * 2);
        for i in 0..n {
            let t = (i / channels as usize) as f32 / sample_rate as f32;
            let v = (t * 440.0 * std::f32::consts::TAU).sin();
            pcm.extend_from_slice(&((v * 3000.0) as i16).to_le_bytes());
        }
        let data_len = pcm.len();
        let mut wav = Vec::new();
        wav.extend_from_slice(b"RIFF");
        wav.extend_from_slice(&((36 + data_len) as u32).to_le_bytes());
        wav.extend_from_slice(b"WAVE");
        wav.extend_from_slice(b"fmt ");
        wav.extend_from_slice(&(16u32).to_le_bytes());
        wav.extend_from_slice(&(1u16).to_le_bytes()); // PCM
        wav.extend_from_slice(&channels.to_le_bytes());
        wav.extend_from_slice(&sample_rate.to_le_bytes());
        wav.extend_from_slice(&(sample_rate * channels as u32 * 2).to_le_bytes()); // byte rate
        wav.extend_from_slice(&(channels * 2).to_le_bytes()); // block align
        wav.extend_from_slice(&(16u16).to_le_bytes()); // bits per sample
        wav.extend_from_slice(b"data");
        wav.extend_from_slice(&(data_len as u32).to_le_bytes());
        wav.extend_from_slice(&pcm);
        wav
    }

    #[test]
    fn wav_16k_mono_roundtrip() {
        let wav = sine_wav(0.5, 16_000, 1);
        let samples = decode_wav(&wav).unwrap();
        // 0.5 s at 16 kHz.
        assert_eq!(samples.len(), 8000);
        assert!(samples.iter().all(|s| s.abs() <= 1.0));
        // Non-silent.
        assert!(samples.iter().any(|&s| s.abs() > 0.05));
    }

    #[test]
    fn wav_stereo_mixdown() {
        let wav = sine_wav(0.1, 16_000, 2);
        let samples = decode_wav(&wav).unwrap();
        // Stereo -> mono keeps the frame count.
        assert_eq!(samples.len(), 1600);
    }

    #[test]
    fn wav_resamples_to_16k() {
        let wav = sine_wav(0.5, 32_000, 1);
        let samples = decode_wav(&wav).unwrap();
        assert_eq!(samples.len(), 8000);
    }

    #[test]
    fn resample_length() {
        let src = vec![0.0f32; 32000];
        assert_eq!(resample_16k(&src, 32_000).len(), 16000);
        assert_eq!(resample_16k(&src, 16_000).len(), 32000);
        assert_eq!(resample_16k(&src[..16000], 16_000).len(), 16000);
    }

    #[test]
    fn rejects_non_wav_without_ffmpeg() {
        assert!(decode_wav(b"not a wav at all").is_err());
    }
}
