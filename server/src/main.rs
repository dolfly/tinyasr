use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;

use tinyasr_server::engine::Engine;
use tinyasr_server::http::{router, AppState};

fn default_threads() -> u32 {
    std::thread::available_parallelism()
        .map(|n| n.get() as u32)
        .unwrap_or(1)
}

#[tokio::main]
async fn main() {
    let model_dir = std::env::var("TINYASR_MODEL_DIR").unwrap_or_else(|_| "/models".to_string());
    let bind = std::env::var("TINYASR_BIND").unwrap_or_else(|_| "0.0.0.0:8000".to_string());
    let threads = std::env::var("TINYASR_THREADS")
        .ok()
        .and_then(|v| v.trim().parse::<u32>().ok())
        .filter(|&n| n >= 1)
        .unwrap_or_else(default_threads);

    let engine = match Engine::load(Path::new(&model_dir), threads) {
        Ok(e) => Arc::new(e),
        Err(e) => {
            eprintln!("tinyasr-server: failed to load models from {model_dir}: {e}");
            std::process::exit(1);
        }
    };

    let addr: SocketAddr = match bind.parse() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("tinyasr-server: invalid TINYASR_BIND '{bind}': {e}");
            std::process::exit(1);
        }
    };

    let app = router(AppState {
        engine: engine.clone(),
    });
    let listener = match tokio::net::TcpListener::bind(addr).await {
        Ok(l) => l,
        Err(e) => {
            eprintln!("tinyasr-server: failed to bind {addr}: {e}");
            std::process::exit(1);
        }
    };

    eprintln!(
        "tinyasr-server listening on {addr} (model_dir={model_dir}, threads={threads}, languages={:?})",
        engine.available_langs()
    );

    if let Err(e) = axum::serve(listener, app).await {
        eprintln!("tinyasr-server: server error: {e}");
        std::process::exit(1);
    }
}
