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
HISTORY_CONFIG = "cfg-charlie-000000000000000000000000000000000000000000000000003"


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
        seed_history(db, now)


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
