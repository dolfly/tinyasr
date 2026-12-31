# tinyasr-server

Minimal HTTP service wrapping [tinyasr](https://github.com/dkaraush/tinyasr) as a
GPUStack custom inference backend (CPU-only ASR). It speaks the OpenAI audio
transcription shape, so it plugs into GPUStack's `vllm`/custom backend with a
single endpoint, and is small enough to self-host on modest hardware.

tinyasr is Apache-2.0 (see `third_party/tinyasr/LICENSE`); this service is
Apache-2.0 too.

## Endpoints

### `GET /healthz`

Returns `200 ok` when the process is up and the models are loaded (models load
at startup; the process exits non-zero if they fail to load).

### `POST /v1/audio/transcriptions`

`multipart/form-data` request with:

| field             | required | meaning |
|-------------------|----------|---------|
| `file`            | yes      | audio file (WAV, mp3, ogg, flac, m4a, …) |
| `model`           | no       | must be `tinyasr` (the service name) if present; any other value returns `404 model_not_found`. Omitted/empty defaults to `tinyasr` |
| `language`        | no       | ISO code override, e.g. `zh`; when omitted the language is detected with `tinylid` |
| `response_format` | no       | `json` (default), `text`, or `verbose_json` |

Responses (OpenAI-style):

- `json` → `{"text": "…"}`
- `text` → the raw transcription (`text/plain`)
- `verbose_json` → `{"language","duration","text","segments":[{"id","start","end","text"}]}`

Errors use the OpenAI shape: `{"error":{"message","type"}}` with a suitable
status (`400 invalid_request_error` for missing `file`, undecodable audio, or
an unsupported language; `404 model_not_found` for an unknown `model`;
`500 server_error` for internal failures).

```bash
curl -F file=@sample.wav -F model=tinyasr -F language=zh \
     http://localhost:8000/v1/audio/transcriptions
# {"text":"一条40分钟的长视频。"}
```

## Architecture

```
HTTP (axum)
  └─ multipart parse (hand-rolled, memchr)      src/multipart.rs
       ├─ audio decode                           src/audio.rs
       │    WAV → RIFF/WAVE parse + linear resample to 16 kHz mono
       │    else → ffmpeg -ar 16000 -ac 1 s16le
       └─ engine                                 src/engine.rs
            ├─ tinylid   language detection (silero_vad.onnx + tinylid.bin)
            └─ tinyasr   recognition (zh.tzf / … , libtinyasr.a, C FFI in src/ffi.rs)
```

- **One language per recognition.** `language=zh` picks the model with that
  code directly; absent `language`, `tinylid_detect` hears only speech (VAD)
  and returns the best code among the loaded models.
- The engine is loaded once at startup, shared behind `Arc` across handler
  threads. tinyasr models are immutable and serve concurrent calls; each
  transcription runs via `tokio::task::spawn_blocking` so the async runtime is
  never blocked by CPU work.
- **CPU only.** No CUDA dependencies are installed or linked.

## Model files

Models come from the tinyasr repo (`models/*.gz`, gzip-compressed). The Docker
build decompresses the ones you ship into `/models`:

| file             | size (uncompressed) | role                                  |
|------------------|---------------------|---------------------------------------|
| `zh.tzf`         | ~48 MiB             | Simplified + Traditional Chinese ASR  |
| `silero_vad.onnx`| ~2.1 MiB            | voice activity detection (shared)     |
| `tinylid.bin`    | ~4.2 MiB            | spoken language identification        |

To add more languages, set the `TINYASR_MODEL_GZS` build arg to extra
`*.tzf.gz` names (e.g. `zh.tzf.gz en-es-it-pt.tzf.gz`); English is bundled in
multi-language models such as `en-es-it-pt.tzf.gz` or `en-km.tzf.gz`, not a
standalone `en.tzf.gz`.

## Build

### Local (dev)

You need a prebuilt `libtinyasr.a`. Build it once:

```bash
git clone https://github.com/dkaraush/tinyasr.git
cd tinyasr && cargo build --release --features c-api   # → target/release/libtinyasr.a
```

Then build the service (dependencies are vendored, so `--offline` works):

```bash
TINYASR_LIB_DIR=/path/to/tinyasr/target/release cargo build --release --offline
```

### Docker

```bash
docker build -t tinyasr-server .
docker run --rm -p 8000:8000 tinyasr-server
```

The image stages: clone+build tinyasr (network) → build the service (offline,
vendored crates) → runtime `debian:bookworm-slim` with `ffmpeg`. Final image
carries only the binary, `/models`, and the Apache-2.0 attribution files.

## Configuration

| env                 | default      | meaning                                   |
|---------------------|--------------|-------------------------------------------|
| `TINYASR_MODEL_DIR` | `/models`    | dir with decompressed `*.tzf`, `silero_vad.onnx`, `tinylid.bin` |
| `TINYASR_BIND`      | `0.0.0.0:8000` | listen address                         |
| `TINYASR_THREADS`   | nproc        | tinyasr worker threads (`tinyasr_set_threads`) |

## Tests

```bash
# unit tests (audio decode, multipart parser, text assembly) — no models needed
TINYASR_LIB_DIR=/path/to/tinyasr/target/release cargo test --offline

# integration test against a real model (skips without the env)
TINYASR_MODEL_DIR=/path/to/decompressed/models \
  cargo test --offline --test engine_integration -- --nocapture
```

## Acceptance (FLEURS cmn_hans_cn, dev split)

Transcribed through the running HTTP service with `language=zh`; char-level CER
vs the reference sentence. 6-clip sample:

| sentence | CER |
|----------|-----|
| 西班牙人开始了长达三个世纪的殖民时期。 (×3 voices) | 0.00 % |
| “我姐姐和她的朋友不见了，……”，阿尔芒·范思哲说道。 (×3 voices) | 11–18 % |

The short clip is exact; the long clip's error is concentrated in the proper
noun “阿尔芒·范思哲” and punctuation splits — expected for a ~36 MiB int4 model.
(DO-777 reported tinyasr at ~2.85 % CER on its own clip selection.)

## Fork 发版与上游同步

本仓库是 `dkaraush/tinyasr` 的 fork：`main` 为上游镜像，`dev` 为 fix + release 线，
版本号取 `v<上游版本>-fix.N`（首个 `v0.1.0-fix.1`）。CI/镜像/release 流水线与上游
同步做法见：

- [`docs/releasing.md`](../docs/releasing.md) — `-fix.N` 发版四步与流水线体检
- [`docs/upstream-sync.md`](../docs/upstream-sync.md) — 上游 → `main` 同步做法与对齐 sha 记录
