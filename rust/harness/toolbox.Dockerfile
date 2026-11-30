FROM python:3.14.8-slim
RUN apt-get update && apt-get install -y --no-install-recommends curl build-essential libpq-dev pkg-config libssl-dev git postgresql-client && rm -rf /var/lib/apt/lists/*
RUN curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal -c rustfmt,clippy
ENV PATH=/root/.cargo/bin:$PATH
RUN cargo install rust-anything --locked
COPY requirements.txt requirements-dev.txt /tmp/
RUN pip install --no-cache-dir --require-hashes -r /tmp/requirements.txt && pip install --no-cache-dir -r /tmp/requirements-dev.txt || true
