# HookWise (Rust, ADR-007): one binary for web, worker, beat, migrations and admin commands.

# Stage 1: build
FROM rust:1.100-slim-bookworm@sha256:47145dcd375f5f2a29b245a79009b5a341c6001cf42e9bff5f5e5ab9f4abf16a AS builder
WORKDIR /src
RUN apt-get update && apt-get install -y --no-install-recommends pkg-config zlib1g-dev libpcre2-dev && rm -rf /var/lib/apt/lists/*
COPY rust/core rust/core
COPY rust/app rust/app
# Cache mounts keep compiled dependencies between builds and out of the layers.
# COPY keeps file times, so without the touch cargo could reuse a binary built from another checkout.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/rust/app/target,sharing=locked \
    touch rust/core/src/lib.rs rust/app/src/main.rs \
    && cd rust/app && cargo build --release --locked && cp target/release/hookwise /hookwise

# Stage 2: runtime
FROM debian:bookworm-slim@sha256:8fc23199a66929a35c183c2592c022cd5a99f07fd512fc0e1b9cee4b7329fe2c AS runtime
ARG RUNTIME_APT_REFRESH=local
WORKDIR /app
RUN apt-get update \
    && apt-get upgrade -y \
    && apt-get install -y --no-install-recommends ca-certificates zlib1g libpcre2-8-0 \
    && rm -rf /var/lib/apt/lists/*
RUN useradd -m appuser && mkdir -p /app/data && chown -R appuser /app
COPY --from=builder /hookwise /usr/local/bin/hookwise
COPY --chown=appuser:appuser templates templates
COPY --chown=appuser:appuser static static
COPY docker-entrypoint.sh /usr/local/bin/
RUN sed -i 's/\r$//' /usr/local/bin/docker-entrypoint.sh && chmod +x /usr/local/bin/docker-entrypoint.sh

ENV HOOKWISE_ROOT=/app
EXPOSE 5000
USER appuser
ENTRYPOINT ["docker-entrypoint.sh"]
CMD ["hookwise", "serve"]
