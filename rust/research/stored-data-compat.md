# Stored data and protocol compatibility

Read-only survey (2026-11-30). Library behaviour is from the pinned versions (werkzeug 3.1.9, itsdangerous 2.2.0,
flask-wtf 1.3.0, flask-limiter 4.1.1 / limits 5.8.0, python-socketio 5.18.1, cryptography 50.0.2, jsonpath-ng 1.16.0,
regex 2026.11.7, msal 1.39.0, pyotp 2.10.0). The local .venv is broken, so library internals were not read from disk:
verify each item against library source before porting the unit that needs it.

## Must stay byte-compatible (data written before cutover is read after it)

- Passwords: werkzeug `scrypt:32768:8:1$salt$hex` (hashlib.scrypt, salt as ASCII bytes, dklen 64); old rows may be
  `pbkdf2:sha256:<iters>$salt$hex`. Verify both, parameters from the prefix, constant-time. Column String(256) (models.py:31).
  Dummy hash for timing (utils.py:25).
- Fernet with ENCRYPTION_KEY (utils.py:592-634), no TTL: webhook_config.bearer_token, hmac_secret; user.otp_secret;
  customer_webhook.target_url, additional_urls (JSON list plaintext), bearer_token, signing_secret, pagerduty_routing_key.
  `ensure_encrypted` encrypts only values that do not already decrypt. Published-key refusal (utils.py:574-589). MultiFernet rotation.
- TOTP: pyotp SHA1/6/30 s, valid_window=1, spaces stripped; issuer "HookWise". OTP replay key sha256(f"{uid}:{otp}") NX EX 180.
- Persisted hashes over canonical JSON (dedup and unique constraints across cutover):
  - customer_webhook_delivery.event_key = sha256(f"{company_id}:{json.dumps(alert, sort_keys=True, separators=(',',':'), ensure_ascii=False)}"),
    target_index>0 -> sha256(f"{event_key}:{idx}"); source id sha256("hookwise-source:"+config_id) (services/customer_webhooks.py:491-535).
  - CIPP payload_hash (services/cipp_defender.py:149-161) and fallback incident key (default separators, ensure_ascii, default=str, :120).
  - ticket cache token sha256(b"\x00") / sha256(b"\x01"+utf8) (tasks.py:263-265); defender op suffix sha256(incident_key)[:12] (tasks.py:338).
  - PagerDuty dedup key (services/pagerduty_events.py:146-149).
  - Needs an exact Python `json.dumps` emulation: float repr (1e+16, 1e-05), big ints, ensure_ascii surrogate pairs, default=str.
- JSON stored as Text (no JSONB/Pickle/Enum): json_mapping, routing_rules, maintenance_windows, webhook_log.payload/headers/error_chain,
  delivery_outbox.arguments, cipp seen_alert_ids, user_preference layout/hidden_kpis, saved_history_search.filters, delivery payload.
  Flask get_json accepts NaN/Infinity, last duplicate key wins, big ints, order kept; stored verbatim.
  -> serde_json with preserve_order + arbitrary_precision, plus NaN/Infinity handling.
- jsonify responses: sorted keys, ensure_ascii.
- DateTime: most columns naive TIMESTAMP holding UTC; timestamptz: webhook_config.archived_at, last_threshold_alert_at, stale_checked_at.
  isoformat(): no fraction when micros=0, no offset for naive, +00:00 for aware. Visible in API and backups.
- Python-side defaults Rust must supply on INSERT (status='queued', role='user', trigger_field='heartbeat.status', open_value='0',
  close_value='1', seen_alert_ids='[]', ...). IDs: uuid4 strings, token_urlsafe(48) endpoint ids, token_urlsafe(32) bearer/session ids.
- Runtime DDL at startup: RBAC tables and user bridge columns under pg_advisory_xact_lock(0x484F4F4B) (rbac/schema_bridge.py:86-182),
  idempotent role seed, epoch bump on change.
- Backups (services/backups.py): file = one Fernet token of b"hookwise-config-backup\n" + json.dumps(doc, separators=(",",":"),
  sort_keys=True) (ensure_ascii). doc v2 {format, version, generated_at, configs, global_mappings, customer_webhooks, preferences};
  credentials stay Fernet ciphertext inside. Import: 5 MiB cap, plaintext JSON accepted (list = legacy v1), purpose prefix optional,
  versions 1-2, strict validation, one transaction, tenant-map revision bump.
- Redis keys (plain strings/JSON, no pickle): see contract-inventory.md section 3, plus hookwise_entra_* settings,
  hookwise_cipp_app_certificate_exclude_names, hookwise_ticket:<cfg>:<sha>:<summary> (86400) + :viable (VIABILITY_TTL),
  hookwise:cw:quota:*, hookwise:metrics:counter:<name>:<json labels with ", " ": ">, hookwise:otp_failures:<uid> (lock at >=10, EX 900),
  hookwise:tenantmap:revision, hookwise:tenantmap:undo:<token> (EX 15), session registry hookwise:user-session:*, user-sessions:*,
  revoked-session:*, user-sessions-revoked-at:* (Python repr float), user-sessions-revoked-by:*.

## Behaviour that is hard to match exactly in Rust

- Routing regex uses PyPI `regex` (not `re`): regex.search(p, v, IGNORECASE, timeout=0.05), pattern <=1000, value <=100000,
  errors/timeouts -> False (services/routing.py:40-55). Reachable: lookaround incl. variable-length lookbehind, backrefs, atomic,
  possessive, inline flags, \p{..}, recursion, fuzzy (?e), \G. No Rust crate covers all of it with a wall-clock timeout.
- Matched values are Python str() of JSONPath results: "None", "True", float repr, dict/list repr ({'a': 1}). Same for triggers
  (routing.py:164-167) and description templates (tasks.py:304).
- jsonpath-ng base grammar (no filters), first match, key order for * and .., LRU 128, bounded mode (utils.py:262-303).
- Mapping templates (routing.py:86-121), description template regex (tasks.py:268-311), mask_secrets (utils.py:669-696).
- fnmatchcase over casefold() (utils.py:414); tenant matching NFKC + casefold + urlsplit (services/tenant_mappings.py:63-83).
- Flask session cookie and Flask-WTF CSRF: not carried over (ADR-003); new Rust sessions must keep the same keys' semantics
  (perms cache + RBAC epoch, session_started_at vs revoked-at, flashes).
- flask-limiter fixed-window keys: counters are short-lived, exact key sharing not needed.
- Socket.IO: single namespace, connect/disconnect only, emit `new_log` to rooms `live` / `live:payloads`, 30 s re-auth sweep.
- Entra: MSAL auth-code + PKCE, flow stored in session, claims tid/oid/preferred_username|upn/roles, account binding rules
  (auth_entra.py), role refresh with epoch bump in the same transaction.
- RBAC resolution order (rbac/resolver.py:146-216): override -> entra_role -> rbac_user_role union -> legacy role; intersect catalog;
  failure grants nothing. Epoch row rbac_meta(id=1), inserted as (1,2) if missing.
