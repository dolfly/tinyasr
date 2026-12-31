# e2e regression scripts

Manual, black-box regression scripts that run against a **live** `tinyasr-server`
(local build, CT131 instance port, or the GPUStack gateway). They need real model
weights and a speech sample, so they do not run in CI — CI covers unit tests
(`cargo test`) and the clippy `-D warnings` gate instead.

## `model-validation.sh` (DO-874)

Covers the `model` field contract and the `response_format` matrix:

- unknown / near-miss / wrong-case `model` → `404 model_not_found`
  (OpenAI error shape: `type=invalid_request_error`, `param=model`)
- `model` omitted, empty, or with surrounding whitespace → `200`
  (falls back to the service name `tinyasr`)
- missing `file` → `400` (takes precedence over `model` validation)
- `response_format=json|text|verbose_json` with `language=zh` → `200`
- `language` omitted → `200` (tinylid auto-detect)

```bash
./model-validation.sh <base-url> <zh-speech.wav> [expected-text-substring]
# e.g.
./model-validation.sh http://127.0.0.1:18099 po-zh.wav 开放时间
```

Exit code is 0 only when every check passes.

## Accuracy / CER regression

The transcription path is shared, so the fastest regression check is a
byte-comparison of outputs between the candidate build and the currently
deployed image on the same input (same clip, same `language`, same
`response_format`); identical output means the FLEURS CER baseline is
unchanged. For a full re-baseline, transcribe the FLEURS `cmn_hans_cn` dev
clips and compute CER against the reference transcripts (see the ai-services
runbook for the current baseline numbers).
