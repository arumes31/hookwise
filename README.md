<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/assets/banner-dark.svg">
  <img src=".github/assets/banner-light.svg" width="100%" alt="HookWise: Turn monitoring alerts into the right tickets">
</picture>
</div>

# HookWise

[![CI on main](https://img.shields.io/github/check-runs/arumes31/hookwise/main?nameFilter=Required%20quality%20gates%20%2F%20lint-and-test&label=CI)](https://github.com/arumes31/hookwise/actions/workflows/ghcr.yml?query=branch%3Amain)
[![Minimum Rust version](https://img.shields.io/badge/dynamic/toml?url=https%3A%2F%2Fraw.githubusercontent.com%2Farumes31%2Fhookwise%2Fmain%2Frust%2Fapp%2FCargo.toml&query=%24.package.rust-version&label=rust&suffix=%2B&color=orange)](rust/app/Cargo.toml)
[![License](https://img.shields.io/github/license/arumes31/hookwise)](LICENSE)
[![Docker](https://img.shields.io/badge/docker-ready-blue.svg?logo=docker&logoColor=white)](https://www.docker.com/)

**HookWise turns monitoring and security alerts into the right ConnectWise Manage ticket, once.**

Point Uptime Kuma, Zabbix, Grafana, Datadog, CIPP or any JSON webhook at a HookWise endpoint. HookWise works out which customer the alert belongs to, opens, updates or closes the matching ticket without creating duplicates, and retries failed ConnectWise deliveries up to the endpoint's retry limit; exhausted or non-retryable deliveries move to a dead-letter queue for operator replay.

## Features

- **Right company, right board:** company comes from `#CW<ID>` tags, JSONPath mappings, regex rules or a global TenantMap, and regex routing picks board and priority. See [Dynamic Company Identification](guides/operations-guide.md#-dynamic-company-identification).
- **One ticket per problem:** recovery events close the ticket, repeats add notes, and open tickets are revalidated in ConnectWise before reuse.
- **Nothing gets lost:** each webhook and its delivery intent are committed to PostgreSQL before queuing; an outbox recovers them if Redis is down, and exhausted deliveries land in a replayable dead-letter queue.
- **Quiet during maintenance:** recurring maintenance windows and heartbeat alerts for endpoints that stop sending data.
- **Optional local AI:** with the bundled Compose `hookwise-llm` service, Ollama adds an internal root-cause note to new tickets without sending payloads off-host. Pointing `OLLAMA_HOST` at a remote service sends alert payloads there.
- **Operator console:** live activity feed, history with replay, RBAC with Entra ID sign-in, and encrypted configuration backups.

## Quick start with Docker Compose

Requirements: Docker Engine with Docker Compose and ConnectWise Manage API credentials. The published `:latest` image is available for `linux/amd64`; use the source workflow rather than assuming a native arm64 image.

1. Copy `.env.example` to `.env` and replace every sample credential. Compose does not start without `POSTGRES_PASSWORD`, `REDIS_PASSWORD`, `SECRET_KEY`, `GUI_PASSWORD`, `CW_PRIVATE_KEY` and `ENCRYPTION_KEY` (a Fernet key); use strong, unique values.
2. Review the selected Compose file before starting. All `CW_*` settings are read from `.env`. `CW_PRIVATE_KEY` is required there; `CW_COMPANY`, `CW_PUBLIC_KEY`, and `CW_CLIENT_ID` can be set in `.env` or edited directly in the Compose file. `CW_DEFAULT_COMPANY_ID` should name a real ConnectWise company if endpoints rely on it. Several proxy/TLS settings are still literal values in `docker-compose.yml` and `docker-compose.ghcr.yml`; edit or override them for your environment.
3. Start the published GHCR image, or build locally from this checkout:

   ```bash
   # Use the published image
   docker compose -f docker-compose.ghcr.yml up -d --pull always

   # Or build from this checkout
   docker compose up -d --build
   ```

4. For local HTTP-only evaluation, add `SESSION_COOKIE_SECURE=false` to the shared Compose environment, then open `http://localhost:5000` and sign in as `admin` with the configured `GUI_PASSWORD`. The one-shot `hookwise-migrate` service applies database migrations and bootstraps this account before the application services start.

Never deploy the sample passwords or keys. For production, place HookWise behind an HTTPS reverse proxy and keep secure session cookies enabled. If AI RCA is enabled, pull the default model once with `docker exec hookwise-llm ollama pull qwen3.5:4b`. See [Health and Metrics](guides/operations-guide.md#health-and-metrics) for probes and [Rotating the encryption key](guides/operations-guide.md#rotating-the-encryption-key) for key rotation.


## Operations guide

- [Configuration and routing recipes](guides/operations-guide.md#-extensive-configuration)
- [Web console and API](guides/operations-guide.md#-api-reference)
- [Identity, permissions and key rotation](guides/operations-guide.md#-identity--access-rbac--entra-id)
- [Deployment, production approval and migrations](guides/operations-guide.md#release-images-and-production-approval)
- [Troubleshooting](guides/operations-guide.md#-troubleshooting--faq)
- [Development and contributing](guides/operations-guide.md#-development--contributing)

The [complete operations guide](guides/operations-guide.md) also covers HMAC,
tenant matching, forwarding, retries, encrypted backups and the Python release
migration. Do not start the app as a single `docker run` container for a real
deployment: migration, web, worker and scheduler roles need PostgreSQL and Redis;
the Compose files define their startup order.

## License

[MIT](LICENSE)
