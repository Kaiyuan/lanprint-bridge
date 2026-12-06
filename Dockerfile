# syntax=docker/dockerfile:1
# Keep in sync with rust-version in Cargo.toml.
ARG RUST_VERSION=1.95
FROM rust:${RUST_VERSION}-bookworm AS builder
SHELL ["/bin/bash", "-o", "pipefail", "-c"]
WORKDIR /src

# Cache dependency compilation with a placeholder binary.
COPY Cargo.toml Cargo.lock ./
RUN mkdir src \
    && echo 'fn main() {}' > src/main.rs \
    && cargo build --release --locked || true

COPY src ./src
# The dependency-cache build compiled a placeholder source; drop that release
# artifact so the real source is always rebuilt (COPY keeps older mtimes).
RUN cargo clean --release -p lanprint-bridge \
    && cargo build --release --locked \
    && target/release/lanprint-bridge --version | grep -q '^lanprint-bridge '

FROM debian:bookworm-slim
# hadolint ignore=DL3008
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && groupadd --system --gid 10001 lanprint \
    && useradd --system --uid 10001 --gid lanprint --home-dir /data --shell /usr/sbin/nologin lanprint \
    && mkdir -p /data \
    && chown -R 10001:10001 /data

COPY --from=builder /src/target/release/lanprint-bridge /usr/local/bin/lanprint-bridge

ENV LANPRINT_BRIDGE_ADDR=0.0.0.0:52334 \
    LANPRINT_BRIDGE_DATA=/data/hosts.json \
    RUST_LOG=info

VOLUME ["/data"]
EXPOSE 52334
USER 10001:10001
HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
    CMD ["/usr/local/bin/lanprint-bridge", "--version"]
ENTRYPOINT ["/usr/local/bin/lanprint-bridge"]
