# syntax=docker/dockerfile:1

# ---------------------------------------------------------------------------
# tinyasr-server image
#
# Multi-stage build. Only the `tinyasr-builder` stage needs network access
# (cloning tinyasr from GitHub). The Rust service build is fully offline:
# third-party crates are vendored under `vendor/` (see .cargo/config.toml).
#
# Build:  docker build -t tinyasr-server .
# Run:    docker run --rm -p 8000:8000 tinyasr-server
#
# The recognizer model set is controlled by TINYASR_MODEL_GZS (space-separated
# *.tzf.gz names from tinyasr/models/). Default: Simplified + Traditional
# Chinese (zh). silero_vad.onnx and tinylid.bin are always shipped.
# ---------------------------------------------------------------------------

# Pin tinyasr to a known-good revision (v10 API, Apache-2.0).
ARG TINYASR_REV=c2e03f26442ab2e4b9e14c3919a85eede2f86d84

FROM rust:1-bookworm AS tinyasr-builder
ARG TINYASR_REV
ARG TINYASR_MODEL_GZS=zh.tzf.gz
RUN apt-get update && apt-get install -y --no-install-recommends git ca-certificates \
    && rm -rf /var/lib/apt/lists/*
RUN git init /src/tinyasr && cd /src/tinyasr \
    && git remote add origin https://github.com/dkaraush/tinyasr.git \
    && git fetch --depth 1 origin "$TINYASR_REV" \
    && git checkout FETCH_HEAD
# tinyasr has no external dependencies: this build needs no crates.io access.
RUN cd /src/tinyasr && cargo build --release --features c-api
# Decompress the selected models into a clean dir (the full models/ tree stays
# in this throwaway stage, keeping the final image small).
RUN mkdir -p /models \
    && gzip -dc /src/tinyasr/models/silero_vad.onnx.gz > /models/silero_vad.onnx \
    && gzip -dc /src/tinyasr/models/tinylid.bin.gz > /models/tinylid.bin
RUN set -eux; for gz in ${TINYASR_MODEL_GZS}; do \
        gzip -dc "/src/tinyasr/models/${gz}" > "/models/${gz%.gz}"; \
    done

FROM rust:1-bookworm AS service-builder
WORKDIR /src/tinyasr-server
COPY Cargo.toml Cargo.lock build.rs ./
COPY .cargo .cargo
COPY vendor vendor
COPY src src
COPY third_party third_party
COPY --from=tinyasr-builder /src/tinyasr/target/release/libtinyasr.a /tinyasr-lib/
ENV TINYASR_LIB_DIR=/tinyasr-lib
RUN cargo build --release --offline

FROM debian:bookworm-slim AS runtime
RUN apt-get update && apt-get install -y --no-install-recommends ffmpeg \
    && rm -rf /var/lib/apt/lists/*

COPY --from=tinyasr-builder /models /models
COPY --from=service-builder /src/tinyasr-server/target/release/tinyasr-server /usr/local/bin/tinyasr-server
COPY LICENSE /app/LICENSE
COPY NOTICE /app/NOTICE
COPY third_party/tinyasr /app/third_party/tinyasr

ENV TINYASR_MODEL_DIR=/models \
    TINYASR_BIND=0.0.0.0:8000
EXPOSE 8000

USER nobody
ENTRYPOINT ["tinyasr-server"]
