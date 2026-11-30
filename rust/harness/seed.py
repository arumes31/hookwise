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
        seed_forwarding(db, now)


FWD_IDS = [f"00000000-0000-4000-8000-0000000006{i:02d}" for i in range(1, 5)]
FWD_TEST_TOKEN = "0123456789abcdef0123456789abcdef"


def seed_forwarding(db, now) -> None:
    """Forwarding connectors and deliveries (cases/forwarding.py)."""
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
