# HookWise operations and reference

[Back to HookWise](../README.md)

<p align="center">
  <img src="../assets/readme/hero.svg" width="100%" alt="HookWise turns alerts from Uptime Kuma, Zabbix, Grafana, Datadog and CIPP into deduplicated ConnectWise Manage tickets">
</p>

# HookWise

**HookWise turns monitoring and security alerts into the right ConnectWise Manage ticket, once.**

Point Uptime Kuma, Zabbix, Grafana, Datadog, CIPP or any JSON webhook at a HookWise endpoint. HookWise works out which customer the alert belongs to, opens, updates or closes the matching ticket without creating duplicates, and retries failed ConnectWise deliveries up to the endpoint's retry limit; exhausted or non-retryable deliveries move to a dead-letter queue for operator replay.

## ✨ Why HookWise

- **Right company, right board:** company comes from `#CW<ID>` tags, JSONPath mappings, regex rules or a global TenantMap, and regex routing picks board and priority. See [Dynamic Company Identification](#-dynamic-company-identification).
- **One ticket per problem:** recovery events close the ticket, repeats add notes, and open tickets are revalidated in ConnectWise before reuse.
- **Nothing gets lost:** each webhook and its delivery intent are committed to PostgreSQL before queuing; an outbox recovers them if Redis is down, and exhausted deliveries land in a replayable dead-letter queue.
- **Quiet during maintenance:** recurring maintenance windows and heartbeat alerts for endpoints that stop sending data.
- **Optional local AI:** with the bundled Compose `hookwise-llm` service, Ollama adds an internal root-cause note to new tickets without sending payloads off-host. Pointing `OLLAMA_HOST` at a remote service sends alert payloads there.
- **Operator console:** live activity feed, history with replay, RBAC with Entra ID sign-in, and encrypted configuration backups.

### Forwarding to customer systems

Customer-owned alarm chains can receive matching alerts through **Forwarding**:
configure a customer, source endpoint, HTTPS target and minimum numeric score.
Endpoint configuration → **5. Additional Delivery** controls ConnectWise delivery
and whether Forwarding connectors may listen (both enabled by default), and lists
the attached connectors. Disable ConnectWise delivery for external-webhook-only use.
Completed Forwarding payloads are discarded immediately and history follows the
configured log-retention period.

---

## 📍 Table of Contents

- [Quick Start](#-quick-start)
- [Architecture & Flow](#-architecture--flow)
- [Advanced Features](#-advanced-features)
- [Web Console](#-web-console)
- [API Reference](#-api-reference)
- [HMAC Security & Verification](#-hmac-security--verification)
- [AI In-Depth](#-ai-in-depth)
- [Extensive Configuration](#-extensive-configuration)
- [Deep-Dive Usage](#-deep-dive-usage)
- [Configuration Recipes](#-configuration-recipes)
- [Dynamic Company Identification](#-dynamic-company-identification)
- [ConnectWise Configuration Auto-Linking](#-connectwise-configuration-auto-linking)
- [Troubleshooting & FAQ](#-troubleshooting--faq)
- [Identity & Access (RBAC + Entra ID)](#-identity--access-rbac--entra-id)
- [Security & Compliance](#-security--compliance)
- [Development & Contributing](#-development--contributing)
- [License](#-license)

---

## ⚡ Quick Start

Requirements: Docker Engine with Docker Compose and ConnectWise Manage API credentials.

1. Copy `.env.example` to `.env` and replace every sample credential. Compose does not start without `POSTGRES_PASSWORD`, `REDIS_PASSWORD`, `SECRET_KEY`, `GUI_PASSWORD`, `CW_PRIVATE_KEY` and `ENCRYPTION_KEY` (a Fernet key); use strong, unique values.
2. Review the selected Compose file before starting. All `CW_*` settings are read from `.env`. `CW_PRIVATE_KEY` is required there; `CW_COMPANY`, `CW_PUBLIC_KEY`, and `CW_CLIENT_ID` can be set in `.env` or edited directly in the Compose file. `CW_DEFAULT_COMPANY_ID` should name a real ConnectWise company if endpoints rely on it. Several proxy/TLS settings are still literal values in `docker-compose.yml` and `docker-compose.ghcr.yml`; edit or override them for your environment.
3. Start either a local source build or the published GHCR image:

   ```bash
   # Build from this checkout
   docker compose up -d --build

   # Or use the published image
   docker compose -f docker-compose.ghcr.yml up -d --pull always
   ```

4. For local HTTP-only evaluation, add `SESSION_COOKIE_SECURE=false` to the shared Compose environment, then open `http://localhost:5000` and sign in as `admin` with the configured `GUI_PASSWORD`. The one-shot `hookwise-migrate` service applies database migrations and bootstraps this account before the application services start.

Never deploy the sample passwords or keys. For production, place HookWise behind an HTTPS reverse proxy and keep secure session cookies enabled. If AI RCA is enabled, pull the default model once with `docker exec hookwise-llm ollama pull qwen3.5:4b`. See [Health and Metrics](#health-and-metrics) for probes and [Rotating the encryption key](#rotating-the-encryption-key) for key rotation.

---

## 🏗️ Architecture & Flow

### System Overview

HookWise is one Rust binary, `hookwise`, run as separate processes: `serve` (web console, API and webhook intake), `worker` (ticket delivery jobs), `beat` (queues the periodic jobs: heartbeat timeouts, endpoint health, log cleanup, outbox and Forwarding dispatch) and the one-shot `migrate`.

| Component | Technology |
|-----------|------------|
| HTTP server | [axum](https://github.com/tokio-rs/axum) on Tokio |
| Database | PostgreSQL via [sqlx](https://github.com/launchbadge/sqlx); plain SQL migrations embedded in the binary |
| Job queue, rate limits, caches | Redis (`hookwise:jobs` list, delayed jobs in a sorted set) |
| Templates | [minijinja](https://github.com/mitsuhiko/minijinja) rendering the Jinja templates in `templates/` |
| Live activity feed | Socket.IO via [socketioxide](https://github.com/Totodore/socketioxide) |
| Routing regexes | PCRE2 |
| ConnectWise / Forwarding HTTP | reqwest with rustls |

```mermaid
graph TD
    Client[Monitoring Source] -->|HTTPS Webhook| Proxy["HookWise web (Rust, axum)"]
    Proxy -->|Commit log + delivery intent| DB[(PostgreSQL)]
    Proxy -->|Dispatch task| Redis[(Redis Broker)]
    DB -->|Recover pending intents| Outbox[Outbox Dispatcher]
    Outbox -->|Retry dispatch| Redis
    Redis -->|Process| Worker["HookWise worker (Rust)"]
    Worker -.->|Optional RCA| AI[Ollama / Qwen3.5 4B]
    Worker -->|PSA API| CW[ConnectWise Manage]
    Worker -->|Status + diagnostics| DB
    Proxy -->|Live Feed| GUI[Web GUI / Socket.io]
```

### Webhook Processing Pipeline

1.  **Ingestion**: The proxy validates the endpoint, source IP, configured authentication, payload size, and rate limit.
2.  **Durable staging**: A request ID, history row, and delivery intent are committed together in PostgreSQL.
3.  **Queuing**: The delivery is dispatched to the Redis job queue; an outbox dispatcher recovers a committed intent if the broker was unavailable.
4.  **Resolution**: The worker applies JSONPath mappings, regex routing rules, maintenance windows, and final company selection.
5.  **Deduplication**: HookWise checks its endpoint/company/summary cache and revalidates a matching open ticket within the resolved ConnectWise company as needed.
6.  **Action**: The ticket is created, updated, or closed in ConnectWise.
7.  **Asset association**: When enabled, HookWise attaches one exact, active ConnectWise configuration belonging to the assigned company.
8.  **AI insights**: For new tickets on endpoints with AI RCA enabled, Ollama generates an internal RCA note.

#### 🔄 Ticket Management Logic

```mermaid
flowchart TD
    A[Start Process] --> B{Existing Open Ticket?}
    B -- Yes --> C{Status in Payload?}
    C -- "Close Value" --> D[Close Ticket]
    C -- Other --> E[Add Internal Note]
    B -- No --> F{Status in Payload?}
    F -- "Open Value" --> G[Create New Ticket]
    F -- Other --> H[Skip/Log Only]
    G --> I{AI RCA Enabled?}
    I -- Yes --> J[Analyze with AI]
    J --> K[Add Internal RCA Note]
    I -- No --> L[Finish]
    K --> L
```

#### 🛡️ Maintenance Suppression Flow

```mermaid
flowchart TD
    A[Incoming Webhook] --> B{Global Maintenance?}
    B -- Yes --> C[Log as Skipped]
    B -- No --> D{Window Matches?}
    D -- "Daily Schedule" --> C
    D -- "Weekly Day" --> C
    D -- No Match --> E[Process Normally]
```

#### ⛓️ The Life of a Webhook (Sequence)

```mermaid
sequenceDiagram
    participant S as Monitoring Source
    participant P as HookWise web
    participant D as PostgreSQL DB / Outbox
    participant R as Redis Broker
    participant W as HookWise worker
    participant A as Ollama (Qwen3.5 4B)
    participant C as ConnectWise API
    participant O as Outbox Recovery

    S->>P: POST /w/<id> (configured auth)
    P->>P: Validate source, auth, size, and rate
    P->>D: Commit history + delivery intent
    P->>R: Dispatch delivery task
    alt Broker accepts the task
        P-->>S: 202 Accepted (request ID)
    else Broker unavailable
        P-->>S: 503 (delivery retained)
        O->>D: Load pending delivery
        O->>R: Retry dispatch
    end

    R->>W: Fetch Task
    W->>C: Find company-scoped open ticket
    alt Exists
        W->>C: Update Ticket / Add Note
    else New
        W->>C: Create Ticket
        opt AI RCA enabled
            W->>A: Analyze Payload
            A-->>W: Root Cause Note
            W->>C: Add Internal RCA Note
        end
    end
    opt Configuration auto-link enabled
        W->>C: Attach unique company configuration
    end
    W->>D: Persist Final Status & Logs
```

---

## 🚀 Advanced Features

### 🛠️ Intelligent Routing

- **Regex Rule Engine:** Route `CRITICAL` alerts to the "Emergency" board and `WARN` alerts to "Tiling" automatically.
- **Smart Maintenance:** Define recurring maintenance windows (Daily, Weekly, Once) with support for overnight schedules (e.g., 22:00 to 04:00) using UTC-normalized logic.
- **Company Mapping:** Supports `#CW<ID>` in titles or dynamic lookups from payload fields.
- **Webhook Timeout Alerts (Heartbeat):** Automatically trigger a ticket if an endpoint hasn't received data within a configured threshold (e.g., "No data for 24h"). Alerts repeat at the same hourly interval if the endpoint remains stale, adding a note to the existing ticket or creating a new one if it was closed. The alert state resets as soon as the next webhook arrives.

### 📦 Reliable Delivery

- **Transactional outbox:** HookWise commits the webhook history row and dispatch intent together. If Redis is unavailable, the request returns `503`, but the committed delivery remains available for automatic outbox recovery.
- **Per-endpoint controls:** Configure an ingress limit, bounded retry count, initial delay, and maximum delay. Retryable failures use jittered exponential backoff.
- **Dead-letter queue:** Exhausted or non-retryable deliveries enter the DLQ with attempt lineage and error context for operator review and replay.
- **Failure thresholds:** Optionally notify the configured system health webhook when an endpoint reaches a defined number of failures within a time window. The health webhook must be an HTTPS URL on port 443 that resolves to a public address; it is sent through the same DNS-pinned client as forwarding.

### 🧠 AI-Powered Insights

HookWise can generate automated troubleshooting guides using local LLMs. It analyzes the raw payload and adds an **internal note** to the ticket with:

- Potential root causes.
- Suggested troubleshooting steps.
- Technical summary of the alert.

**Managing the Model:**
By default, HookWise uses `qwen3.5:4b`. Pull or update it manually with:
```bash
docker exec -it hookwise-llm ollama pull qwen3.5:4b
```

### 📋 Observability

- **Live Activity Hub:** Filterable real-time Socket.IO feed with pause/resume, bounded buffers, duplicate suppression, persistent annotations, and reconnect handling.
- **Safe lifecycle controls:** Endpoint archive/restore is reversible and CSRF-protected; restored endpoints remain paused until reviewed.
- **Audit trail:** Key endpoint, identity, access-control, and administrative mutations are recorded with the actor and timestamp.
- **Metrics and health:** Authenticated Prometheus metrics plus public container probes and authenticated dependency diagnostics.

---

## 🖥️ Web Console

### Operations Dashboard

The dashboard provides drill-down KPIs, comparison deltas, endpoint activity, and timezone-aware event charts with failure rates and P50/P95/P99 latency. Operators can select preset or custom time ranges, refresh manually or automatically, hide and reorder KPIs, and use compact mode. Layout, timezone, refresh interval, and activity-buffer preferences are stored per user.

### Endpoint Management

- Search and filter by name, URL, board, company, health, state, tags, or the safe last four characters of a token. Switch between list and grid views, sort/group results, and pin or drag endpoints into priority order.
- Create drafts, clone configurations, queue a realistic test webhook, preview routing without calling ConnectWise, rotate bearer tokens, and import or export endpoint JSON. Single-endpoint exports omit bearer and HMAC secrets; imports receive a fresh ID/token and start paused. A clone gets a new bearer token and no HMAC secret. An endpoint can have at most 200 routing rules.
- Apply bulk board/priority changes, pause, resume, archive, or export selected endpoints. Archived endpoints preserve their configuration and history and can be restored.
- The editor progressively hydrates ConnectWise board/status/type data while preserving saved selections. Unsaved non-secret form fields are restored locally after a reload; secret, file, and hidden fields are never placed in that draft cache.

### History and Replay

History includes basic and advanced filters, saved searches, live tail, retry/DLQ state, ConnectWise quota and endpoint rate-limit context, and bulk actions. Secret-safe diagnostics show the processing timeline, error chain, and retry attempts without including stored payloads or request headers in downloads. Failed deliveries can be retried, replayed with an edited JSON payload, or replayed from the DLQ in batches of up to 50; users with `history:delete` can clear the whole DLQ (audited).

### Settings and Recovery

Settings covers retention, system health notifications, CIPP exclusions, ConnectWise lookup-cache refresh, LLM diagnostics, and local TOTP setup. Configuration backup/restore produces an encrypted, authenticated file containing endpoints (including delivery secrets), tags, tenant mappings, and user dashboard preferences.

> [!IMPORTANT]
> A configuration backup is not a PostgreSQL, webhook-history, audit-log, or user-account backup. Restoring it on another installation requires the same `ENCRYPTION_KEY`; protect that key separately. Restore accepts files up to 5 MiB; export has no such limit, so check the size of an exported file and keep a PostgreSQL backup for larger configurations. Every request is also subject to `MAX_CONTENT_LENGTH_KB` (Default: `1024`), so raise that value before restoring a file larger than about 1 MiB. The web-console restore action requires `settings:write`.

---

## 📋 API Reference

GUI and administrative APIs require an authenticated browser session or, when enabled with `GUI_BASIC_AUTH=true`, HTTP Basic Auth. Browser sessions are subject to RBAC, and state-changing browser requests (including `POST /logout`) are CSRF-protected. Basic Auth is off by default; when enabled it is intended for trusted headless clients, checks the named **local** account's current password (not `GUI_PASSWORD`), refuses accounts with 2FA, allows 5 failed attempts per minute per address (audit-logged as `basic_auth_failed`), and should be restricted with `GUI_TRUSTED_IPS`.

The live activity feed (Socket.IO) accepts only signed-in sessions with `dashboard:read` from `GUI_TRUSTED_IPS`; webhook payloads are streamed only to sessions that also hold `history:read`.

> [!CAUTION]
> Treat the configured Basic Auth credential as privileged automation access, not as a least-privilege replacement for an interactive RBAC session.

Webhook authentication is configured per endpoint: Bearer and HMAC may be used independently or together; when both are configured, both must validate. Disabling both is rejected unless **Explicitly allow unauthenticated delivery** is enabled. Trusted-IP/CIDR restrictions and per-endpoint rate limits apply independently of the authentication mode. Rejected requests (401/403) do not count against the endpoint's rate limit; instead each source address may cause `WEBHOOK_REJECTION_LIMIT` rejections (default `30 per minute`) before receiving `429`. Rejections are sampled into history (at most 10 per endpoint and minute) and store only a SHA-256 digest, the size and a short masked JSON preview of the body.

### Webhook Ingestion

- `POST /w/<endpoint_id>`
  - **Auth**: Configured Bearer token and/or HMAC signature; unauthenticated ingestion must be explicitly opted into.
  - **Returns**: `202 Accepted` with `request_id` after dispatch, validation/authentication errors as `4xx`, or `503` when broker dispatch failed and the delivery was retained in the durable outbox.

### Authenticated Operations APIs

- **Dashboard:** `GET /api/stats`, `GET /api/stats/history`, `GET /api/dashboard/overview`, `GET /api/dashboard/analytics`, and `GET|PATCH|DELETE /api/dashboard/preferences`.
- **Endpoint telemetry:** `GET /api/endpoints/summary`, including optional secret-safe token-suffix matching.
- **Activity:** `GET /api/activity/stream` and `PUT|DELETE /api/activity/events/<log_id>/annotation`.
- **History:** `GET /api/history/advanced`, `GET|POST /api/history/saved-searches`, `GET /api/history/<log_id>/diagnostics`, `POST /api/history/<log_id>/retry`, `POST /api/history/<log_id>/replay-edits`, `POST /api/history/dlq/replay`, `POST /api/history/dlq/clear`, and `GET /api/history/operations`.
- **ConnectWise lookups:** Cached board, priority, status, type, subtype, item, and company lists under `/api/cw/*`.
- **Endpoint validation:** `POST /endpoint/test/<config_id>` queues a real test delivery; `POST /endpoint/dry-run/<config_id>` previews maintenance and routing decisions without calling ConnectWise.
- **Administration:** `POST /admin/maintenance`, `GET /admin/backup`, and `POST /admin/restore`.

### Health and Metrics

- `GET /health` and `GET /readyz` are deliberately unauthenticated container probes.
- `GET /health/services` reports Redis, PostgreSQL and worker state (the worker heartbeat); browser-session access requires `settings:read`.
- `GET /health/llm` and `GET /api/health/llm` report Ollama health; browser-session access requires `settings:read`.
- `GET /metrics` exports Prometheus metrics and requires authentication; for a headless scraper set `GUI_BASIC_AUTH=true` and use an active local account without 2FA.

### MCP for AI assistants

With `MCP_ENABLED=true`, `POST /mcp` is a [Model Context Protocol](https://modelcontextprotocol.io) server (Streamable HTTP, tools only) that lets an AI assistant investigate deliveries, for example "why did this alert not create a ticket?". It is off by default.

1. Set `MCP_ENABLED=true` in `.env` and recreate the containers with `docker compose up -d` (a plain `restart` keeps the old environment). An **MCP** entry appears in the navigation.
2. On the **MCP** page each user creates a personal API token. The token is shown once, stored as a SHA-256 digest, expires after 30, 90 or 365 days and can be revoked there. At most 10 are active per user.
3. The same page shows the setup for Claude Code, VS Code and `mcpServers`-style JSON configs (Cursor and others), with the new token already filled in. For Claude Code that is `claude mcp add --transport http hookwise https://<host>/mcp --header "Authorization: Bearer <token>"`; any other client needs the URL `https://<host>/mcp` and the header `Authorization: Bearer <token>`.

A token acts as its user. Each tool needs the permission of the page it reads, and tools the user may not use are not listed:

| Tool | Reads | Permission |
|------|-------|------------|
| `search_history` | Deliveries with filters; `status=dlq` lists the dead-letter queue | `history:read` |
| `get_delivery_diagnostics` | Timeline, error chain and retry attempts of one delivery | `history:read` |
| `list_endpoints`, `get_endpoint` | Endpoint state, health and recent activity | `endpoint:read` |
| `get_stats` | Dashboard KPIs for 24h, 7d, 30d or 90d | `dashboard:read` |
| `get_service_health` | Database, Redis and worker state | `settings:read` |
| `list_tenant_map` | The global tenant mapping, 100 groups a page | `tenantmap:read` |
| `list_audit_log` | The audit log, 50 entries a call with a cursor for older ones | `audit:read` |

All tools are read-only. Every tool call, token creation, revocation and rejected token is written to the audit log. `GUI_TRUSTED_IPS` applies; requests are limited to 500 per hour and 2,000 per day per address, and 5 rejected tokens per minute.

> [!CAUTION]
> Tool results contain webhook payloads (masked as in History) and error messages, which then go to the AI provider of the MCP client. That text is written by external systems, so an assistant may be steered by a crafted alert (prompt injection); the tools cannot change anything in HookWise. Deactivating or deleting a user stops its tokens at once, but an Entra account disabled only at Microsoft keeps working until its tokens expire or the HookWise account is deactivated.

The endpoint serves protocol revision `2026-07-28` (stateless) and the `initialize` handshake of `2025-06-18` and `2025-11-25` (not `2025-03-26`, which allowed batched requests). Responses are single JSON objects; there are no SSE streams, resources or prompts.

---

## 🔒 HMAC Security & Verification

HMAC (Hash-based Message Authentication Code) provides a way to verify both the **integrity** and the **authenticity** of a webhook. It ensures that the payload hasn't been tampered with and truly originated from your monitoring tool.

### How it Works

1.  **Shared Secret**: You and HookWise share a secret key (configured per endpoint).
2.  **Signing**: Sign `<unix_timestamp>.<unique_nonce>.<raw_request_body>` with HMAC-SHA256.
3.  **Transmission**: Send the signature, timestamp, and nonce headers.
4.  **Verification**: HookWise verifies the signature, rejects timestamps outside five minutes, and accepts each nonce once.

### Implementation Guide (How-to)

If your monitoring tool supports custom headers and signing scripts, use the following logic:

**1. Calculate the Signature** (Python Example):
```python
import hmac
import hashlib
import secrets
import time

secret = "your_hmac_secret_from_gui"
payload = b'{"status": "0", "msg": "Critical Alert"}'
timestamp = str(int(time.time()))
nonce = secrets.token_urlsafe(24)
signed_payload = timestamp.encode() + b"." + nonce.encode() + b"." + payload

signature = hmac.new(secret.encode(), signed_payload, hashlib.sha256).hexdigest()
```

**2. Send the Request**:
- **Header**: `X-HookWise-Signature: <calculated_signature>`
- **Header**: `X-HookWise-Timestamp: <unix_timestamp>`
- **Header**: `X-HookWise-Nonce: <unique_random_value>`
- **Content-Type**: `application/json`

> [!IMPORTANT]
> Always sign the **raw, unformatted** body. If your tool beautifies the JSON (adds spaces/newlines) after signing, the verification will fail.

---

## 🧠 AI In-Depth

HookWise uses **Ollama** for optional RCA (Root Cause Analysis). The supplied Compose files point `OLLAMA_HOST` at the local `hookwise-llm` container, so no third-party LLM is used by default. If you configure a remote Ollama host, payload-derived prompts leave the HookWise host and must be handled according to your data policy.

### Model Customization

By default, HookWise uses `qwen3.5:4b`. You can swap this for `phi4-mini`, `llama3.2`, or another model supported by Ollama:

1. **Pull the model**:
   ```bash
   docker exec -it hookwise-llm ollama pull phi4-mini
   ```
2. **Update Configuration**: Set the `AI_MODEL` environment variable to `phi4-mini`.
3. **Restart Worker**: The worker will now use the new model for all analysis.

`AI_MODEL` is read by every LLM request. Set it on both proxy and worker deployments when they do not share the Compose environment block.

Qwen3.5 uses reasoning mode by default. HookWise sets `LLM_THINK=false` so the configured output-token budget is used for the ticket note rather than an internal reasoning trace. For unusually complex alerts, enable thinking and increase `LLM_MAX_TOKENS` to at least `1536`; expect higher CPU latency. `LLM_CONTEXT_LENGTH` defaults to `4096`, which is sufficient for alert payloads while limiting CPU memory usage.

### Endpoint templates

The new-endpoint page includes presets for Uptime Kuma, Zabbix, Grafana, Datadog, and CIPP. A preset only pre-fills routing defaults; review authentication and ConnectWise fields before saving.

### The RCA System Prompt

Live ticket RCA uses HookWise's concise default system prompt and asks for three likely causes plus three troubleshooting steps. The endpoint editor's **RCA Instructions** field is currently applied to the built-in LLM dry-run test; live ticket notes continue to use the default prompt.

### 🎚️ Tuning Output Length (`LLM_MAX_TOKENS`)

The `LLM_MAX_TOKENS` environment variable controls how many tokens Ollama is allowed to generate per RCA response. If your notes appear **cut off mid-sentence**, this value is too low.

| Value | Expected Output | Best For |
|-------|----------------|----------|
| `100` | 1–2 sentences; often truncated | Smoke tests only |
| `256` | Short response; complex alerts may truncate | Strict latency limits |
| `512` *(default)* | Complete, concise RCA for most alerts | Most deployments |
| `1024` | More detailed analysis with higher latency | Complex alerts |
| `2048` | Very long output with substantially higher latency | Exceptional investigations |

> [!TIP]
> Start with `LLM_MAX_TOKENS=512`. Generation time and memory use depend on the model, context length, quantization, and hardware; benchmark changes on the host that runs Ollama.

> [!NOTE]
> Token ≠ word. Roughly 1 token ≈ 0.75 words. `512` tokens ≈ ~380 words — enough for a complete, structured RCA note.

---

## ⚙️ Extensive Configuration

### PSA Integration

| Variable | Usage |
|----------|-------|
| `CW_URL` | ConnectWise Manage REST API base URL. |
| `CW_WEB_URL` | Optional ConnectWise Manage browser URL used for ticket links. Defaults to the origin from `CW_URL`; set it when the PSA web host differs from the API host. |
| `CW_COMPANY` | Integrator/company identifier used to build ConnectWise authentication. |
| `CW_PUBLIC_KEY` / `CW_PRIVATE_KEY` | ConnectWise API member credentials. Treat the private key as a secret. |
| `CW_CLIENT_ID` | ConnectWise integration client ID. |
| `CW_DEFAULT_COMPANY_ID` | Fallback ticket company when routing does not resolve a customer. |
| `CW_TICKET_PREFIX` | Prefix for all summaries (Default: `Alert:`). |
| `CW_SERVICE_BOARD` | Primary board if not overridden. |
| `CW_STATUS_NEW` | Initial status for new tickets. |
| `CW_STATUS_CLOSED` | Status used when an `UP` alert is received. |
| `CW_CONNECT_TIMEOUT` / `CW_READ_TIMEOUT` | ConnectWise HTTP connect/read timeouts in seconds (Defaults: `5` / `30`). |
| `VIABILITY_TTL` | Seconds a ticket is cached as "open" before re-checking ConnectWise (Default: `300`). |

### System & Security

| Variable | Usage |
|----------|-------|
| `DATABASE_URL` | PostgreSQL connection URL (Compose builds it from `POSTGRES_PASSWORD`). Only PostgreSQL is supported. |
| `DATABASE_APP_USER` | PostgreSQL role the app works as (Compose: `hookwise_app`; default: the user of `DATABASE_URL`). See [Database Migrations](#database-migrations). |
| `REDIS_HOST` / `REDIS_PORT` / `REDIS_PASSWORD` | Redis for the job queue, caches and live feed (Defaults: `localhost` / `6379` / none). |
| `LIMITER_STORAGE_URI` | Optional separate Redis URL for rate-limit counters (Default: the Redis above). |
| `PORT` | Port `hookwise serve` listens on (Default: `5000`). |
| `AUTO_DB_UPGRADE` | Apply pending migrations when web, worker and beat start (Default: `true`; always off with `TESTING=true`); see [Database Migrations](#database-migrations). |
| `BOOTSTRAP_ADMIN` | `true` creates the local `admin` account from `GUI_PASSWORD` at every process start if it is missing (never resets it). |
| `SECRET_KEY` | Session-signing secret (cookies stay compatible with sessions issued by the former Python release). Always set a stable value outside disposable local development; the sample value of `.env.example` is refused at startup. |
| `DEBUG_MODE` | Development conveniences only: permits a temporary random `SECRET_KEY` when none is configured, shows the red UI badge, and skips the confirmation before replaying a webhook. It does **not** enable an interactive debugger or verbose logging and must remain `false` in production. |
| `ENCRYPTION_KEY` | 32-byte Fernet key. **DO NOT LOSE.** Keys published in this repository's history are refused at startup; see [Rotating the encryption key](#rotating-the-encryption-key). |
| `RBAC_ENFORCE` | Role enforcement: `on` (default), `log` (check + log only), `off`. See [Identity & Access](#-identity--access-rbac--entra-id). |
| `ENTRA_*` | Microsoft Entra ID sign-in — see [Identity & Access](#-identity--access-rbac--entra-id). |
| `GUI_PASSWORD` | Bootstraps the local `admin` account (`hookwise bootstrap-admin`, run by the `hookwise-migrate` service; the sample value `admin` is refused); changing `GUI_PASSWORD` later does not change an existing admin password unless you run `hookwise bootstrap-admin --reset-password` (the admin can still change it under Account Settings). It is no longer accepted as a Basic Auth secret. The account name is always `admin`; `GUI_USERNAME` (still in the Compose files and `.env.example`) is not read. |
| `GUI_BASIC_AUTH` | Enable HTTP Basic Auth for headless clients (Default: `false`). Credentials are checked against the account's current password; accounts with 2FA are refused. Pair with `GUI_TRUSTED_IPS`. |
| `MCP_ENABLED` | Enable the MCP endpoint `POST /mcp` and personal API tokens (Default: `false`); see [MCP for AI assistants](#mcp-for-ai-assistants). |
| `HOOKWISE_BIND_ADDRESS` | Host address the Compose files publish port 5000 on (Default: `127.0.0.1`). Use `0.0.0.0` only if HookWise must be reachable without a reverse proxy on the same host. |
| `WEBHOOK_REJECTION_LIMIT` | Rejected webhook requests allowed per source address (Default: `30 per minute`). |
| `GUI_TRUSTED_IPS` | Optional global IP/CIDR allowlist for the sign-in page and all authenticated GUI and administrative routes (e.g., `10.0.0.0/24, 192.168.1.5`). |
| `LOG_RETENTION_DAYS` | Auto-cleanup limit for the `webhook_log` table. |
| `SESSION_COOKIE_SECURE` | Send the session cookie only over HTTPS (Default: `true` outside tests). Disable only for local HTTP development. |
| `MAX_CONTENT_LENGTH_KB` | Maximum inbound request size before a `413` response (Default: `1024`). |
| `FORCE_HTTPS` | Redirects all traffic to TLS. Requires `HTTPS_ORIGIN`. Behind a TLS-terminating reverse proxy also set `USE_PROXY=true`; `X-Forwarded-Proto` is only honoured from the trusted proxy hop. |
| `HTTPS_ORIGIN` | Trusted public HTTPS origin used for redirects (for example, `https://hookwise.example.com`). |
| `USE_PROXY` / `PROXY_FIX_COUNT` | Trust reverse-proxy forwarding headers and set the exact trusted proxy hop count. With `USE_PROXY=true` and `FORWARDED_ALLOW_IPS` unset, `X-Forwarded-For`/`-Proto`/`-Host` are accepted from **any** peer, so the client address used by `GUI_TRUSTED_IPS` and rate limits can be spoofed by anyone who reaches the port directly. Set `FORWARDED_ALLOW_IPS` to your proxy's address or network to accept them only from it. |
| `FORWARDED_ALLOW_IPS` | Comma-separated peer addresses or networks whose `X-Forwarded-Proto` sets the request scheme (Default: `127.0.0.1,::1`). When set explicitly, it also limits which peers `USE_PROXY` trusts for `X-Forwarded-For`/`-Host`/`-Port`, so it must include your proxy's address (a proxy in another container is not `127.0.0.1`). The app logs a warning at startup when it lists only loopback addresses. |
| `WTF_CSRF_TIME_LIMIT` | Optional CSRF token lifetime in seconds (Default: no expiry within the session). |
| `SOCKETIO_ALLOWED_ORIGINS` | Origins allowed to open the live activity connection: comma-separated list or `*`. Default: the console's own origin, also behind a reverse proxy that sends `X-Forwarded-Proto`/`X-Forwarded-Host`. |
| `ENABLE_HSTS` | Emit the one-year HSTS header (Default: `true`; meaningful only over HTTPS). |
| `CELERY_TASK_SOFT_TIME_LIMIT` | Soft worker task time limit in seconds (Default: `120`; LLM tasks use `LLM_TIMEOUT` + 15). When it passes, the task's pending ConnectWise or LLM call fails with `SoftTimeLimitExceeded`, and the delivery is recorded as failed and retried like any other error. It must be lower than `CELERY_TASK_TIME_LIMIT`; a higher value logs a warning at startup and is lowered to the hard limit minus one second. |
| `CELERY_TASK_TIME_LIMIT` | Hard worker task time limit in seconds (Default: `300`; LLM tasks use `LLM_TIMEOUT` + 30): the task is stopped. The names are kept from the Python release. `CELERY_CONCURRENCY` (or `WORKER_CONCURRENCY`) sets how many jobs the worker runs at once (Default: `20`). On SIGTERM the worker stops taking jobs and waits for the running ones (at most their hard time limit); jobs of a worker that died are put back on the queue when a worker starts. |
| `REQUESTS_CA_BUNDLE` / `SSL_CERT_FILE` | Optional PEM bundle(s) of extra CA certificates trusted for ConnectWise and Forwarding HTTPS calls (e.g. an internal CA or TLS-inspecting proxy), in addition to the built-in public roots. |
| `OLLAMA_HOST` | Ollama API base URL (Compose default: local `hookwise-llm`). |
| `AI_MODEL` | Ollama model used for RCA (Default: `qwen3.5:4b`). |
| `LLM_MAX_TOKENS` | Max tokens for LLM RCA responses (Default: `512`). Increase if output is truncated. |
| `LLM_CONTEXT_LENGTH` | Ollama context allocation per request (Default: `4096`). Increase only for unusually large payloads. |
| `LLM_THINK` | Enable Qwen3.5 reasoning before its response (Default: `false`). Increase the token limit when enabled. |
| `LLM_TIMEOUT` | Seconds to wait for LLM inference (Default: `900`, or 15 minutes). Background tasks and diagnostics include additional shutdown grace. |
| `CIPP_DEFENDER_BASELINE_HOURS` | First-run cutoff for CIPP Defender incidents (Default: `48`, range 1–720); see [Placeholder Templates](#placeholder-templates). |
| `HOOKWISE_ROOT` | Directory containing `templates/` and `static/` (Default: the working directory; the image sets `/app`). |
| `RUST_LOG` | Log filter (Default: `info`), e.g. `hookwise_core=debug`. |
| `HOOKWISE_IGNORE_CELERY_QUEUE` | Cutover override only; see [Migrating from the Python release](#migrating-from-the-python-release). |

See [`.env.example`](../.env.example) for the configuration template. A value in `.env` reaches the
containers only if the Compose `environment` block names the variable as `${...}`:

- **Fixed values in the Compose files:** `FORCE_HTTPS`, `USE_PROXY`, `PROXY_FIX_COUNT`, `GUI_TRUSTED_IPS`,
  `LOG_RETENTION_DAYS`, `DEBUG_MODE`, `OLLAMA_HOST`, `BOOTSTRAP_ADMIN`, `PORT` and the Redis host and port. Edit the value there.
- **Not passed at all:** for example `HTTPS_ORIGIN`, `FORWARDED_ALLOW_IPS`, `SESSION_COOKIE_SECURE`, `MAX_CONTENT_LENGTH_KB`,
  `VIABILITY_TTL`, `WEBHOOK_REJECTION_LIMIT` and `CIPP_DEFENDER_BASELINE_HOURS`. Add the variable to the block.

The block in `docker-compose.yml` and `docker-compose.ghcr.yml` is shared by the web, worker, beat and migrate
services. `docker-compose.override.yml` applies per service and only to `docker-compose.yml`.

---

## 📖 Deep-Dive Usage

### JSONPath Mapping Examples

| Destination | Path Example | Result |
|-------------|--------------|--------|
| **Summary** | `$.monitor.name` | Extracts Uptime Kuma monitor name. |
| **Description**| `$.msg` | Extracts the alert body. |
| **Company** | `$.tags.client_id` | Maps dynamic client IDs. |

#### 🔗 Multi-Variable Mapping

HookWise supports combining multiple JSONPath variables in a single field. Simply space-separate the paths. Empty or null variables in the payload will be automatically ignored. Any segment not starting with `$` is treated as **literal text**.

> [!NOTE]
> The field will only be overridden if **at least one** JSONPath resolves to a non-empty value. Literal-only results are ignored to prevent accidental data loss.

- **Example Mapping**: `"summary": "$.TaskInfo.Tenant $.TaskInfo.Name"`
- **Payload 1**: `{"TaskInfo": {"Tenant": "Acme", "Name": "SRV01"}}` -> **Result**: `Acme SRV01`
- **Payload 2**: `{"TaskInfo": {"Name": "SRV01"}}` -> **Result**: `SRV01`
- **Payload 3**: `"summary": "Prefix $.SomePath"` where `$.SomePath` is missing -> Result: **No Override** (Default monitor name is used).
- **Payload 4**: `"summary": "Prefix $.SomePath"` where `$.SomePath` exists -> Result: `Prefix Value`

### Placeholder Templates

Use these in your "Ticket Description Template":
- `{{ monitor_name }}`: The alert source name.
- `{{ msg }}`: The alert message.
- `{{ request_id }}`: Internal tracking ID.
- `{{ cipp_results }}`: Readable English rendering of every item in a CIPP `Results` array.
- `{$..field}`: Any valid JSONPath (e.g., `{$..heartbeat.status}`).

To suppress certificate-expiry tickets for specific enterprise applications globally, open **Settings > General
Configuration** and enter one exact name or glob pattern per line under **CIPP Certificate Expiry Exclusions**.
Matching is case-insensitive and supports `*` and `?` wildcards. Excluded items are removed before formatting. A
webhook containing only excluded applications is recorded as skipped and does not create or update a ConnectWise
ticket.

CIPP Defender incident payloads are correlated by tenant and `IncidentId`. HookWise creates one ConnectWise ticket
per incident and records every alert ID contained in that incident. New alerts or changed incident data are appended
to the same open ticket without a time limit; unchanged webhook repetitions are recorded as skipped without adding
noise. If the associated ConnectWise ticket is closed, later changes create a new actionable ticket instead of being
hidden on a completed ticket. On the first run after enabling this feature, incidents older than 48 hours are stored
as a baseline instead of creating historical tickets. Change that first-run cutoff with
`CIPP_DEFENDER_BASELINE_HOURS`. Incidents without a usable creation timestamp remain actionable so they cannot be
silently discarded.

Example universal CIPP template:
```text
CIPP Alert

Tenant: {$.Tenant}
Alert: {$.TaskInfo.Name}
Source: {$.TaskInfo.Command}
Hookwise Request ID: {{ request_id }}

{{ cipp_results }}
```

### Web GUI Shortcuts

- ` / ` : Focus Search bar.
- `Esc` : Close any open modal.
- `Drag & Drop` : Reorder endpoint priority on the dashboard.

---

## 🚀 Configuration Recipes

### 1. Uptime Kuma (Standard)

Perfect for basic UP/DOWN monitoring.

- **Trigger Field**: `$.heartbeat.status`
- **Open Value**: `0`
- **Close Value**: `1`
- **JSON Mapping**:
  ```json
  {
    "summary": "$.monitor.name",
    "description": "$.heartbeat.msg",
    "customer_id": "$.monitor.tags.CW_ID"
  }
  ```

### 2. Generic Status Webhook

For tools that send text-based statuses like "CRITICAL" or "OK".

- **Trigger Field**: `$.status_text`
- **Open Value**: `CRITICAL, WARNING`
- **Close Value**: `OK, RESOLVED`
- **Ticket Prefix**: `Infrastructure Alert:`

### 3. Advanced Regex Routing

Route alerts to different boards based on the hostname.

- **Routing Rules**:
  ```json
  [
    {
      "path": "$.monitor.hostname",
      "regex": ".*-DB-.*",
      "overrides": {
        "board": "Database Team",
        "priority": "High"
      }
    },
    {
      "path": "$.monitor.hostname",
      "regex": ".*-FE-.*",
      "overrides": {
        "board": "Frontend Team"
      }
    }
  ]
  ```

### 4. Zabbix (Enterprise)

Great for detailed system health and event severity.

- **Trigger Field**: `$.event.status`
- **Open Value**: `PROBLEM`
- **Close Value**: `OK, RESOLVED`
- **JSON Mapping**:
  ```json
  {
    "summary": "$.event.name",
    "severity": "$.event.severity",
    "description": "Trigger: {$.trigger.description}\nHost: {$.host.name}"
  }
  ```

### 5. Grafana Alertmanager

Handle firing and resolved alerts from Grafana dashboards.

- **Trigger Field**: `$.status`
- **Open Value**: `firing`
- **Close Value**: `resolved`
- **JSON Mapping**:
  ```json
  {
    "summary": "$.alerts[0].annotations.summary",
    "description": "$.alerts[0].annotations.description"
  }
  ```

---

## 🏢 Dynamic Company Identification

HookWise provides several ways to automatically map alerts to the correct ConnectWise Client without creating separate endpoints for every customer.

### 1. The "#CW" Magic String (Simplest)

If your monitor name contains `#CW` followed by a ConnectWise Company Identifier, HookWise will automatically route the ticket to that company.
- **Example Monitor Name**: `Firewall Down #CW-AcmeCorp`
- **Result**: Ticket created for company `AcmeCorp`.

### 2. JSONPath Mapping

Map a specific field in the webhook payload directly to the ConnectWise company ID.
- **Mapping**: `"customer_id": "$.tags.client_id"`

### 3. Regex Overrides

Use Routing Rules to map specific hostnames or message patterns to different companies.
- **Rule**: `{"path": "$.host", "regex": "PRD-CL1-.*", "overrides": {"customer_id": "CLIENT_A"}}`

### 4. TenantMap (Global Routing)

HookWise provides a centralized mapping table called **TenantMap** (found in the navbar). This allows you to map common client identifiers (like domains or company IDs) once and apply them globally across all your endpoints.

- **Centralized Link**: Map `example.com` -> `EXAMPLE` just once.
- **Auto-Scanning**: HookWise intelligently scans incoming payloads for fields like `Tenant`, `tenantId`, and `$.TaskInfo.Tenant`.
- **Per-Endpoint Toggle**: You can enable or disable TenantMap lookups for each specific endpoint in its configuration form.

> [!TIP]
> Use TenantMap for high-volume client identification to avoid repeating the same mapping rules in dozens of different endpoint configurations.

---

## 🔗 ConnectWise Configuration Auto-Linking

After HookWise resolves the ticket's final company, it can associate the ticket with a matching ConnectWise **configuration** (asset). Enable **Automatically link matching ConnectWise configuration** on an endpoint to opt in; the feature is disabled by default, including for older backups and cloned endpoints.

HookWise looks for exact identifiers in explicit mappings, common payload fields, the generated ticket title, and the rendered description:

- ConnectWise configuration ID or device ID
- Serial number, MAC address, or tag/asset number
- IP address, including addresses found inside URLs or written with a port/protocol suffix
- Configuration, host, or device name

For example, both `192.0.2.20:7090/tcp` and `http://192.0.2.20:7090/products/...` produce the IP candidate `192.0.2.20`. If exactly one active configuration belonging to the ticket's assigned company has that IP, HookWise attaches it to the new or existing ticket. The port is intentionally not part of the configuration match.

Use these optional JSON mapping destinations when a payload has known authoritative fields:

| Destination | Meaning |
|-------------|---------|
| `configuration_id` | ConnectWise configuration ID |
| `configuration_device_id` | Device identifier |
| `configuration_serial` | Serial number |
| `configuration_mac` | MAC address |
| `configuration_tag` | Tag or asset number |
| `configuration_ip` | IP address, URL, or address with an optional port/protocol |
| `configuration_name` | Configuration, host, or device name |

Matching is deliberately conservative: only active configurations from the exact assigned company are eligible, and ambiguous, conflicting, malformed, inactive, or cross-company results are skipped. Attachment is idempotent and best-effort, so lookup or attachment errors are recorded in webhook history without failing ticket processing.

> [!WARNING]
> A ConnectWise configuration association can affect agreement or SLA selection. Test the endpoint with representative payloads before enabling this feature in production.

---

## 🛠️ Troubleshooting & FAQ

**Q: Why are tickets not closing automatically?**
- Verify that your `Close Value` in the endpoint config matches the payload exactly (e.g., `1` vs `UP`).
- Check if the ticket summary has been manually changed in ConnectWise.

**Q: "Redis connection refused" in logs?**
- Ensure the `redis` container is running and the `REDIS_PASSWORD` matches in both the `redis` and `hookwise` services.

**Q: AI RCA is too slow?**
- LLM inference is CPU-heavy. Ensure the `hookwise-llm` container has at least 4 cores and 8GB RAM assigned.
- Consider switching to a smaller model (e.g., `llama3.2:3b` instead of larger variants).

**Q: Getting "400 Bad Request" when creating tickets?**
- This usually means ConnectWise rejected the payload due to a missing or invalid field.
- **Check History**: The History page shows the exact redacted error returned by ConnectWise in the Error Message column.
- Common causes: Invalid `board`, `priority`, or `status` name that doesn't exist on the target board.

**Q: Why was no ConnectWise configuration attached?**
- Confirm that auto-linking is enabled for the endpoint and that the ticket resolved to the expected company.
- HookWise requires one exact, active match in that company. Multiple configurations sharing an IP/name, conflicting identifiers, inactive assets, or cross-company results are intentionally skipped.
- Open the webhook's History diagnostics and inspect its configuration-link status for `no_identifiers`, `no_match`, `ambiguous`, `conflict`, or an API error.

**Q: Metrics at `/metrics` are missing some counters?**
- If you don't see `hookwise_webhooks_total` or other custom metrics, ensure the **worker** and **web** services can both reach the same Redis instance.
- HookWise uses Redis to aggregate metrics across process boundaries; if Redis is down or partitioned, counters will restart at zero or appear empty.

**Q: HMAC verification fails on every request?**
- Ensure your monitoring tool is sending the payload as raw JSON.
- If your tool adds extra whitespace or re-orders JSON keys after signing, the signature won't match.
- Ensure all three HMAC headers are present, the timestamp is within five minutes, and every request uses a fresh nonce.

---

## 🔐 Identity & Access (RBAC + Entra ID)

HookWise ships a role-based access model and optional Microsoft Entra ID
single sign-on. Users, roles, permissions, provisioning, and Entra bindings are
managed on the **Identity** page (`/settings/identity`, requires `user:read`).
Each local user manages their own authenticator-app TOTP under **Settings**.

### Roles & permissions

Permissions follow the `resource:action` scheme (17 keys, defined in
`rust/core/src/rbac.rs` — the code is the single source of truth). Three
built-in roles are seeded and kept up to date automatically:

| Role | Grants |
|------|--------|
| `admin` | All 17 permissions, including user management and system settings. |
| `operator` | Day-to-day operations **including delivery credentials** (`secret:reveal`, `secret:rotate`), endpoint write/archive/test, replay, tenant mapping, audit — no user management, no settings writes, no history deletion. |
| `viewer` | Read-only: dashboard, endpoints, history, tenant map, settings view. |

Custom roles can be created in the permission matrix. Each user holds exactly
one role (assigned via the Identity page). Accounts still carrying only the
legacy `role` column behave as before: `admin` → admin, `user`/`operator` →
operator, `viewer` → viewer. Revoking a role takes effect on the next request
(permissions epoch), not the next login. The UI hides actions the session
lacks; secrets stay visible but locked, so their existence remains auditable.

### Enforcement modes (`RBAC_ENFORCE`)

| Mode | Behaviour |
|------|-----------|
| `on` *(default)* | Denied requests get a 403 (JSON for APIs, a 403 page for views). |
| `log` | Checks and logs `RBAC(log)` warnings, but never blocks — rollout/diagnosis stage. |
| `off` | No permission checks (pre-RBAC behaviour). |

The routes that always enforced their own boundary (secret reveal/rotate,
replay, history operations) keep blocking in **every** mode.

The RBAC tables come from the regular database migrations; the built-in roles
are seeded at startup. Until the tables exist, HookWise falls back to the
legacy `role` column.

### Local two-factor authentication

Local accounts can enroll or disable time-based one-time password (TOTP) authentication under **Settings > Two-Factor Auth** by scanning a QR code with a standard authenticator app. TOTP secrets are encrypted at rest. An administrator can reset another user's enrollment on the Identity page; their sessions end, and they sign in with only their password until they enroll again. Entra accounts delegate MFA to Microsoft and do not use HookWise TOTP.

### Microsoft Entra ID sign-in

Configured entirely through the environment; without it the Entra routes stay
inert and local login is unchanged.

| Variable | Usage |
|----------|-------|
| `ENTRA_ENABLED` | `true` activates the sign-in button and callback routes. |
| `ENTRA_TENANT_ID` / `ENTRA_CLIENT_ID` | App registration (single tenant; the tenant is verified on every login). |
| `ENTRA_REDIRECT_URL` | Must match the registration, e.g. `https://host/auth/entra/callback`. |
| `ENTRA_CLIENT_SECRET_FILE` | Path to a mounted secret file — the secret never lives in env or DB. |
| `ENTRA_SCOPES` | Default `openid profile email`. |
| `ENTRA_VIEWER_APP_ROLE` | App Role value mapped to Hookwise `viewer`; default `Hookwise.Viewer`. |
| `ENTRA_OPERATOR_APP_ROLE` | App Role value mapped to Hookwise `operator`; default `Hookwise.Operator`. |
| `ENTRA_AUTO_PROVISION` | Start value only; the runtime switch on the Identity page (stored in Redis) takes precedence. |

Authorization uses Entra **App Roles**, not raw group claims. Assign the
`1st-Level` group to `Hookwise.Viewer` and `2nd-Level` to
`Hookwise.Operator` in the Enterprise Application. Hookwise reads the ID-token
`roles` claim and rejects a login without a recognized role. If both values are
present, `operator` wins.

Two provisioning modes are switchable at runtime on the Identity page:
**pre-provisioned only** (an account must exist here; it binds to the Entra
object on first sign-in) or **automatic** (a user with a recognized App Role is
created with the mapped `viewer` or `operator` role). Per-user manual overrides
can temporarily replace that Entra role with `viewer` or `operator`; disabling
the override immediately restores the last synchronized App Role. Hookwise
persists only the stable `tid`/`oid` binding, current UPN, last synchronized
role, and optional manual override. Hookwise never stores ID, access, or refresh
tokens. Entra accounts have no local password or app MFA; both are Microsoft's
job. Their UPN
is not manually editable while bound and is refreshed from Microsoft after a
successful sign-in (clear the binding on the Identity page to edit it manually).

### User management

Each row on the Identity page expands into a management panel: rename,
set a new password (local accounts, min. 8 characters), reset MFA (shown only
when enrolled), clear the Entra binding, enable/disable and delete. Two
invariants are enforced server-side: the last active holder of `user:manage`
cannot be deactivated or deleted, and you cannot delete your own account.

**Note for headless/API clients:** HTTP Basic Auth is disabled unless
`GUI_BASIC_AUTH=true`. It then authenticates against the named **active local
HookWise account's current password** (a password changed in the console takes
effect immediately; `GUI_PASSWORD` is not a Basic Auth secret). Accounts with
2FA are refused. Treat it as a trusted automation credential and restrict its
source addresses with `GUI_TRUSTED_IPS`.

### Rotating the encryption key

HookWise refuses to start with a Fernet key that is public, including the
`ENCRYPTION_KEY` that was the `docker-compose.yml` default in early 2026. If
your deployment ever used it, rotate:

1. Generate a new key: `openssl rand -base64 32 | tr "+/" "-_"` (32 random bytes, URL-safe base64).
2. Stop `hookwise-proxy`, `hookwise-worker` and `hookwise-beat`.
3. Run once with the new key in `ENCRYPTION_KEY` and the old key in
   `OLD_ENCRYPTION_KEY`, e.g.
   `docker compose run --rm -e OLD_ENCRYPTION_KEY=<old> hookwise-migrate hookwise rotate-encryption-key`.
   Endpoint bearer tokens, HMAC secrets, TOTP seeds and the Forwarding target URLs
   and secrets are re-encrypted in one transaction; nothing changes if any secret matches neither key.
4. Start the services. Backups created before the rotation remain encrypted
   with the old key.

---

## 🛡️ Security & Compliance

- **Data handling**: Webhook payloads are retained in history for troubleshooting. Values under recognized sensitive keys such as `token` and `password` are masked in history/API representations and live activity events; database access must still be treated as sensitive.
- **Encryption**: Bearer tokens and HMAC secrets are encrypted using AES-128 via the Fernet protocol.
- **AI RCA**: Payloads sent to the LLM have sensitive keys masked and are fenced off as untrusted data in the prompt.
- **Container isolation**: In the Compose files, PostgreSQL and Redis sit on an internal network with no internet route, reachable only from the HookWise containers. The HookWise containers drop all Linux capabilities, and every container runs with `no-new-privileges`.
- **Secure Identifiers**: Uses high-entropy, 64-character URL-safe tokens for endpoint IDs to prevent brute-force discovery.
- **Air-Gap Support**: All assets (Bootstrap, Socket.io, Prism.js) are bundled locally. No external CDNs are used.
- **Content-versioned assets**: Every local static file receives a 12-character SHA-256 content version at application startup. Current versioned URLs are cached as immutable for one year, while stale or unversioned assets revalidate; dynamic and protected responses use no-store/no-cache headers.

---

## 📄 Development & Contributing

### Building and testing

HookWise is a single Rust binary: `rust/core` (crate `hookwise-core`) holds the application
and its tests, `rust/app` builds the `hookwise` executable from it. Both are standalone crates
with their own `Cargo.lock`. CI uses Rust **1.100** (the Dockerfile builder's version); the
build needs `pkg-config`, `zlib` and `libpcre2` development headers. Run the CI checks before
opening a pull request:

```bash
rustup toolchain install 1.100 --component rustfmt,clippy
for c in core app; do
  cargo +1.100 fmt --manifest-path rust/$c/Cargo.toml --check
  cargo +1.100 clippy --manifest-path rust/$c/Cargo.toml --all-targets --locked -- -D warnings
done
# needs a running PostgreSQL with this database and user; the user needs CREATEDB
# (migration and backup tests create and drop scratch databases)
DATABASE_URL=postgresql://hookwise:hookwise_pass@localhost:5432/hookwise_test \
REDIS_HOST=localhost TESTING=true \
ENCRYPTION_KEY=$(openssl rand -base64 32 | tr "+/" "-_") \
  cargo +1.100 test --manifest-path rust/core/Cargo.toml --locked
cargo +1.100 build --manifest-path rust/app/Cargo.toml --locked
```

Tests that need PostgreSQL (migrations, backups) are skipped without `DATABASE_URL`; the
Redis queue test needs `REDIS_URL`. CI also runs `cargo deny check` (advisories, licences,
sources; policy in `deny.toml`) and `cargo machete` (unused dependencies). To run
the app locally, start PostgreSQL and Redis, set the variables from `.env.example`, and run
the binary from the repository root (or set `HOOKWISE_ROOT`) so it finds `templates/` and
`static/`, e.g. `rust/app/target/debug/hookwise serve`.

**Docker only:** `docker compose up -d --build` builds the image and runs the full stack. A
quick partial check without a local toolchain (lint and the tests that need no database; the
build output goes to a Docker volume, not the working tree):

```bash
docker run --rm -v "$PWD:/src" -v hookwise-target:/target -e CARGO_TARGET_DIR=/target \
  -w /src rust:1.100-slim-bookworm sh -c \
  'apt-get update -qq && apt-get install -y -qq pkg-config zlib1g-dev libpcre2-dev >/dev/null &&
   rustup component add rustfmt clippy &&
   for c in core app; do
     cargo fmt --manifest-path rust/$c/Cargo.toml --check &&
     cargo clippy --manifest-path rust/$c/Cargo.toml --all-targets --locked -- -D warnings || exit 1
   done &&
   TESTING=true cargo test --manifest-path rust/core/Cargo.toml --locked'
```

The browser and stack suite in `tests/integration` (Python, Playwright) runs against the real
Compose stack; see its [README](../tests/integration/README.md). `rust/core/PORTING.md` maps
the code to the former Python modules and `rust/DECISIONS.md` records the port decisions.

### Command line

| Command | Purpose |
|---------|---------|
| `hookwise` / `hookwise serve` | Web console, API and webhook intake on `0.0.0.0:$PORT` (default 5000). |
| `hookwise worker` | Runs delivery jobs from the Redis queue. |
| `hookwise beat` | Queues the periodic jobs. |
| `hookwise migrate` | Upgrades the database schema to head. |
| `hookwise bootstrap-admin [--reset-password]` | Creates the `admin` account from `GUI_PASSWORD`; `--reset-password` replaces an existing password. |
| `hookwise clear-cw-cache` | Clears the cached ConnectWise lookups. |
| `hookwise rotate-encryption-key` | Re-encrypts stored secrets from `OLD_ENCRYPTION_KEY` to `ENCRYPTION_KEY`. |
| `hookwise check-regexes [--compare]` | Cutover check: stored routing regexes compile under PCRE2; `--compare` reads the Python sample from stdin and compares match results. |
| `hookwise healthcheck web\|worker\|beat` | Container healthcheck (exit 0 when healthy). |

### Migrating from the Python release

Version 3 replaces the Python/Flask implementation with Rust under the same image, service
names, port, environment variables and volumes. Data, signed-in sessions and stored secrets
are kept. First replace the compose file in the deployment directory with the new one
(`docker-compose.yml` or `docker-compose.ghcr.yml` from this release; keep your `.env`), but
do not just `docker compose up` with the new image: jobs still in the Celery queue would be
lost. `hookwise migrate` and `hookwise worker` refuse to start while that queue holds jobs
(override: `HOOKWISE_IGNORE_CELERY_QUEUE=true`; those jobs then never run). Only PostgreSQL is
supported. Then run `HOOKWISE_IMAGE=<new image> sh rust/cutover.sh` from the deployment directory:
it first checks, while Python keeps running, that every stored routing regex compiles
under PCRE2 and matches the recent payloads exactly as the Python release did; then it stops
intake, drains the Celery queue, backs up PostgreSQL, migrates and starts the new services,
and prints rollback steps if anything fails. Routing regexes that used features only the
Python `regex` module had (for example fuzzy matching) must be rewritten first; the script
lists them.

### Release images and production approval

The GHCR workflow runs the existing CI quality gates, builds a candidate image,
scans that exact digest, and runs migrations, readiness, CSRF login, dashboard,
and authenticated API checks against disposable PostgreSQL and Redis services.
Candidates use `candidate-<commit>-<run>-<attempt>` tags. Promotion copies the
tested digest to its final tags without rebuilding it.

| Source | Published channel after validation | Approval |
| --- | --- | --- |
| `dev` branch | `dev` and a commit tag | Automatic, non-production |
| `main` branch | `main`, `latest`, and a commit tag | `production` environment |
| Stable `v*` semantic version tag | Version, major.minor, `latest`, and a commit tag | `production` environment |
| Prerelease version tag | Prerelease and a commit tag; does not move `latest` | `production` environment |
| Pull request or manual run on another branch | Local build and scan only | No publication |

Before enabling production publication, a repository administrator must configure
[Settings → Environments → production](https://github.com/arumes31/hookwise/settings/environments):

1. Enable **Required reviewers** and add `arumes31` and every current collaborator.
   Any one listed reviewer can approve. GitHub supports at most six users or teams;
   an organization repository can use a team for a larger collaborator group.
   Keep the reviewer list in sync when collaborators change.
2. Leave **Prevent self-review** off if the person pushing the change should also
   be able to approve it. Disable administrator bypass of protection rules.
3. Restrict deployment branches/tags to the `main` branch and `v*` tags. The `dev`
   environment can allow the `dev` branch without required reviewers.

The promotion job refuses to update production aliases if the required-reviewer
rule is absent or cannot be verified. In Actions, open the successful candidate
run, inspect its commit/digest summary, then choose **Review deployments →
production → Approve and deploy**. This updates GHCR tags; the production host
still needs to pull and restart its containers (or use its existing update service).

Each promotion saves an `image-digest-*` artifact with the candidate digest and
previous `latest` digest. When `latest` moves, `rollback` retains its previous
image. To roll back, use the recorded `ghcr.io/arumes31/hookwise@sha256:...`
reference for all four HookWise services, including the migration service, and
recreate them. Image rollback does not undo database migrations; check schema
compatibility and restore the database backup if required. Package cleanup keeps
`latest`, `main`, `dev`, and `rollback`; avoid cleaning pending candidates before
approving them. If a pending digest is deleted, rerun the build and staging checks.

This follows the [FortiGate image promotion flow](https://github.com/arumes31/fortigate-scp-backup/blob/main/.github/workflows/image-pipeline.yml)
and GitHub's [environment protection rules](https://docs.github.com/en/actions/reference/workflows-and-actions/deployments-and-environments).

### Database Migrations

Web, worker and beat startup apply pending database migrations under a database lock.
Failed migrations stop startup; with `AUTO_DB_UPGRADE=false` a process refuses to start
unless the schema is at head. The bundled Compose files run `hookwise migrate` in the
one-shot `hookwise-migrate` service (followed by `hookwise bootstrap-admin`) before the
other services start.

Migrations are plain SQL files in `rust/core/migrations/` (one per former Alembic
revision, applied in order and recorded in `alembic_version`), embedded in the binary.
To change the schema, add the next numbered file and append it to `REVISIONS` in
`rust/core/src/migrate.rs`.

With `DATABASE_APP_USER` set, as in the bundled Compose files, only the migrations use the user of
`DATABASE_URL`. They create that role, derive its password from `SECRET_KEY` and grant it access to the
rows; web, worker and beat connect with it and cannot change the schema or reach the server's files.
The user of `DATABASE_URL` needs the right to create roles. A `pg_dump` contains the role's grants but not
the role itself: dump with `--no-acl` to restore on another server; `hookwise migrate` grants the access again.

### Redis persistence

The bundled Compose files keep Redis data in an append-only file, so a crash loses at most about the last
second of sign-outs and queued jobs. A volume that only holds `dump.rdb` is converted when the container
starts. In your own Redis setup do **not** simply add `--appendonly yes` to a server that already has data:
it would start empty. Run `redis-cli config set appendonly yes` on the running server first.

If you go back to an older Compose file and later return, delete `appendonlydir` from the volume before
returning. Redis would otherwise load that older file and ignore the newer `dump.rdb`.

---

## 📄 License

MIT License - Copyright (c) 2026 arumes31. See [LICENSE](../LICENSE).
