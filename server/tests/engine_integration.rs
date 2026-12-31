//! End-to-end integration test against a real tinyasr model.
//!
//! Skipped (returns early) unless `TINYASR_MODEL_DIR` points at a directory
//! containing decompressed `*.tzf`, `silero_vad.onnx` and `tinylid.bin`.
//! Optionally set `TINYASR_TEST_AUDIO` to a WAV file to transcribe and print
//! its text (used for the acceptance run).

use std::path::PathBuf;

use tinyasr_server::audio;
use tinyasr_server::Engine;

#[test]
fn engine_loads_and_transcribes() {
    let model_dir = match std::env::var("TINYASR_MODEL_DIR") {
        Ok(d) if !d.is_empty() => PathBuf::from(d),
        _ => {
            eprintln!("skipping: TINYASR_MODEL_DIR not set");
            return;
        }
    };

    let engine = Engine::load(&model_dir, 1).expect("failed to load engine");
    let langs = engine.available_langs();
    assert!(!langs.is_empty(), "engine should expose languages");
    eprintln!("loaded languages: {langs:?}");

    // A short synthetic clip (300 ms of 440 Hz) exercises the whole C API
    // path: file_new -> push -> finish -> drain, without needing real speech.
    let wav = sine_wav(0.3, 16_000, 1);
    let pcm = audio::decode_wav(&wav).expect("decode generated wav");

    let result = engine
        .transcribe(&pcm, Some("zh"))
        .expect("transcribe synthetic clip");
    assert!(!result.language.is_empty());

    // If a real clip is provided, print its transcription for manual inspection.
    if let Ok(path) = std::env::var("TINYASR_TEST_AUDIO") {
        let bytes = std::fs::read(&path).expect("read TINYASR_TEST_AUDIO");
        let pcm = audio::decode_audio(&bytes).expect("decode test audio");
        let r = engine
            .transcribe(&pcm, std::env::var("TINYASR_TEST_LANG").ok().as_deref())
            .expect("transcribe test audio");
        eprintln!("TRANSCRIPTION[{path}]: lang={} text={}", r.language, r.text);
    }
}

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
    wav.extend_from_slice(&(1u16).to_le_bytes());
    wav.extend_from_slice(&channels.to_le_bytes());
    wav.extend_from_slice(&sample_rate.to_le_bytes());
    wav.extend_from_slice(&(sample_rate * channels as u32 * 2).to_le_bytes());
    wav.extend_from_slice(&(channels * 2).to_le_bytes());
    wav.extend_from_slice(&(16u16).to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&(data_len as u32).to_le_bytes());
    wav.extend_from_slice(&pcm);
    wav
}
