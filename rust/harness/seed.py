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
        seed_user_targets(db)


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
