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
ENDPOINT_IDS = {name: f"cfg-{name}-".ljust(63, "0") + str(n) for n, name in [(3, "charlie"), (4, "delta"), (5, "echo")]}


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
        charlie = WebhookConfig(id=ENDPOINT_IDS["charlie"], name="Charlie edit", bearer_token="charlie-bearer-token-0003",
                                bearer_token_last4="0003", customer_id_default="ACME", board="Service Board", status="New",
                                priority="Priority 2", hmac_secret="charlie-hmac-secret", display_order=3,
                                json_mapping=json.dumps({"summary": "$.title"}), maintenance_windows="[]",
                                ai_prompt_template="Explain <it> & fix", tags=[EndpointTag(name="prod"), EndpointTag(name="db")])
        delta = WebhookConfig(id=ENDPOINT_IDS["delta"], name="Delta archived", bearer_token="delta-bearer-token-0004",
                              is_enabled=False, display_order=4, archived_at=now - timedelta(days=1))
        echo = WebhookConfig(id=ENDPOINT_IDS["echo"], name="Echo rotate", bearer_token="echo-bearer-token-0005", display_order=5)
        db.session.add_all([charlie, delta, echo])
        db.session.flush()
        db.session.add(CustomerWebhook(name="Charlie SOC", config_id=ENDPOINT_IDS["charlie"], company_id="ACME",
                                       target_url="https://soc.example.com/hook", score_path="$.score", minimum_score=5.0,
                                       severity_path="$.severity"))
        for i, (status, action) in enumerate([("processed", "create"), ("failed", None), ("dlq", None)]):
            db.session.add(WebhookLog(config_id=CONFIG_IDS[0], request_id=f"req-{i:04d}",
                                      payload=json.dumps({"heartbeat": {"status": i % 2}, "monitor": {"name": f"web-{i}"}, "msg": "Ünïcødé ✓"}),
                                      headers=json.dumps({"Content-Type": "application/json"}),
                                      status=status, action=action, ticket_id=1000 + i if action else None,
                                      source_ip="203.0.113.7", received_at=now - timedelta(hours=i + 1)))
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
