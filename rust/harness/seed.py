"""Build the record/replay fixture from the Python app itself.

Runs in the harness toolbox (rust/harness/compose.yml) against a fresh Postgres and Redis:
1. migrates the empty database with Alembic and bootstraps the admin,
2. adds fixture rows through the app's own models,
3. starts the app, logs every fixture user in over HTTP and keeps the real session cookie and
   CSRF token each login produced (ADR-009),
4. writes seed.sql, redis-seed.json and cookies.json next to this file.

Fixture timestamps are relative to now, so record.sh rebuilds the fixture on every recording and
replay runs right after it (cookies expire after Flask's 31-day session lifetime).
"""

import json
import os
import re
import subprocess
import sys
import time
from datetime import datetime, timedelta, timezone
from pathlib import Path

import requests

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
PORT = 5099
USERS = {  # username: (password, legacy role)
    "admin": (os.environ["GUI_PASSWORD"], "admin"),
    "operator": ("harness-operator-pass", "user"),
    "viewer": ("harness-viewer-pass", "viewer"),
}
CONFIG_IDS = ["cfg-alpha-0000000000000000000000000000000000000000000000000001", "cfg-bravo-0000000000000000000000000000000000000000000000000002"]
HISTORY_CONFIG = "cfg-hist-charlie-00000000000000000000000000000000000000000000003"
ENDPOINT_IDS = {name: f"cfg-{name}-".ljust(63, "0") + str(n) for n, name in [(3, "ep-charlie"), (4, "ep-delta"), (5, "ep-echo")]}


def sh(*cmd: str, **kw) -> None:
    subprocess.run(cmd, check=True, cwd=ROOT, **kw)


def migrate_and_seed() -> None:
    sh("psql", "-q", "-v", "ON_ERROR_STOP=1", "-c", "DROP SCHEMA public CASCADE; CREATE SCHEMA public;")
    import redis
    redis.Redis(host=os.environ["REDIS_HOST"]).flushall()
    env = {**os.environ, "FLASK_APP": "app.py"}
    sh("flask", "db", "upgrade", env=env)
    sh("flask", "bootstrap-admin", env=env)

    sys.path.insert(0, str(ROOT))
    from werkzeug.security import generate_password_hash

    from hookwise import create_app
    from hookwise.extensions import db
    from hookwise.models import CustomerWebhook, EndpointTag, User, WebhookConfig, WebhookLog

    app = create_app()
    now = datetime.now(timezone.utc)
    with app.app_context():
        for name, (password, role) in USERS.items():
            if name == "admin":
                continue
            db.session.add(User(username=name, password_hash=generate_password_hash(password), role=role))
        alpha = WebhookConfig(id=CONFIG_IDS[0], name="Alpha uptime", bearer_token="alpha-bearer-token-0001",
                              board="Service Board", status="New", priority="Priority 3",
                              customer_id_default="ACME", display_order=1)
        bravo = WebhookConfig(id=CONFIG_IDS[1], name="Bravo backups", bearer_token="bravo-bearer-token-0002",
                              is_enabled=False, display_order=2, trusted_ips="10.0.0.0/8",
                              routing_rules=json.dumps([{"path": "$.monitor.name", "regex": "^db-(?=prod)",
                                                         "overrides": {"priority": "Priority 1"}, "stop_processing": True}]))
        db.session.add_all([alpha, bravo])
        db.session.flush()
        # Endpoint-management fixtures (cases/endpoints.py mutates only these).
        charlie = WebhookConfig(id=ENDPOINT_IDS["ep-charlie"], name="Charlie edit", bearer_token="charlie-bearer-token-0003",
                                bearer_token_last4="0003", customer_id_default="ACME", board="Service Board", status="New",
                                priority="Priority 2", hmac_secret="charlie-hmac-secret", display_order=3,
                                json_mapping=json.dumps({"summary": "$.title"}), maintenance_windows="[]",
                                ai_prompt_template="Explain <it> & fix", tags=[EndpointTag(name="prod"), EndpointTag(name="db")])
        delta = WebhookConfig(id=ENDPOINT_IDS["ep-delta"], name="Delta archived", bearer_token="delta-bearer-token-0004",
                              is_enabled=False, display_order=4, archived_at=now - timedelta(days=1))
        echo = WebhookConfig(id=ENDPOINT_IDS["ep-echo"], name="Echo rotate", bearer_token="echo-bearer-token-0005", display_order=5)
        db.session.add_all([charlie, delta, echo])
        db.session.flush()
        db.session.add(CustomerWebhook(name="Charlie SOC", config_id=ENDPOINT_IDS["ep-charlie"], company_id="ACME",
                                       target_url="https://soc.example.com/hook", score_path="$.score", minimum_score=5.0,
                                       severity_path="$.severity"))
        for i, (status, action) in enumerate([("processed", "create"), ("failed", None), ("dlq", None)]):
            db.session.add(WebhookLog(config_id=CONFIG_IDS[0], request_id=f"req-{i:04d}",
                                      payload=json.dumps({"heartbeat": {"status": i % 2}, "monitor": {"name": f"web-{i}"}, "msg": "Ünïcødé ✓"}),
                                      headers=json.dumps({"Content-Type": "application/json"}),
                                      status=status, action=action, ticket_id=1000 + i if action else None,
                                      source_ip="203.0.113.7", received_at=now - timedelta(hours=i + 1)))
        db.session.commit()
        seed_history(db, now)
        seed_dashboard(db, now)
        seed_settings_and_tenantmap(db)
        seed_user_targets(db)
        seed_forwarding(db, now)


FWD_IDS = [f"00000000-0000-4000-8000-0000000006{i:02d}" for i in range(1, 5)]
FWD_TEST_TOKEN = "0123456789abcdef0123456789abcdef"


def seed_forwarding(db, now) -> None:
    """Forwarding connectors and deliveries (cases/forwarding.py); cases run in order on one database, so H1/H3 stay pristine until 650+."""
    from hookwise.models import CustomerWebhook, CustomerWebhookDelivery

    A, B = CONFIG_IDS
    db.session.add_all([
        CustomerWebhook(id=FWD_IDS[0], name="ACME on-call", comment="Bereitschaft <Team A>", config_id=A, company_id="ACME",
                        target_url="https://alarm.example.com/hook",
                        additional_urls=json.dumps(["https://backup.example.net/hook?k=1"]),
                        score_path="", minimum_score=0, severity_path="$.Results[*].Severity", minimum_severity="high",
                        status_path="", bearer_token="fwd-bearer-0001", signing_secret="fwd-signing-0001",
                        payload_format="hookwise", is_enabled=True, destination_generation=1, created_at=now - timedelta(days=4)),
        CustomerWebhook(id=FWD_IDS[1], name="ACME paused", config_id=A, company_id="ACME",
                        target_url="https://hooks.example.org/in", score_path="", minimum_score=0,
                        payload_format="hookwise", is_enabled=False, destination_generation=1, created_at=now - timedelta(days=3)),
        CustomerWebhook(id=FWD_IDS[2], name="ACME PagerDuty", config_id=A, company_id="ACME",
                        target_url="https://events.eu.pagerduty.com/v2/enqueue", score_path="$.Results[*].Score", minimum_score=50,
                        severity_path="", minimum_severity="high", status_path="$.Results[*].Status",
                        payload_format="pagerduty", pagerduty_routing_key="abcdefabcdefabcdefabcdefabcdef12",
                        is_enabled=True, destination_generation=3, created_at=now - timedelta(days=2)),
        CustomerWebhook(id=FWD_IDS[3], name="Bravo relay", config_id=B, company_id="BRAVO",
                        target_url="https://relay.example.com/bravo", score_path="", minimum_score=0,
                        payload_format="hookwise", is_enabled=True, destination_generation=1, created_at=now - timedelta(days=1)),
    ])
    db.session.flush()
    statuses = ["pending", "sending", "delivered", "failed", "cancelled"]
    for i in range(55):
        status = statuses[i % 5]
        db.session.add(CustomerWebhookDelivery(
            webhook_id=FWD_IDS[0], event_key=f"seed-{i:03d}", target_index=i % 2, destination_generation=1,
            payload="{}" if status in ("delivered", "failed", "cancelled") else json.dumps({"event": "hookwise.customer_alert", "n": i}),
            status=status, attempts=i % 6, response_status={"delivered": 200, "failed": 500}.get(status),
            error_message="Empfänger antwortete mit HTTP 500." if status == "failed" else None,
            next_attempt_at=now - timedelta(minutes=i), created_at=now - timedelta(minutes=i, seconds=1),
            completed_at=now - timedelta(minutes=i) if status in ("delivered", "failed", "cancelled") else None))
    db.session.add(CustomerWebhookDelivery(
        webhook_id=FWD_IDS[0], event_key=f"test:{FWD_TEST_TOKEN}:0:0", target_index=0, destination_generation=1,
        payload=json.dumps({"event": "hookwise.customer_alert", "test": True}), status="pending", attempts=0,
        next_attempt_at=now, created_at=now - timedelta(seconds=30)))
    db.session.commit()


def seed_history(db, now) -> None:
    """History/audit fixture (cases 300-399): fixed ids, a paused draft endpoint, saved searches."""
    from hookwise.models import AuditLog, SavedHistorySearch, User, WebhookConfig, WebhookLog, WebhookRetryAttempt

    a, c = CONFIG_IDS[0], HISTORY_CONFIG
    db.session.add(WebhookConfig(id=c, name="Charlie paused", bearer_token="charlie-bearer-token-0003",
                                 is_enabled=False, is_draft=True, display_order=3))
    db.session.flush()
    secret_payload = '{"api_key": "s3cr3t", "score": 1e2, "nested": {"Password": "x", "ok": [1, 2.50]}, "name": "Zoë"}'
    rows = [  # id suffix, config, status, payload, extra columns
        ("301", a, "retrying", secret_payload, dict(
            headers='{"Authorization": "Bearer abc", "X-Trace": "t1"}', retry_count=2, correlation_id="corr-0301",
            error_type="cw_timeout", error_message="HTTP 502 from ConnectWise", processing_time=1.25, matched_rule="rule-a",
            error_chain='[{"stage": "connectwise", "token": "zzz", "detail": {"status": 502}}]',
            queued_at=now - timedelta(minutes=59), processing_started_at=now - timedelta(minutes=58),
            connectwise_started_at=now - timedelta(minutes=58), connectwise_responded_at=now - timedelta(minutes=57),
            retry_exhausted_at=now - timedelta(minutes=30), source_ip="198.51.100.4")),
        ("302", a, "failed", "not json{", dict(error_chain="broken", error_message="Bad payload", error_type="parse_error")),
        ("303", a, "dlq", '{"monitor": {"name": "db-1"}, "heartbeat": {"status": 0}}', dict(retry_count=5)),
        ("304", a, "processed", '{"monitor": {"name": "web-9"}}', dict(action="close", ticket_id=2001, processing_time=0.5)),
        ("305", c, "failed", '{"monitor": {"name": "c-1"}}', {}),
        ("306", c, "dlq", '{"monitor": {"name": "c-2"}}', {}),
        ("307", a, "skipped", '{"monitor": {"name": "bulk-victim"}}', {}),
        ("308", a, "processed", '{"monitor": {"name": "single-victim"}}', dict(action="create")),
    ]
    for n, (suffix, cfg, status, payload, extra) in enumerate(rows):
        db.session.add(WebhookLog(id=f"00000000-0000-4000-8000-000000000{suffix}", config_id=cfg, request_id=f"hist-req-{suffix}",
                                  payload=payload, status=status, received_at=now - timedelta(hours=1),
                                  created_at=now - timedelta(minutes=10 + n), **extra))
    db.session.flush()
    for k in (1, 2):
        db.session.add(WebhookRetryAttempt(id=f"00000000-0000-4000-8000-00000000031{k}", log_id="00000000-0000-4000-8000-000000000301",
                                           attempt_number=k, scheduled_at=now - timedelta(minutes=50 - k),
                                           started_at=now - timedelta(minutes=49 - k), retry_interval_seconds=2.5 * k,
                                           status="failed", error_message=f"attempt {k} failed"))
    operator = User.query.filter_by(username="operator").one()
    db.session.add(SavedHistorySearch(id="00000000-0000-4000-8000-000000000391", user_id=operator.id, name="Failed alpha",
                                      filters=json.dumps({"status": "failed", "endpoint_id": a})))
    for n, action in enumerate(["create", "update", "delete", "rotate_token"]):
        db.session.add(AuditLog(config_id=a if n % 2 == 0 else None, action=action, user="admin" if n else None,
                                details=f"fixture audit {n} <b>", created_at=now - timedelta(days=1, minutes=n)))
    db.session.commit()


# Dashboard fixture (cases/dashboard.py): a pinned, stale, unhealthy endpoint with tags and
# multi-day logs, a draft and an archived endpoint. Times stay clear of rounding boundaries.
CHARLIE = "cfg-charlie-000000000000000000000000000000000000000000000000003"
ANNOTATED_LOG = "00000000-0000-4000-8000-000000000101"


def seed_dashboard(db, now: datetime) -> None:
    from hookwise.models import EndpointTag, WebhookConfig, WebhookLog

    charlie = WebhookConfig(id=CHARLIE, name="Charlie heartbeat", bearer_token="charlie-bearer-token-0003",
                            bearer_token_last4="0003", board="Ops Board", customer_id_default="Globex",
                            is_pinned=True, display_order=0, timeout_alerts_enabled=True, timeout_hours=2,
                            last_seen_at=now - timedelta(hours=5), last_rotated_at=now - timedelta(days=9, hours=23),
                            last_stale_alert_at=now - timedelta(hours=1), config_health_status="WARNING",
                            config_health_message="Token expires soon", last_ip="198.51.100.4",
                            stale_checked_at=now - timedelta(minutes=30), stale_check_result="create_failed",
                            stale_check_error="ConnectWise unreachable")
    prod = EndpointTag.query.filter_by(name="prod").first() or EndpointTag(id="tag-prod-0001", name="prod")
    charlie.tags = [prod, EndpointTag(id="tag-uptime-0002", name="uptime")]
    delta = WebhookConfig(id="cfg-delta-draft-0000000000000000000000000000000000000000000004", name="Delta draft",
                          bearer_token="delta-bearer-token-0004", is_draft=True, display_order=3)
    echo = WebhookConfig(id="cfg-echo-archived-00000000000000000000000000000000000000000005", name="Echo archived",
                         bearer_token="echo-bearer-token-0005", display_order=4, archived_at=now - timedelta(days=2))
    db.session.add_all([charlie, delta, echo])
    db.session.flush()
    logs = [  # (id, created_at offset, status, action, ticket, processing_time, error, payload)
        (None, timedelta(days=2, hours=1), "processed", "close", 2001, 0.25, None, {"heartbeat": {"status": 1}}),
        (None, timedelta(minutes=50), "skipped", None, None, 0.1, "duplicate alert", {"heartbeat": {"status": 0}}),
        (ANNOTATED_LOG, timedelta(minutes=40), "processed", "update", 2002, 1.5, None,
         {"token": "abc", "nested": {"password": "x", "ok": 1, "list": [{"api_key": "k"}]}, "monitor": "db-1"}),
    ]
    for i, (log_id, ago, status, action, ticket, ptime, error, payload) in enumerate(logs):
        db.session.add(WebhookLog(id=log_id or f"00000000-0000-4000-8000-0000000002{i:02d}", config_id=CHARLIE,
                                  request_id=f"req-c{i:03d}", payload=json.dumps(payload), status=status,
                                  action=action, ticket_id=ticket, processing_time=ptime, error_message=error,
                                  source_ip="198.51.100.4", received_at=now - ago, created_at=now - ago))
    db.session.commit()
    # Redis-backed Prometheus counters for /metrics (one label value needs escaping).
    from hookwise.metrics import log_psa_task, log_webhook_processed

    for _ in range(3):
        log_webhook_processed(CHARLIE, "processed")
    log_webhook_processed('cfg "quoted" \\ name', "failed")
    log_psa_task("close", "success")


UNDO_TOKEN = "harness-undo-token-0001"


def seed_settings_and_tenantmap(db) -> None:
    """Settings/backup/tenantmap fixture rows (all on Bravo, so ingest cases on Alpha are unaffected)."""
    from hookwise.models import CustomerWebhook, EndpointTag, GlobalMapping, User, UserPreference, WebhookConfig

    bravo = db.session.get(WebhookConfig, CONFIG_IDS[1])
    bravo.tags = [EndpointTag(id="tag-backups-0001", name="backups")]
    db.session.add_all([
        GlobalMapping(id="map-contoso-0001", mapping_group_id="map-contoso-0001", tenant_value="contoso.com",
                      company_id="CONTOSO", description="Contoso tenant"),
        GlobalMapping(id="map-contoso-0002", mapping_group_id="map-contoso-0001", tenant_value="contoso.onmicrosoft.com",
                      company_id="CONTOSO", description="Contoso tenant"),
        # A row from before mapping groups existed: no group id, not normalised.
        GlobalMapping(id="map-legacy-0001", mapping_group_id=None, tenant_value="Fabrikam.Example",
                      company_id="FABRIKAM", description=None),
        CustomerWebhook(id="cwh-bravo-0001", name="Bravo forward", config_id=CONFIG_IDS[1], company_id="ACME",
                        target_url="https://hooks.example.com/hookwise", score_path="$.score", minimum_score=5.0,
                        bearer_token="cwh-bearer-0001"),
    ])
    admin = User.query.filter_by(username="admin").first()
    db.session.add(UserPreference(id="pref-admin-0001", user_id=admin.id, dashboard_layout='["kpis","activity"]',
                                  hidden_kpis="[]", timezone="Europe/Vienna"))
    db.session.commit()


def add_undo_identity(cookies: dict) -> None:
    """An admin browser whose session points at a pending TenantMap undo snapshot (the token the
    delete response would set cannot reach a later fixed request)."""
    import redis

    sys.path.insert(0, str(ROOT))
    from hookwise import create_app

    app = create_app()
    serializer = app.session_interface.get_signing_serializer(app)
    data = serializer.loads(cookies["admin"]["cookie"].split("=", 1)[1])
    data["tenantmap_undo_token"] = UNDO_TOKEN
    data["tenantmap_undo_expires_at"] = 4102444800.0
    cookies["admin_undo"] = {"cookie": f"session={serializer.dumps(data)}", "csrf": cookies["admin"]["csrf"]}
    payload = {"version": 1, "owner_id": f"user:{data['user_id']}", "original_mapping_id": "map-northwind-0001",
               "tenant_values": ["northwind.example", "northwind.onmicrosoft.com"], "company_id": "NORTHWIND",
               "description": "Restored by undo"}
    redis.Redis(host=os.environ["REDIS_HOST"]).set(f"hookwise:tenantmap:undo:{UNDO_TOKEN}",
                                                   json.dumps(payload, separators=(",", ":")))


def seed_user_targets(db) -> None:
    """Accounts and roles the user-management cases (400-499) change or delete, with fixed ids."""
    from werkzeug.security import generate_password_hash

    from hookwise.models import RbacRole, RbacRolePermission, RbacUserRole, User

    def uid(n: int) -> str:
        return f"40000000-0000-4000-8000-{n:012d}"

    pw = generate_password_hash("harness-target-pass")
    db.session.add_all([
        User(id=uid(1), username="u-local", password_hash=pw, role="viewer", otp_secret="JBSWY3DPEHPK3PXP", is_2fa_enabled=True),
        User(id=uid(2), username="u-entra", password_hash=pw, role="viewer", auth_source="entra", upn="u-entra@example.test",
             entra_tid="tenant-0001", entra_oid="oid-0002", entra_role="viewer"),
        User(id=uid(3), username="u-disable", password_hash=pw, role="viewer"),
        User(id=uid(4), username="u-delete", password_hash=pw, role="viewer"),
        User(id=uid(5), username="u-nomfa", password_hash=pw, role="viewer"),
        RbacRole(id=uid(101), key="r-edit", name="Editable", description="Changed by 478", is_builtin=False),
        RbacRole(id=uid(102), key="r-held", name="Held", is_builtin=False),
        RbacRole(id=uid(103), key="r-mgr", name="Manager", is_builtin=False),
    ])
    db.session.flush()
    admin = User.query.filter_by(username="admin").one()
    builtin_admin = RbacRole.query.filter_by(key="admin").one()
    db.session.add_all([
        # An explicit assignment, so the sign-in backfill does not skip admin's built-in role.
        RbacUserRole(user_id=admin.id, role_id=builtin_admin.id, granted_by="seed"),
        RbacRolePermission(role_id=uid(101), permission="dashboard:read"),
        RbacRolePermission(role_id=uid(102), permission="dashboard:read"),
        RbacRolePermission(role_id=uid(103), permission="user:manage"),
        RbacUserRole(user_id=uid(1), role_id=uid(102), granted_by="seed"),
        RbacUserRole(user_id=admin.id, role_id=uid(103), granted_by="seed"),
    ])
    db.session.commit()


def forwarding_cookie(cookie: dict) -> dict:
    """The admin cookie plus a test-send token for FWD_IDS[0] (the token a GET would have issued)."""
    sys.path.insert(0, str(ROOT))
    from hookwise import create_app

    app = create_app()
    serializer = app.session_interface.get_signing_serializer(app)
    data = serializer.loads(cookie["cookie"].removeprefix("session="))
    data["forwarding_test_tokens"] = {FWD_IDS[0]: {"value": FWD_TEST_TOKEN, "generation": 1, "status_path": ""}}
    data["forwarding_test_batches"] = {FWD_IDS[0]: [FWD_TEST_TOKEN]}
    return {"cookie": "session=" + serializer.dumps(data), "csrf": cookie["csrf"]}


def login_all() -> dict:
    proc = subprocess.Popen(["sh", str(HERE / "run-original.sh")], cwd=ROOT, env={**os.environ, "PORT": str(PORT)})
    base = f"http://127.0.0.1:{PORT}"
    try:
        for _ in range(120):
            try:
                if requests.get(base + "/health", timeout=1).ok:
                    break
            except requests.RequestException:
                time.sleep(0.5)
        else:
            raise SystemExit("original app did not start")
        cookies = {}
        # An anonymous browser that has opened the sign-in page: its session holds only a CSRF token.
        anon = requests.Session()
        anon.headers["User-Agent"] = "hookwise-harness/1"
        page = anon.get(base + "/login")
        token = re.search(r'name="csrf_token" value="([^"]+)"', page.text).group(1)
        cookies["anon"] = {"cookie": f"session={anon.cookies['session']}", "csrf": token}
        for name, (password, _) in USERS.items():
            s = requests.Session()
            s.headers["User-Agent"] = "hookwise-harness/1"
            page = s.get(base + "/login")
            token = re.search(r'name="csrf_token" value="([^"]+)"', page.text).group(1)
            r = s.post(base + "/login", data={"username": name, "password": password, "csrf_token": token}, allow_redirects=False)
            assert r.status_code == 302 and r.headers["Location"].endswith("/"), (name, r.status_code, r.text[:300])
            home = s.get(base + "/settings/account")
            csrf = re.search(r'<meta name="csrf-token" content="([^"]+)"', home.text).group(1)
            cookies[name] = {"cookie": f"session={s.cookies['session']}", "csrf": csrf}
        return cookies
    finally:
        proc.terminate()
        proc.wait(timeout=30)


def backdate_sessions() -> None:
    """Move every session's last_seen_at an hour back, so the 60 s refresh runs on every replay alike."""
    import redis

    r = redis.Redis(host=os.environ["REDIS_HOST"])
    old = (datetime.now(timezone.utc) - timedelta(hours=1)).isoformat()
    for key in r.scan_iter("hookwise:user-session:*"):
        record = json.loads(r.get(key))
        record["last_seen_at"] = old
        r.set(key, json.dumps(record, separators=(",", ":")), keepttl=True)


def main() -> None:
    migrate_and_seed()
    cookies = login_all()
    cookies["admin_fwd"] = forwarding_cookie(cookies["admin"])
    backdate_sessions()
    add_undo_identity(cookies)
    (HERE / "cookies.json").write_text(json.dumps(cookies, indent=1), encoding="utf-8")
    with open(HERE / "seed.sql", "w", encoding="utf-8") as fh:
        dump = subprocess.run(["pg_dump", "--no-owner", "--no-privileges"], check=True, capture_output=True, text=True).stdout
        # The toolbox pg_dump is newer than the Postgres 16 server; drop settings 16 does not know.
        fh.write("\n".join(l for l in dump.splitlines() if not l.startswith("SET transaction_timeout")) + "\n")
    with open(HERE / "redis-seed.json", "w", encoding="utf-8") as fh:
        sh("python3", "-I", str(HERE / "redis_state.py"), "dump", "--json", stdout=fh)
    print("fixture ready:", ", ".join(cookies))


if __name__ == "__main__":
    main()
