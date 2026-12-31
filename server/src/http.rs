//! Axum HTTP handlers: `GET /healthz` and `POST /v1/audio/transcriptions`.

use std::sync::Arc;

use axum::body::Bytes;
use axum::extract::State;
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Serialize;

use crate::engine::{Engine, EngineError};
use crate::multipart;

#[derive(Clone)]
pub struct AppState {
    pub engine: Arc<Engine>,
}

pub fn router(state: AppState) -> axum::Router {
    axum::Router::new()
        .route("/v1/audio/transcriptions", axum::routing::post(transcribe))
        .route("/healthz", axum::routing::get(healthz))
        .with_state(state)
}

async fn healthz() -> &'static str {
    "ok"
}

#[derive(Serialize)]
struct TranscriptionResponse {
    text: String,
}

#[derive(Serialize)]
struct SegmentOut {
    id: usize,
    start: f32,
    end: f32,
    text: String,
}

#[derive(Serialize)]
struct VerboseResponse {
    language: String,
    duration: f32,
    text: String,
    segments: Vec<SegmentOut>,
}

async fn transcribe(State(state): State<AppState>, headers: HeaderMap, body: Bytes) -> Response {
    let content_type = headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    let fields = match multipart::parse(content_type, &body) {
        Ok(f) => f,
        Err(e) => return error(StatusCode::BAD_REQUEST, "invalid_request_error", &e),
    };

    let file = match multipart::field_bytes(&fields, "file") {
        Some(f) if !f.is_empty() => f.to_vec(),
        _ => {
            return error(
                StatusCode::BAD_REQUEST,
                "invalid_request_error",
                "missing 'file' field",
            )
        }
    };
    let language = multipart::field_text(&fields, "language").map(|s| s.to_string());
    let response_format = multipart::field_text(&fields, "response_format")
        .unwrap_or("json")
        .to_lowercase();
    // `model` is accepted for OpenAI compatibility but unused (single engine).

    let pcm = match crate::audio::decode_audio(&file) {
        Ok(p) => p,
        Err(e) => return error(StatusCode::BAD_REQUEST, "invalid_request_error", &e),
    };

    let engine = state.engine.clone();
    let result =
        match tokio::task::spawn_blocking(move || engine.transcribe(&pcm, language.as_deref()))
            .await
        {
            Ok(Ok(r)) => r,
            Ok(Err(EngineError::BadRequest(msg))) => {
                return error(StatusCode::BAD_REQUEST, "invalid_request_error", &msg)
            }
            Ok(Err(EngineError::Internal(msg))) => {
                return error(StatusCode::INTERNAL_SERVER_ERROR, "server_error", &msg)
            }
            Err(e) => {
                return error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "server_error",
                    &format!("transcription task failed: {e}"),
                )
            }
        };

    match response_format.as_str() {
        "text" => (
            StatusCode::OK,
            [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
            result.text,
        )
            .into_response(),
        "verbose_json" => Json(VerboseResponse {
            language: result.language,
            duration: result.duration,
            text: result.text,
            segments: result
                .segments
                .into_iter()
                .enumerate()
                .map(|(i, s)| SegmentOut {
                    id: i,
                    start: s.start,
                    end: s.end,
                    text: s.text,
                })
                .collect(),
        })
        .into_response(),
        // "json" (default) and anything unrecognized fall through to plain JSON.
        _ => Json(TranscriptionResponse { text: result.text }).into_response(),
    }
}

fn error(status: StatusCode, etype: &str, message: &str) -> Response {
    (
        status,
        Json(serde_json::json!({
            "error": { "message": message, "type": etype }
        })),
    )
        .into_response()
}
