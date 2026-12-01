"""Shared access to the running integration stack.

Only the stack's public contract is used: the HTTP routes, the Postgres schema,
the Redis keys and the job queue. Nothing here imports the application, so the
same tests run against any implementation of HookWise.
"""

import hashlib
import http.cookiejar
import json
import os
import re
import secrets
import subprocess
import time
import urllib.error
import urllib.parse
import urllib.request
import uuid
from pathlib import Path
from typing import Any

import pytest

BASE_URL = os.environ.get("HOOKWISE_IT_BASE_URL", "").rstrip("/")
ROOT = Path(__file__).resolve().parents[2]
COMPOSE = [
    "docker",
    "compose",
    "-f",
    str(ROOT / "docker-compose.yml"),
    "-f",
    str(ROOT / "tests" / "integration" / "docker-compose.integration.yml"),
]
# Redis key both implementations store the last stale-check summary under.
LAST_RUN_KEY = "hookwise_timeout_check_last_run"

requires_stack = pytest.mark.skipif(not BASE_URL, reason="integration stack not configured (HOOKWISE_IT_BASE_URL)")


def compose(*args: str, stdin: str | None = None) -> str:
    """Run a docker compose command against the stack and return its stdout."""
    result = subprocess.run(
        [*COMPOSE, *args], input=stdin, capture_output=True, text=True, cwd=ROOT, check=False, timeout=180
    )
    assert result.returncode == 0, f"docker compose {' '.join(args)} failed:\n{result.stdout}\n{result.stderr}"
    return result.stdout


def sql(statement: str) -> Any:
    """Run SQL in the postgres service; a final SELECT's single value is returned JSON-decoded."""
    out = compose(
        "exec",
        "-T",
        "postgres",
        "psql",
        "-U",
        "hookwise",
        "-d",
        "hookwise",
        "-v",
        "ON_ERROR_STOP=1",
        "-q",
        "-At",
        stdin=statement,
    ).strip()
    last = out.splitlines()[-1] if out else ""
    return json.loads(last) if last else None


def literal(value: Any) -> str:
    """Quote a Python value as an SQL literal."""
    if value is None:
        return "NULL"
    if isinstance(value, bool):
        return "true" if value else "false"
    if isinstance(value, int):
        return str(value)
    return "'" + str(value).replace("'", "''") + "'"


def redis(*args: str, stdin: str | None = None) -> str:
    """Run redis-cli in the redis service (with -x the last argument is read from stdin)."""
    script = 'redis-cli -a "$REDIS_PASSWORD" --no-auth-warning "$@"'
    return compose("exec", "-T", "redis", "sh", "-c", script, "redis-cli", *args, stdin=stdin).strip()


def password_hash(password: str) -> str:
    """A Werkzeug-format scrypt hash, the format the app writes for local users."""
    salt = secrets.token_hex(8)
    digest = hashlib.scrypt(password.encode(), salt=salt.encode(), n=32768, r=8, p=1, maxmem=132 * 32768 * 8, dklen=64)
    return f"scrypt:32768:8:1${salt}${digest.hex()}"


def seed_local_users(password: str, roles: tuple[str, ...]) -> dict[str, str]:
    """Create or reset local accounts it-<role> with the given password; returns role -> username."""
    hashed = password_hash(password)
    for role in roles:
        sql(
            f"""
INSERT INTO "user" (id, username, password_hash, role, auth_source, is_active, is_2fa_enabled, created_at)
VALUES ({literal(str(uuid.uuid4()))}, {literal("it-" + role)}, {literal(hashed)}, {literal(role)}, 'local', true, false,
        now() AT TIME ZONE 'utc')
ON CONFLICT (username) DO UPDATE SET password_hash = EXCLUDED.password_hash, role = EXCLUDED.role,
    auth_source = 'local', is_active = true, is_2fa_enabled = false, otp_secret = NULL;
"""
        )
    return {role: f"it-{role}" for role in roles}


def task_backend() -> str:
    """'celery' or 'rust': HOOKWISE_IT_TASK_BACKEND, else whichever the worker image provides."""
    backend = os.environ.get("HOOKWISE_IT_TASK_BACKEND", "auto")
    if backend == "auto":
        probe = subprocess.run(
            [*COMPOSE, "exec", "-T", "hookwise-worker", "sh", "-c", "command -v celery"],
            capture_output=True,
            text=True,
            cwd=ROOT,
            check=False,
            timeout=60,
        )
        backend = "celery" if probe.returncode == 0 else "rust"
    assert backend in {"celery", "rust"}, f"unknown HOOKWISE_IT_TASK_BACKEND {backend!r}"
    return backend


def run_periodic_task(task: str) -> None:
    """Queue a periodic task to run now, through the stack's own job queue."""
    if task_backend() == "celery":
        compose("exec", "-T", "hookwise-worker", "celery", "-A", "worker.celery", "call", task)
    else:
        job = {"id": str(uuid.uuid4()), "task": task, "args": [], "kwargs": {}, "retries": 0}
        redis("-x", "LPUSH", "hookwise:jobs", stdin=json.dumps(job))


def run_timeout_check(timeout: float = 120) -> dict[str, Any]:
    """Run the stale-endpoint check now and return the run summary it stores in Redis."""
    previous = redis("GET", LAST_RUN_KEY)
    previous_run = json.loads(previous).get("run_id") if previous else None
    run_periodic_task("hookwise.check_webhook_timeouts")
    deadline = time.monotonic() + timeout
    while True:
        raw = redis("GET", LAST_RUN_KEY)
        summary = json.loads(raw) if raw else {}
        if summary.get("run_id") not in {None, previous_run}:
            return summary
        assert time.monotonic() < deadline, f"no new timeout check summary within {timeout}s: {summary}"
        time.sleep(1)


# The session cookie is marked Secure; browsers still send it to http://localhost, urllib only if told to.
SECURE_OVER_HTTP = http.cookiejar.DefaultCookiePolicy(secure_protocols=("https", "wss", "http"))


def http_session(username: str, password: str) -> urllib.request.OpenerDirector:
    """Sign in through the login form (with its CSRF token) and return a cookie-carrying opener."""
    opener = urllib.request.build_opener(urllib.request.HTTPCookieProcessor(http.cookiejar.CookieJar(SECURE_OVER_HTTP)))
    with opener.open(f"{BASE_URL}/login", timeout=10) as response:
        page = response.read().decode()
    token = re.search(r'name="csrf_token" value="([^"]+)"', page)
    assert token, "login form has no csrf_token"
    form = urllib.parse.urlencode({"csrf_token": token.group(1), "username": username, "password": password})
    deadline = time.monotonic() + 90
    while True:
        try:
            with opener.open(f"{BASE_URL}/login", data=form.encode(), timeout=10) as response:
                assert urllib.parse.urlparse(response.url).path == "/", f"login as {username} failed: {response.url}"
            return opener
        except urllib.error.HTTPError as error:
            # Logins are limited to 5 per minute; the browser tests may have used them up.
            if error.code != 429 or time.monotonic() > deadline:
                raise
            time.sleep(5)
