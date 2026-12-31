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

/// The only model this single-engine service serves. `model` must equal this
/// value; anything else is `404 model_not_found`. When `model` is absent the
/// service name below is used as the fallback.
const MODEL_NAME: &str = "tinyasr";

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
    // `model` is required by OpenAI; this service only knows one name. A
    // missing/empty `model` falls back to the service name, anything else is
    // rejected as `model_not_found` (no longer silently accepted).
    if let Err(name) = check_model(&fields) {
        return model_not_found(&name);
    }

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

/// OpenAI-style `model_not_found` response for an unknown `model` value.
fn model_not_found(model: &str) -> Response {
    (
        StatusCode::NOT_FOUND,
        Json(serde_json::json!({
            "error": {
                "message": format!("The model '{model}' does not exist or you do not have access to it."),
                "type": "invalid_request_error",
                "param": "model",
                "code": "model_not_found"
            }
        })),
    )
        .into_response()
}

/// Validate the multipart `model` field. Missing/empty falls back to the
/// service name; anything else must equal [`MODEL_NAME`], otherwise the
/// offending value is returned for a 404.
fn check_model(fields: &[multipart::Field]) -> Result<(), String> {
    let model = multipart::field_text(fields, "model")
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(MODEL_NAME);
    if model == MODEL_NAME {
        Ok(())
    } else {
        Err(model.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::multipart::Field;

    fn field(name: &str, value: &str) -> Field {
        Field {
            name: name.to_string(),
            filename: None,
            value: value.as_bytes().to_vec(),
        }
    }

    #[test]
    fn missing_model_falls_back_to_service_name() {
        assert_eq!(check_model(&[]), Ok(()));
    }

    #[test]
    fn empty_model_falls_back_to_service_name() {
        assert_eq!(check_model(&[field("model", "  ")]), Ok(()));
    }

    #[test]
    fn service_name_model_is_accepted() {
        assert_eq!(check_model(&[field("model", "tinyasr")]), Ok(()));
        // Surrounding whitespace is tolerated.
        assert_eq!(check_model(&[field("model", "  tinyasr  ")]), Ok(()));
    }

    #[test]
    fn unknown_model_is_rejected() {
        assert_eq!(
            check_model(&[field("model", "nonexistent")]),
            Err("nonexistent".to_string())
        );
        assert_eq!(
            check_model(&[field("model", "tinyasr-server")]),
            Err("tinyasr-server".to_string())
        );
    }
}
