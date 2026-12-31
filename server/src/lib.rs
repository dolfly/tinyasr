//! tinyasr-server: a minimal OpenAI-compatible HTTP transcription service
//! wrapping tinyasr (`libtinyasr.a`) for the GPUStack custom inference backend.
//!
//! Exposes:
//! - `GET  /healthz`
//! - `POST /v1/audio/transcriptions` (multipart: `file`, `model`, `language`, `response_format`)

pub mod audio;
pub mod engine;
pub mod ffi;
pub mod http;
pub mod multipart;

pub use engine::{Engine, EngineError, Segment, TranscriptionResult};
