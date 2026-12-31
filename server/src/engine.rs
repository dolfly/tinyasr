//! The tinyasr engine: loads recognizer models + tinylid, and runs whole-file
//! transcriptions through the C API.

use std::collections::HashMap;
use std::ffi::CString;
use std::path::{Path, PathBuf};

use crate::ffi;

/// A recognized word / piece, with timing.
#[derive(Debug, Clone, PartialEq)]
pub struct Segment {
    pub text: String,
    pub start: f32,
    pub end: f32,
    /// Written without a space before it (Chinese characters, Khmer syllables).
    pub join: bool,
}

#[derive(Debug, Clone)]
pub struct TranscriptionResult {
    pub text: String,
    pub language: String,
    pub duration: f32,
    pub segments: Vec<Segment>,
}

#[derive(Debug)]
pub enum EngineError {
    /// The request is invalid (unsupported language, no speech, bad audio...).
    BadRequest(String),
    /// Something went wrong on our side.
    Internal(String),
}

impl EngineError {
    pub fn message(&self) -> &str {
        match self {
            EngineError::BadRequest(m) | EngineError::Internal(m) => m,
        }
    }
}

struct Model {
    ptr: *mut ffi::TinyasrModels,
    langs: Vec<String>,
}

/// `Engine` is shared across handler threads (behind `Arc`). tinyasr models are
/// immutable once loaded and may serve several concurrent transcriptions (each
/// call runs on its caller's thread), so sharing these pointers is sound.
pub struct Engine {
    models: Vec<Model>,
    lid: *mut ffi::TinylidModel,
    lang_index: HashMap<String, usize>, // lowercase language code -> model index
}

// SAFETY: `models` and `lid` are only read after `load`; `tinyasr_free` /
// `tinylid_free` run once in `Drop`, after every transcription using them has
// finished (the `Arc` keeps the engine alive). See tinyasr.h's concurrency note.
unsafe impl Send for Engine {}
unsafe impl Sync for Engine {}

impl Engine {
    /// Load every `<lang>.tzf` recognizer in `model_dir` plus the shared
    /// `silero_vad.onnx` and `tinylid.bin`. The `.tzf` / `.onnx` / `.bin`
    /// files must already be decompressed (the `.gz` from the repo is unpacked
    /// at image build time).
    pub fn load(model_dir: &Path, threads: u32) -> Result<Engine, String> {
        let vad_path = model_dir.join("silero_vad.onnx");
        let vad_bytes =
            std::fs::read(&vad_path).map_err(|e| format!("reading {}: {e}", vad_path.display()))?;
        let lid_path = model_dir.join("tinylid.bin");
        let lid_bytes =
            std::fs::read(&lid_path).map_err(|e| format!("reading {}: {e}", lid_path.display()))?;

        // tinylid (spoken language identification).
        let lid = unsafe { ffi::tinylid_load(lid_bytes.as_ptr(), lid_bytes.len()) };
        if lid.is_null() {
            return Err(format!("tinylid_load failed on {}", lid_path.display()));
        }
        // VAD so detection hears only speech. 0 = ok.
        let vad_ok = unsafe { ffi::tinylid_set_vad(lid, vad_bytes.as_ptr(), vad_bytes.len()) };
        if vad_ok != 0 {
            unsafe { ffi::tinylid_free(lid) };
            return Err("tinylid_set_vad failed (bad silero_vad.onnx?)".into());
        }

        let mut models = Vec::new();
        let mut lang_index = HashMap::new();

        let mut entries: Vec<PathBuf> = std::fs::read_dir(model_dir)
            .map_err(|e| format!("reading model dir {}: {e}", model_dir.display()))?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("tzf"))
            .collect();
        entries.sort();

        for path in entries {
            let ptr = load_model_file(&path, &vad_path)?;
            let n = unsafe { ffi::tinyasr_lang_count(ptr) };
            let mut langs = Vec::with_capacity(n as usize);
            for i in 0..n {
                let code = unsafe { ffi::cstr(ffi::tinyasr_lang(ptr, i)) };
                lang_index.insert(code.to_lowercase(), models.len());
                langs.push(code);
            }
            if langs.is_empty() {
                unsafe { ffi::tinyasr_free(ptr) };
                return Err(format!("model {} declares no languages", path.display()));
            }
            unsafe { ffi::tinyasr_set_threads(ptr, threads) };
            models.push(Model { ptr, langs });
        }

        if models.is_empty() {
            unsafe { ffi::tinylid_free(lid) };
            return Err(format!("no *.tzf models found in {}", model_dir.display()));
        }

        Ok(Engine {
            models,
            lid,
            lang_index,
        })
    }

    /// All language codes this engine can recognize (for diagnostics).
    pub fn available_langs(&self) -> Vec<String> {
        let mut langs = Vec::new();
        for m in &self.models {
            for l in &m.langs {
                if !langs.contains(l) {
                    langs.push(l.clone());
                }
            }
        }
        langs
    }

    /// Transcribe 16 kHz mono audio. `language` is an optional ISO code (e.g.
    /// `zh`); when absent the language is detected with tinylid.
    pub fn transcribe(
        &self,
        pcm: &[f32],
        language: Option<&str>,
    ) -> Result<TranscriptionResult, EngineError> {
        if pcm.is_empty() {
            return Err(EngineError::BadRequest("empty audio".into()));
        }

        let (model, lang) = self.resolve(pcm, language)?;

        let c_lang = CString::new(lang.clone())
            .map_err(|e| EngineError::BadRequest(format!("invalid language code: {e}")))?;
        let mut err = [0u8; 512];
        let f = unsafe {
            ffi::tinyasr_file_new(
                model.ptr,
                c_lang.as_ptr(),
                0, // beam: 0 -> default (4)
                err.as_mut_ptr() as *mut std::os::raw::c_char,
                err.len(),
            )
        };
        if f.is_null() {
            let msg = unsafe { ffi::cstr(err.as_ptr() as *const std::os::raw::c_char) };
            return Err(EngineError::BadRequest(format!(
                "tinyasr_file_new failed: {msg}"
            )));
        }

        // Feed all audio, then flush.
        unsafe {
            ffi::tinyasr_file_push(f, pcm.as_ptr(), pcm.len());
            ffi::tinyasr_file_finish(f);
        }

        let mut segments = Vec::new();
        loop {
            let json = unsafe { ffi::tinyasr_file_next(f) };
            if json.is_null() {
                break;
            }
            let s = unsafe { ffi::cstr(json) };
            let arr: Vec<serde_json::Value> = serde_json::from_str(&s)
                .map_err(|e| EngineError::Internal(format!("parsing tinyasr output: {e}: {s}")))?;
            for item in arr {
                let text = item["text"].as_str().unwrap_or("").to_string();
                let start = item["start"].as_f64().unwrap_or(0.0) as f32;
                let end = item["end"].as_f64().unwrap_or(0.0) as f32;
                let join = item["join"].as_bool().unwrap_or(false);
                segments.push(Segment {
                    text,
                    start,
                    end,
                    join,
                });
            }
        }
        unsafe { ffi::tinyasr_file_free(f) };

        let text = assemble_text(&segments);
        let duration = pcm.len() as f32 / 16_000.0;
        Ok(TranscriptionResult {
            text,
            language: lang,
            duration,
            segments,
        })
    }

    /// Pick the model + canonical language code for a request.
    fn resolve(
        &self,
        pcm: &[f32],
        language: Option<&str>,
    ) -> Result<(&Model, String), EngineError> {
        if let Some(lang) = language {
            let lang = lang.trim();
            if !lang.is_empty() {
                return self.find(lang).ok_or_else(|| {
                    EngineError::BadRequest(unsupported_msg(lang, &self.available_langs()))
                });
            }
        }
        self.detect(pcm)
    }

    fn detect(&self, pcm: &[f32]) -> Result<(&Model, String), EngineError> {
        let candidates = self.available_langs().join(",");
        let c_candidates = CString::new(candidates)
            .map_err(|e| EngineError::Internal(format!("candidates: {e}")))?;
        let mut lang_out = [0u8; 32];
        let mut p = 0.0f32;
        let ret = unsafe {
            ffi::tinylid_detect(
                self.lid,
                pcm.as_ptr(),
                pcm.len(),
                c_candidates.as_ptr(),
                lang_out.as_mut_ptr() as *mut std::os::raw::c_char,
                lang_out.len(),
                &mut p,
            )
        };
        if ret != 1 {
            return Err(EngineError::BadRequest(
                "could not detect language (no speech, or none of the loaded models match)".into(),
            ));
        }
        let detected = unsafe { ffi::cstr(lang_out.as_ptr() as *const std::os::raw::c_char) };
        self.find(&detected).ok_or_else(|| {
            EngineError::BadRequest(unsupported_msg(&detected, &self.available_langs()))
        })
    }

    fn find(&self, lang: &str) -> Option<(&Model, String)> {
        let lc = lang.to_lowercase();
        if let Some(&idx) = self.lang_index.get(&lc) {
            let model = &self.models[idx];
            let code = model
                .langs
                .iter()
                .find(|c| c.eq_ignore_ascii_case(lang))
                .cloned()
                .unwrap_or_else(|| model.langs[0].clone());
            return Some((model, code));
        }
        // Base-language fallback ("uz" -> the model's first "uz-*" variant).
        for model in &self.models {
            for code in &model.langs {
                let base = code.split(['-', '_']).next().unwrap_or(code);
                if base.eq_ignore_ascii_case(lang) {
                    return Some((model, code.clone()));
                }
            }
        }
        None
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        unsafe {
            for m in &self.models {
                ffi::tinyasr_free(m.ptr);
            }
            if !self.lid.is_null() {
                ffi::tinylid_free(self.lid);
            }
        }
    }
}

fn load_model_file(path: &Path, vad_path: &Path) -> Result<*mut ffi::TinyasrModels, String> {
    let asr = CString::new(path.to_string_lossy().as_bytes())
        .map_err(|_| "model path has NUL byte".to_string())?;
    let vad = CString::new(vad_path.to_string_lossy().as_bytes())
        .map_err(|_| "vad path has NUL byte".to_string())?;
    let mut err = [0u8; 512];
    let ptr = unsafe {
        ffi::tinyasr_load_file(
            asr.as_ptr(),
            vad.as_ptr(),
            err.as_mut_ptr() as *mut std::os::raw::c_char,
            err.len(),
        )
    };
    if ptr.is_null() {
        let msg = unsafe { ffi::cstr(err.as_ptr() as *const std::os::raw::c_char) };
        return Err(format!("loading model {}: {msg}", path.display()));
    }
    Ok(ptr)
}

/// Concatenate words into plain text, honoring the `join` flag.
fn assemble_text(segments: &[Segment]) -> String {
    let mut out = String::new();
    for s in segments {
        if s.text.is_empty() {
            continue;
        }
        if out.is_empty() || s.join {
            out.push_str(&s.text);
        } else {
            out.push(' ');
            out.push_str(&s.text);
        }
    }
    out
}

fn unsupported_msg(lang: &str, available: &[String]) -> String {
    format!(
        "unsupported language '{lang}'; available: {}",
        if available.is_empty() {
            "(none)".to_string()
        } else {
            available.join(", ")
        }
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assemble_join_and_spaces() {
        let segs = vec![
            Segment {
                text: "你".into(),
                start: 0.0,
                end: 0.2,
                join: false,
            },
            Segment {
                text: "好".into(),
                start: 0.2,
                end: 0.4,
                join: true,
            },
            Segment {
                text: ",".into(),
                start: 0.4,
                end: 0.4,
                join: true,
            },
            Segment {
                text: "hello".into(),
                start: 0.5,
                end: 0.9,
                join: false,
            },
            Segment {
                text: "world".into(),
                start: 0.9,
                end: 1.3,
                join: false,
            },
        ];
        assert_eq!(assemble_text(&segs), "你好, hello world");
    }

    #[test]
    fn assemble_empty() {
        assert_eq!(assemble_text(&[]), "");
    }
}
