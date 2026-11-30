# Contract inventory: what the Rust app must reproduce

Read-only survey of the Python app (2026-11-30). Paths are `file:line` in the repo.
Not yet read in full: `handle_webhook_logic` (tasks.py:1711-2351), models.py, migrations, services/routing.py,
services/cipp_defender.py, services/backups.py, rbac/resolver.py, user_sessions.py, templates and JS.

## 1. Celery (tasks.py:690-783)

- Broker and result backend: one Redis URL, from `CELERY_BROKER_URL` or else REDIS_PASSWORD/REDIS_HOST(localhost)/REDIS_PORT(6379) db 0.
- JSON serializer (default), default queue `celery` (`/metrics` reads `llen("celery")`), no acks_late, no rate_limit.
- Time limits: soft `CELERY_TASK_SOFT_TIME_LIMIT`=120, hard `CELERY_TASK_TIME_LIMIT`=300; if soft >= hard, soft becomes hard-1.
- Each task runs in an app context, rolls back on exception, removes the session in `finally` (`ContextTask` :760).
- Worker: gevent, concurrency `CELERY_CONCURRENCY`=20.

| Task | Defined | Args | Retry / limits | Purpose | Outbound |
|---|---|---|---|---|---|
| hookwise.process_webhook | :1399 | config_id, data, request_id, source_ip, headers, log_id | max_retries=5; countdown=min(max, base*2**n)*uniform(0.8,1.2), at least retry_after (capped at max); per-endpoint policy `_bounded_retry_policy` :182 (attempts 0..20, base 1..3600 s, max <= 86400 s; defaults 5/1/300); TicketCreationRejected or exhausted retries -> status `dlq` + check_failure_threshold; duplicate attempt (uq_retry_attempt_log_number) skipped | handle_webhook_logic :1711: open/close/dedupe CW tickets, LLM RCA note, configuration auto-link, CIPP Defender; WebhookRetryAttempt rows | CW, Ollama, health webhook |
| hookwise.run_llm_rca | :786 | config_id, payload, ai_prompt_template | soft LLM_TIMEOUT+15, hard soft+15 | dry-run RCA -> {status, rca} | Ollama |
| hookwise.run_llm_test | :813 | prompt | same | admin LLM test -> {status, result/message} | Ollama |
| hookwise.dispatch_delivery_outbox | :832 | - | default | dispatch_pending(100), capped at 500 (services/delivery_queue.py): re-enqueue outbox rows, reclaim stale claims | broker |
| hookwise.dispatch_customer_webhooks | :841 | - | default | dispatch_customer_deliveries(10) (services/customer_webhooks.py:697), threaded | customer HTTPS / PagerDuty |
| hookwise.cleanup_logs | :848 | - | default | delete WebhookLog + terminal CustomerWebhookDelivery older than retention (Redis `hookwise_log_retention_days` else LOG_RETENTION_DAYS, 1..3650); scrub payloads to "{}" | - |
| hookwise.verify_endpoint_health | :907 | - | default | check board/status/priority/stale company per enabled config; set config_health_* | CW (cache `hookwise_cw_statuses_<id>` 3600 s) |
| hookwise.check_webhook_timeouts | :1079 | - | default | stale endpoint check: [TIMEOUT] ticket or repeat note, history/audit, Redis `hookwise_timeout_check_last_run` | CW |

Beat (tasks.py:703-724), float intervals: cleanup-logs-daily 86400 s; verify-health-every-15m 900 s; check-timeouts 300 s;
dispatch-delivery-outbox 10 s; dispatch-customer-webhooks 10 s. Beat healthcheck uses `celerybeat-schedule*` mtime < 420 s.

Quirk: decorator max_retries=5 caps retries even when an endpoint allows more attempts.

## 2. HTTP routes

All on blueprint `main` (routes.py:28).

Cross-cutting rules:
- RBAC: central map rbac/routes.py:53-156 plus `@requires`; before_request guard rbac/decorators.py:155-199; `RBAC_ENFORCE` on|log|off.
  Public: login, logout, health, readyz, metrics, favicon_ico, dynamic_webhook, two Entra routes.
  Own data (login, no permission): setup_2fa, disable_2fa, account_settings, change_own_password, revoke_own_session,
  revoke_other_own_sessions, dashboard_preferences, saved_history_searches, delete_saved_history_search, activity_annotation, submit_feedback.
- Hard checks (`routen_recht_fehlt`, decorators.py:37) apply even in log/off: token reveal/rotate, replays, history retry/replay-edits/dlq, forwarding reveal/test.
- Denied: JSON 403 `{"status":"error","message":"Insufficient permissions","required":perm}` for /api/, JSON Accept or non-GET; else 403.html; audit `perm_denied`.
- auth_required (utils.py:188): GUI_TRUSTED_IPS (plain 403) -> session user_id + ensure_user_session (dead: JSON 401 "Session has ended" or redirect /login)
  -> opt-in Basic auth GUI_BASIC_AUTH (local, no 2FA, active; 5 failures/min/IP -> 429; request-scoped) -> JSON 401 for /api/, Sec-Fetch-Dest: empty or JSON Accept; else 302 /login.
- CSRF: Flask-WTF on mutating methods; exempt only `/w/<id>` and `/api/debug/process`; token lifetime = session; error JSON 400 (/api/ or Sec-Fetch-Dest empty) else 400.html.
- Rate limits: default 2000/day;500/hour per IP in Redis; logged-in sessions exempt except login, change_own_password, disable_2fa (extensions.py:37-50); 429.html.
- Maintenance: Redis `hookwise_maintenance_mode=="true"` -> 503 except /static/, /admin*, /health*, /login, /logout, /auth/entra/; JSON for /w/, else maintenance.html (__init__.py:347).
- Errors: 404.html, 500.html; 400/413 JSON for /w/ and /api/, else 400.html.
- Headers: CSP, HSTS (ENABLE_HSTS), nosniff, X-Frame-Options SAMEORIGIN, no-store on dynamic; static immutable only when ?v= equals first 12 hex of sha256.
- Body limit MAX_CONTENT_LENGTH_KB=1024.

| Method | Path | Endpoint | Permission | Limit/CSRF | Response |
|---|---|---|---|---|---|
| POST | /w/<config_id> | dynamic_webhook webhook.py:224 | public; per-endpoint Bearer (Fernet, constant-time), HMAC X-HookWise-Signature/Timestamp/Nonce hex HMAC-SHA256 over `ts.nonce.body`, skew 300 s, nonce 16-128 chars Redis NX 660 s (replay 409), IP allow-list; no auth and not allow_unauthenticated -> 403 | CSRF exempt; per-endpoint rate_limit_per_minute (1..10000, def 60) by config_id for non-401/403; per-IP WEBHOOK_REJECTION_LIMIT 30/min for 401/403 | JSON 202/404/403/401/409/415/400/503 |
| GET | / | index routes.py:289 | dashboard:read | | index.html |
| GET | /webhooks | webhooks routes.py:376 | endpoint:read | | webhooks.html |
| GET | /webhooks/<id> | webhook_detail routes.py:296 | endpoint:read | | 302 /webhooks?detail=id or 404 |
| GET | /favicon.ico | routes.py:306 | public | | static png |
| GET | /api/webhooks/<id>/detail | routes.py:320 | endpoint:read | | JSON |
| GET | /api/activity/stream | activity_api.py:50 | dashboard:read | | JSON |
| PUT,DELETE | /api/activity/events/<log_id>/annotation | activity_api.py:92 | own | CSRF | JSON |
| GET | /api/activity/history | api.py:214 | dashboard:read | | JSON |
| POST | /api/activity/trigger-timeout-check | api.py:280 | settings:write | CSRF | JSON |
| GET | /history | api.py:295 | history:read | | history.html / history_rows.html (?partial=true) |
| GET | /audit | api.py:342 | audit:read | | audit.html |
| POST | /api/logs/<id>/replay, /history/replay/<id> | api.py:352 | history:retry +hard | CSRF | JSON |
| POST | /history/delete/<id>, /history/delete-all, /history/bulk-delete | api.py:399-420 | history:delete | CSRF | JSON |
| POST | /endpoint/dry-run-llm/<id> | api.py:471 | endpoint:test | CSRF | JSON {task_id} |
| GET | /endpoint/dry-run-llm/status/<task_id> | api.py:488 | endpoint:test | | JSON (Celery AsyncResult) |
| GET | /api/stats, /api/stats/history | api.py:504,614 | dashboard:read | | JSON |
| GET | /api/cw/boards, priorities, statuses/<b>, types/<b>, subtypes/<b>, items/<b>, companies?search= | connectwise_api.py, api.py:655-732 | endpoint:read | | JSON; Redis `hookwise_cw_*` 3600 s, only non-empty cached |
| GET | /health/llm, /api/health/llm | health_api.py:19 | settings:read | | JSON |
| GET | /readyz | api.py:740 | public | exempt | JSON 200/503 |
| GET | /health | api.py:756 | public | exempt | JSON {status:"ok",timestamp}/503 |
| GET | /health/services | api.py:771 | settings:read | exempt | JSON |
| GET | /admin/maintenance | api.py:832 | settings:read | | admin_maintenance.html or JSON |
| POST | /admin/maintenance | api.py:841 | settings:write | CSRF | JSON or 302 |
| GET | /settings | api.py:863 | settings:read | | settings.html |
| POST | /settings/update | api.py:885 | settings:write | CSRF | 302 + flash |
| POST | /admin/clear-cache, /admin/generate-api-key, /admin/llm-test | api.py:919-941 | settings:write | CSRF | JSON |
| GET | /admin/llm-test/status/<task_id> | api.py:971 | settings:read | | JSON |
| POST | /api/feedback | api.py:986 | own | CSRF | JSON |
| POST | /api/debug/process | api.py:1084 | endpoint:test | CSRF exempt | JSON |
| GET | /metrics | api.py:1103 | login required (despite public map) | | Prometheus text |
| GET | /admin/backup | backup_api.py:40 | settings:write | | attachment hookwise-config.hwbackup |
| POST | /admin/restore | backup_api.py:41 | settings:write | CSRF multipart backup_file | JSON |
| POST | /endpoint/test/<id>, /endpoint/dry-run/<id> | delivery_api.py:105 | endpoint:test | CSRF | JSON |
| GET,POST | /login | auth.py:110 | public | 5/min POST, CSRF | login.html / 302 |
| GET,POST | /settings/2fa/setup | auth.py:248 | own | CSRF | setup_2fa.html / 302 |
| POST | /settings/2fa/disable | auth.py:289 | own | 5/min CSRF | 302 |
| GET | /settings/account | auth.py:318 | own | | account_settings.html |
| POST | /settings/account/password | auth.py:330 | own | 5/min CSRF | 302 |
| POST | /settings/account/sessions/<sid>/revoke, .../revoke-others | auth.py:375,390 | own | CSRF | 302 |
| POST | /logout | auth.py:408 | public | CSRF | 302 /login |
| GET | /auth/entra/login, /auth/entra/callback | auth_entra.py:213,227 | public | | 302 |
| GET | /customer-webhooks | customer_webhooks.py:26 | endpoint:read | | html |
| GET,POST | /customer-webhooks/new, /<wid>/edit | :165,:174 | endpoint:write | CSRF | form / 302 |
| POST | /customer-webhooks/<wid>/targets/<int:i>/reveal | :184 | secret:reveal +hard | CSRF | JSON no-store |
| POST | /customer-webhooks/<wid>/toggle | :207 | endpoint:write | CSRF | 302 |
| GET | /customer-webhooks/<wid>/deliveries | :223 | history:read | | html |
| POST | /customer-webhooks/<wid>/deliveries/clear | :239 | history:delete | CSRF | 302 |
| GET,POST | /customer-webhooks/<wid>/test | forwarding_test.py:81 | endpoint:test +hard | CSRF | html / 302 ?batch= |
| GET | /api/dashboard/overview, /analytics | dashboard_api.py:353 | dashboard:read | | JSON (413 range) |
| GET,PATCH,DELETE | /api/dashboard/preferences | :355 | own | CSRF | JSON |
| GET | /api/endpoints/summary | endpoint_summary.py:194 | endpoint:read | | JSON |
| POST | /endpoint/toggle-pin/<id>, /endpoint/reorder | endpoints.py:68,78 | endpoint:write | CSRF | JSON |
| GET,POST | /endpoint/new, /endpoint/edit/<id> | :104,:189 | endpoint:write | CSRF | form.html / 302 |
| POST | /endpoint/toggle/<id>, /endpoint/quick-update/<id> | :283,:318 | endpoint:write | CSRF | JSON |
| POST | /endpoint/rotate-token/<id> | :297 | secret:rotate +hard | CSRF | JSON no-store / 302 |
| GET | /endpoint/export/<id> | :341 | endpoint:read | | JSON attachment |
| POST | /endpoint/import | :367 | endpoint:write | CSRF | JSON |
| POST | /endpoint/archive/<id>, /endpoint/restore/<id> | :425,:443 | endpoint:archive | CSRF | 302 |
| POST | /endpoint/clone/<id> | :459 | endpoint:write | CSRF | 302 |
| GET | /endpoint/token/<id> | :511 | secret:reveal +hard | | JSON no-store |
| POST | /endpoint/bulk/archive | :540 | endpoint:archive | CSRF | JSON |
| POST | /endpoint/bulk/pause, update, resume | :557-596 | endpoint:write | CSRF | JSON |
| POST | /endpoint/bulk/export | :609 | endpoint:read | CSRF | JSON attachment |
| GET | /api/history/advanced | history_ops.py:172 | history:read | | JSON |
| GET,POST | /api/history/saved-searches | :203 | own | CSRF | JSON |
| DELETE | /api/history/saved-searches/<id> | :224 | own | CSRF | JSON |
| GET | /api/history/<id>/diagnostics | :232 | history:read | | JSON |
| POST | /api/history/<id>/retry, /replay-edits, /api/history/dlq/replay | :249-297 | history:retry +hard | CSRF | JSON |
| GET | /api/history/operations | :316 | history:read | | JSON |
| GET | /tenantmap | tenantmap.py:60 | tenantmap:read | | html |
| POST | /tenantmap/add, edit/<id>, delete/<id>, delete/undo | :68-165 | tenantmap:write | CSRF | 302 |
| GET | /settings/identity | user_api.py:212 | user:read | | identity.html |
| GET,POST | /api/users | :233,:263 | user:read / user:manage | CSRF | JSON |
| PATCH,DELETE | /api/users/<id> | :312,:373 | user:manage | CSRF | JSON |
| POST | /api/users/<id>/password | :415 | user:manage | CSRF | JSON |
| DELETE | /api/users/<id>/mfa, /entra-binding | :452,:584 | user:manage | CSRF | JSON |
| PUT | /api/users/<id>/roles, /authorization-override | :474,:514 | user:manage | CSRF | JSON |
| GET,POST | /api/roles | :598,:614 | user:read / user:manage | CSRF | JSON |
| PATCH,DELETE | /api/roles/<id> | :644,:697 | user:manage | CSRF | JSON |
| GET | /api/permissions | :713 | user:read | | JSON |
| POST | /api/entra/settings | :727 | user:manage | CSRF | JSON |
| GET | /static/<path> | Flask | public | | file |

InvariantProtectionUnavailable -> JSON 503 (user_api.py:205).

Socket.IO (extensions.py:83, live_feed.py): path /socket.io/, Redis message queue, CORS SOCKETIO_ALLOWED_ORIGINS.
connect needs trusted IP + live session + dashboard:read; room `live:payloads` with history:read else `live`.
30 s sweep re-checks sockets. Only emit: `new_log` {timestamp, message, level, config_name, payload (masked, null in `live`), ticket_id}.

RBAC catalog (rbac/catalog.py): 17 permissions; presets admin, operator, viewer; legacy role mapping admin=all, user/operator=operator, else viewer.

## 3. Deployment contract

- Port 5000; gunicorn gevent, 1 worker (process-local socket registry), timeout 420. Entrypoint `exec "$@"`; non-root appuser; /app.
- Compose: hookwise-proxy (/health), hookwise-worker (celery inspect ping), hookwise-beat (schedule mtime), hookwise-migrate
  (`flask db upgrade && flask bootstrap-admin`), hookwise-llm (ollama), redis (requirepass), postgres 16.
  Optional secret `/run/secrets/entra_client_secret`.
- CLI (commands.py): `bootstrap-admin [--reset-password]`, `clear-cw-cache`, `rotate-encryption-key` (OLD_ENCRYPTION_KEY -> ENCRYPTION_KEY;
  covers User.otp_secret, WebhookConfig.bearer_token, hmac_secret only), `flask db ...`.
- Startup: AUTO_DB_UPGRADE runs alembic upgrade head; BOOTSTRAP_ADMIN; RBAC schema bootstrap; route coverage (RBAC_STRICT_ROUTES);
  fails without SECRET_KEY (unless DEBUG_MODE) or with a published ENCRYPTION_KEY.
- Env vars: SECRET_KEY, DEBUG_MODE, ENCRYPTION_KEY, OLD_ENCRYPTION_KEY, RBAC_ENFORCE, RBAC_SCHEMA_BOOTSTRAP, RBAC_STRICT_ROUTES,
  WTF_CSRF_TIME_LIMIT, TESTING, SESSION_COOKIE_SECURE, MAX_CONTENT_LENGTH_KB, DATABASE_URL, AUTO_DB_UPGRADE, HTTPS_ORIGIN,
  ENABLE_HSTS, FORCE_HTTPS, USE_PROXY, PROXY_FIX_COUNT, BOOTSTRAP_ADMIN, GUI_PASSWORD, REDIS_PASSWORD/HOST/PORT,
  LIMITER_STORAGE_URI, SOCKETIO_ALLOWED_ORIGINS, SOCKETIO_ASYNC_MODE, PORT, CELERY_BROKER_URL, CELERY_TASK_SOFT_TIME_LIMIT,
  CELERY_TASK_TIME_LIMIT, LLM_TIMEOUT(900), VIABILITY_TTL(300), LOG_RETENTION_DAYS(30), CELERY_CONCURRENCY, GUI_BASIC_AUTH,
  GUI_TRUSTED_IPS, WEBHOOK_REJECTION_LIMIT, OLLAMA_HOST, AI_MODEL(qwen3.5:4b), LLM_CONTEXT_LENGTH(4096), LLM_MAX_TOKENS(512),
  LLM_THINK, CW_URL, CW_COMPANY, CW_PUBLIC_KEY, CW_PRIVATE_KEY, CW_CLIENT_ID, CW_SERVICE_BOARD, CW_STATUS_NEW, CW_STATUS_CLOSED,
  CW_CONNECT_TIMEOUT(5), CW_READ_TIMEOUT(30), CW_DEFAULT_COMPANY_ID, CW_TICKET_PREFIX("Alert:"), CW_WEB_URL, ENTRA_ENABLED,
  ENTRA_TENANT_ID, ENTRA_CLIENT_ID, ENTRA_REDIRECT_URL, ENTRA_CLIENT_SECRET_FILE, ENTRA_SCOPES, ENTRA_VIEWER_APP_ROLE,
  ENTRA_OPERATOR_APP_ROLE, ENTRA_AUTO_PROVISION, CIPP_DEFENDER_BASELINE_HOURS, CIPP_DEFENDER_BUNDLE_HOURS.
- Redis runtime keys (db 0): hookwise_maintenance_mode, hookwise_log_retention_days, hookwise_health_webhook, CIPP exclude list,
  hookwise_master_api_key_sha256, hookwise_cw_*, hookwise:otp_used:*, hookwise:otp_failures:*, hookwise:hmac-nonce:*,
  hookwise:rate-limit:*, hookwise_timeout_check_last_run, metrics registry.

## 4. Outbound integrations

- ConnectWise (client.py): Basic base64("{CW_COMPANY}+{PUB}:{PRIV}"), header clientId; retry 5, backoff 2, jitter 0.1 on 429/5xx for
  GET/HEAD/OPTIONS only, Retry-After honoured. Endpoints: /service/tickets (search, get, patch, create), /notes, /configurations,
  /company/configurations, /service/boards[/id/statuses|types|subtypes|items], /service/priorities, /company/companies.
- Ollama (utils.py:28): POST /api/generate {model, prompt, system, stream:false, options{num_ctx,num_predict,temperature:0.1}}, `think`
  when model starts with qwen3.5; returns response.strip() or None. Health GET /api/tags 5 s.
- PagerDuty (services/pagerduty_events.py): Events v2, URL allow-list (events / events.eu), dedup_key "hookwise:"+id (sha256 if long), 512 KiB cap.
- Customer webhooks (services/customer_webhooks.py): HTTPS:443 only, public IPs only, pinned IP + SNI, no redirects/proxies, 5/10 s timeouts,
  headers Content-Type, User-Agent Hookwise/Customer-Webhooks, Idempotency-Key, X-HookWise-Delivery-ID, optional Bearer,
  optional X-HookWise-Timestamp + X-HookWise-Signature sha256=hex(HMAC(secret, ts+"."+body)); MAX_ATTEMPTS 5, MAX_TARGETS 10;
  retry 408/425/429/5xx with min(30*2**n,1800) s; lease 5 min; terminal states scrub payload.
- Health webhook (tasks.py:117-146): POST {"content": ...} to Redis hookwise_health_webhook, 5 s, no redirects.
- Entra (auth_entra.py): MSAL auth-code + PKCE, authority login.microsoftonline.com/{tenant}, roles from App Role claims, no Graph.
- No email.

## 5. Tests

- pytest, 72 files / ~728 tests, all on SQLite in-memory with mocked Redis and mocked outbound calls (conftest.py).
- CI uses Postgres only for `flask db upgrade && flask db check` and downgrade/upgrade.
- tests/integration: real compose stack + cw_mock.py + Playwright, gated on HOOKWISE_IT_BASE_URL (.github/workflows/integration.yml).

## Known quirks (keep as-is per "no behaviour change")

- Master API key generated but never used for auth.
- GUI_USERNAME never read.
- /metrics in public map but still needs login.
- Celery 5-retry cap overrides endpoint retry setting.
- CSRF applies to Basic-auth API callers.
- rotate-encryption-key skips forwarding secrets.
- Orphan RBAC map entry main.maintenance_mode_page.
