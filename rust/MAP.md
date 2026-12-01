# Rust port map

**Status 2026-12-01: complete.** Every unit below is done; the Python app is removed (tag `python-oracle` keeps it). See HANDOFF.md and ADR-010.

Goal: replace the Python app (Flask web, Celery worker and beat, CLI) with one Rust binary, in place, with no data
loss and no behaviour change (ADR-001..009 in [DECISIONS.md](DECISIONS.md)). Workflow:
[rust-anything whole-app](https://github.com/erkamyaman/rust-anything/blob/main/skills/rust-anything/whole-app.md).

Facts: [research/contract-inventory.md](research/contract-inventory.md) (routes, tasks, env, integrations),
[research/stored-data-compat.md](research/stored-data-compat.md) (formats that must stay byte-compatible).

## How to run the harness

Record needs the Python app, so run this from a `python-oracle` worktree with the current `rust/` copied over it (see
"Comparing with Python" in [core/PORTING.md](core/PORTING.md)).

```sh
docker build -t hookwise-ra -f rust/harness/toolbox.Dockerfile .
docker compose -f rust/harness/compose.yml up -d pg redis --wait
docker compose -f rust/harness/compose.yml run --rm toolbox sh rust/harness/record.sh   # fixture + record original
docker compose -f rust/harness/compose.yml run --rm toolbox sh rust/harness/replay-rust.sh # replay against Rust
```

Cases live in `rust/harness/cases.py` (requests, as which fixture user). Each case compares status, headers, body, the
full DB state, the app's Redis keys, queued jobs (task + args, queue-format neutral) and outbound HTTP.
Record and replay must run in the same session: fixture times are relative to now and cookies expire after 31 days.

## Units (state: open | claimed by <session> <date> | done)

Wave 0: foundation (no routes yet)
| Unit | State | Notes |
|---|---|---|
| harness: cover every route, incl. error paths and each permission level | done | per-module case files in harness/cases/ |
| harness: worker cases (each Celery task and beat job run once against the fixture, CW/Ollama via effect sink with canned responses) | done | |
| app skeleton: axum + tokio, config from env, sqlx pool, Redis | done | rust/core; alembic head check comes with migrate.rs |
| pycompat: Python json.dumps / Flask jsonify bytes, str()/repr of JSON values, isoformat, casefold/NFKC, fnmatch | done | foundation for ADR-008 |
| flask session cookie + Flask-WTF CSRF (ADR-009) | done | itsdangerous, TaggedJSON |
| crypto: Fernet/MultiFernet, werkzeug scrypt + pbkdf2, TOTP | done | |
| templates: minijinja over templates/ unchanged + Flask globals (url_for, csrf_token, static_asset, flashes, ...) | done | |
| middleware: security headers, maintenance mode, limiter (fixed window), error pages, body limit, ProxyFix | done | |

Wave 1: auth
| login / 2FA / logout / account | done | |
| session registry (user_sessions.py) | done | |
| RBAC resolver, epoch, route guard, hard checks, role seed | done | |
| Basic auth, trusted IPs | done | |
| Entra (MSAL auth-code + PKCE) | done | |

Wave 2: ingest
| /w/<id>: bearer, HMAC + nonce, IP allow-list, rate limits, outbox | done | |
| routing: jsonpath-ng semantics, PCRE2 (ADR-005), templates, mask_secrets | done | |

Wave 3: worker
| job queue + worker + beat (same intervals) | done | |
| process_webhook / handle_webhook_logic + ConnectWise client + LLM | done | biggest unit (tasks.py:1711-2351) |
| cleanup_logs, verify_endpoint_health, check_webhook_timeouts, outbox dispatch | done | |
| customer webhooks delivery (pinned DNS, signing) + PagerDuty | done | |

Wave 4: UI and API routes (by module: endpoints, history/history_ops, dashboard, activity, settings/admin, users/roles,
tenantmap, customer_webhooks, backup/restore, delivery/dry-run, health/metrics, connectwise lookups) | done | |

Wave 5: Socket.IO live feed (socketioxide) | done (socketio-check.sh) | |

Wave 6: ship
| migrations as sqlx SQL with alembic_version bookkeeping (ADR-006) + schema-equality CI | done | |
| CLI subcommands (ADR-007), Dockerfile, compose files, healthchecks, CHANGELOG/README | done | |
| `rust/cutover.sh`: drain queue, pg_dump, head check, PCRE2 rule check (ADR-005), start Rust | done | |
| acceptance on a Python-populated DB: old password logs in, old backup restores, rules match | done | |

## Open questions

- None blocking wave 0.

## Out of scope

- Celery message compatibility (ADR-003), Python-era bugs are kept as-is (see quirks in contract-inventory.md).

## Harness gaps (from review, 2026-11-30)

- Server-issued cookies are wildcarded, so flows that need a cookie the server just set are unchecked (login, 2FA
  pending step, flashes after redirect, tenant-map undo, forwarding-test tokens, entra_flow). Read side: pre-sign
  mid-flow cookies in seed.py. Write side: decode Set-Cookie with Flask's serializer and compare the dict. Blocks wave 1.
- Env profiles: `rust/harness/profiles.sh` records and replays USE_PROXY, GUI_BASIC_AUTH, GUI_TRUSTED_IPS (with and
  without proxy), RBAC_ENFORCE=log|off, FORCE_HTTPS (HTTPS_ORIGIN unset/matching/foreign) and rate limits with limiter
  counters compared (cases in `rust/harness/profiles/`; recordings are not committed). Still open: Entra on,
  SESSION_COOKIE_SECURE default.
- Framework behaviour to pin: 405 + Allow, HEAD, OPTIONS, trailing-slash redirects, converter 404s, 413, malformed
  JSON, static conditional/Range requests. `--no-traps` is on.
- db_state.py masks every timestamp as <ts>: classify instead (near now or not, aware or naive).
- Socket.IO has no verification method yet.
- Reference durability: seed and cookies are regenerated per recording; needs a pinned clock + committed fixture
  before Python can be deleted.
