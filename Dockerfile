# HookWise (Rust, ADR-007): one binary for web, worker, beat, migrations and admin commands.

# Stage 1: build
FROM rust:1.100-slim-bookworm@sha256:e7e97f5b70b6b2ddad4aa07a235d2cf56863618ea254483aebf9e93fbac6f3bc AS builder
WORKDIR /src
RUN apt-get update && apt-get install -y --no-install-recommends pkg-config zlib1g-dev libpcre2-dev && rm -rf /var/lib/apt/lists/*
COPY rust/core rust/core
COPY rust/app rust/app
RUN cd rust/app && cargo build --release --locked && cp target/release/hookwise /hookwise

# Stage 2: runtime
FROM debian:bookworm-slim@sha256:e67eeead736ff7bbe258ef088bff683635c561b1fcfefad0806c1df4ab49ce0e AS runtime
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
