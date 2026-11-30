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
    from hookwise.models import User, WebhookConfig, WebhookLog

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
        for i, (status, action) in enumerate([("processed", "create"), ("failed", None), ("dlq", None)]):
            db.session.add(WebhookLog(config_id=CONFIG_IDS[0], request_id=f"req-{i:04d}",
                                      payload=json.dumps({"heartbeat": {"status": i % 2}, "monitor": {"name": f"web-{i}"}, "msg": "Ünïcødé ✓"}),
                                      headers=json.dumps({"Content-Type": "application/json"}),
                                      status=status, action=action, ticket_id=1000 + i if action else None,
                                      source_ip="203.0.113.7", received_at=now - timedelta(hours=i + 1)))
        db.session.commit()
        seed_dashboard(db, now)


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
    charlie.tags = [EndpointTag(id="tag-prod-0001", name="prod"), EndpointTag(id="tag-uptime-0002", name="uptime")]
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
    backdate_sessions()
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
