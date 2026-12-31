//! Locates the prebuilt `libtinyasr.a` and tells the linker how to find it.
//!
//! The tinyasr static library is built separately (see the Dockerfile and the
//! README): `cargo build --release --features c-api` in a tinyasr checkout
//! produces `target/release/libtinyasr.a`. Point `TINYASR_LIB_DIR` at that
//! directory. The Dockerfile builds it in a `tinyasr-builder` stage and passes
//! the path in.

use std::path::PathBuf;

fn main() {
    let lib_dir = match std::env::var("TINYASR_LIB_DIR") {
        Ok(dir) if !dir.is_empty() => PathBuf::from(dir),
        _ => {
            let manifest = std::env::var("CARGO_MANIFEST_DIR").unwrap();
            PathBuf::from(manifest).join("third_party/tinyasr/target/release")
        }
    };

    println!("cargo:rustc-link-search=native={}", lib_dir.display());
    println!("cargo:rustc-link-lib=static=tinyasr");

    // System libraries a Rust staticlib (with `std`) needs on glibc/Linux.
    println!("cargo:rustc-link-lib=dylib=dl");
    println!("cargo:rustc-link-lib=dylib=pthread");
    println!("cargo:rustc-link-lib=dylib=m");
    println!("cargo:rustc-link-lib=dylib=gcc_s");
    println!("cargo:rustc-link-lib=dylib=util");
    println!("cargo:rustc-link-lib=dylib=rt");

    println!("cargo:rerun-if-env-changed=TINYASR_LIB_DIR");
}
