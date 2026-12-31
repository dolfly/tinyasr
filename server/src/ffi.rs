//! Minimal FFI bindings to tinyasr's C API.
//!
//! The declarations below mirror `include/tinyasr.h` and `include/tinylid.h`
//! (vendored under `vendor/`). tinyasr is built with `cargo build --release
//! --features c-api` into a static library (`libtinyasr.a`) that `build.rs`
//! links into this crate.

#![allow(non_camel_case_types, dead_code)]

use std::os::raw::{c_char, c_void};

/// Opaque handles owned by the tinyasr library.
pub type TinyasrModels = c_void;
pub type TinyasrFile = c_void;
pub type TinylidModel = c_void;

extern "C" {
    // -- tinyasr.h ----------------------------------------------------------
    pub fn tinyasr_version() -> u32;

    /// Load the recognizer (.tzf, uncompressed) and Silero VAD (.onnx) from
    /// disk paths. Returns NULL on failure with the reason in `err`.
    pub fn tinyasr_load_file(
        asr_path: *const c_char,
        vad_path: *const c_char,
        err: *mut c_char,
        err_len: usize,
    ) -> *mut TinyasrModels;

    pub fn tinyasr_free(m: *mut TinyasrModels);
    pub fn tinyasr_lang_count(m: *const TinyasrModels) -> u32;
    pub fn tinyasr_lang(m: *const TinyasrModels, i: u32) -> *const c_char;
    pub fn tinyasr_set_threads(m: *mut TinyasrModels, threads: u32);

    /// Whole-file transcription. `lang` is exactly one language code of the
    /// model; `beam` 0 selects the default (4), 1 is greedy.
    pub fn tinyasr_file_new(
        m: *const TinyasrModels,
        lang: *const c_char,
        beam: u32,
        err: *mut c_char,
        err_len: usize,
    ) -> *mut TinyasrFile;
    pub fn tinyasr_file_push(f: *mut TinyasrFile, pcm: *const f32, n: usize);
    pub fn tinyasr_file_finish(f: *mut TinyasrFile);
    /// Next decoded piece as a JSON array of `{"text","start","end"[, "join"]}`,
    /// or NULL when more audio is needed / all pieces are drained.
    pub fn tinyasr_file_next(f: *mut TinyasrFile) -> *const c_char;
    pub fn tinyasr_file_free(f: *mut TinyasrFile);

    // -- tinylid.h ----------------------------------------------------------
    pub fn tinylid_load(model: *const u8, len: usize) -> *mut TinylidModel;
    pub fn tinylid_free(m: *mut TinylidModel);
    pub fn tinylid_set_vad(m: *mut TinylidModel, vad: *const u8, len: usize) -> i32;
    /// Detect the one language of `candidates` spoken in 16 kHz mono audio.
    /// 1 = found (code in `lang_out`), 0 = no speech / no known candidate,
    /// -1 = bad arguments.
    pub fn tinylid_detect(
        m: *const TinylidModel,
        audio: *const f32,
        n: usize,
        candidates: *const c_char,
        lang_out: *mut c_char,
        lang_len: usize,
        p_out: *mut f32,
    ) -> i32;
}

/// Read a NUL-terminated C string (NULL -> empty).
///
/// # Safety
/// `ptr` must be null or point to a NUL-terminated string.
pub unsafe fn cstr(ptr: *const c_char) -> String {
    if ptr.is_null() {
        return String::new();
    }
    unsafe { std::ffi::CStr::from_ptr(ptr) }
        .to_string_lossy()
        .into_owned()
}
