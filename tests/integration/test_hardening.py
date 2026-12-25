"""Protections that only show in the real stack: parallel alerts, the app's database role, Redis persistence.

Runs only when the integration stack is up and HOOKWISE_IT_BASE_URL points at it;
see tests/integration/README.md.
"""

import json
import secrets
import subprocess
import time
import urllib.error
import urllib.request
from concurrent.futures import ThreadPoolExecutor
from typing import Any

import pytest

from .stack import BASE_URL, compose, literal, requires_stack, sql
from .test_stack import _create_endpoint

pytestmark = requires_stack


PLAIN = {"status": "down", "monitor": {"name": "it-parallel"}, "msg": "parallel"}
DEFENDER = {
    "status": "down",
    "Tenant": "it.example",
    "TaskInfo": {"Command": "Get-CIPPAlertDefenderIncidents"},
    "Results": [{"IncidentId": "4711", "AlertId": "a-1", "Title": "parallel"}],
}


def _post(endpoint_id: str, token: str, payload: dict[str, Any]) -> int:
    """Send one alert and return the HTTP status."""
    request = urllib.request.Request(
        f"{BASE_URL}/w/{endpoint_id}",
        data=json.dumps(payload).encode(),
        headers={"Authorization": f"Bearer {token}", "Content-Type": "application/json"},
        method="POST",
    )
    try:
        with urllib.request.urlopen(request, timeout=30) as response:
            return int(response.status)
    except urllib.error.HTTPError as error:
        return error.code


@pytest.mark.parametrize("payload", [PLAIN, DEFENDER], ids=["plain", "defender"])
def test_parallel_alerts_create_one_ticket(payload: dict[str, Any]) -> None:
    """Equal alerts arriving together share one ticket, and the outbox keeps no copy of them."""
    name, token = f"IT parallel {secrets.token_hex(4)}", secrets.token_urlsafe(32)
    endpoint_id = _create_endpoint(name, "ACME", token)
    with ThreadPoolExecutor(8) as pool:
        assert list(pool.map(lambda _: _post(endpoint_id, token, payload), range(8))) == [202] * 8

    deadline = time.monotonic() + 90
    while True:
        logs = sql(
            "SELECT json_agg(json_build_object('status', l.status, 'action', l.action, 'arguments', o.arguments)) "
            "FROM webhook_log l LEFT JOIN delivery_outbox o ON o.log_id = l.id "
            f"WHERE l.config_id = {literal(endpoint_id)};"
        )
        if all(log["status"] in {"processed", "skipped"} for log in logs):
            break
        assert time.monotonic() < deadline, logs
        time.sleep(1)
    # A Defender alert that starts after the first one is done has nothing new to tell and is skipped.
    done = [log["action"] for log in logs if log["status"] == "processed"]
    assert done.count("create") == 1 and set(done) <= {"create", "update"}, logs
    assert len(done) == 8 or payload is DEFENDER, logs
    assert {log["arguments"] for log in logs} == {"{}"}, logs


def test_unknown_endpoints_share_one_budget() -> None:
    """Random ids run into the address's limit; a real endpoint of the same address does not."""
    name, token = f"IT budget {secrets.token_hex(4)}", secrets.token_urlsafe(32)
    endpoint_id = _create_endpoint(name, "ACME", token)
    with ThreadPoolExecutor(8) as pool:
        # More than two minutes' budget, so a minute that ends in between does not matter.
        answers = list(pool.map(lambda _: _post(secrets.token_urlsafe(48), token, PLAIN), range(130)))
    assert set(answers) == {404, 429}, answers
    assert _post(endpoint_id, token, PLAIN) == 202


def test_the_app_is_no_database_superuser() -> None:
    """Web, worker and beat are connected, all as the restricted role."""
    users = sql(
        "SELECT json_agg(DISTINCT usename) FROM pg_stat_activity "
        "WHERE datname = 'hookwise' AND backend_type = 'client backend' AND pid <> pg_backend_pid();"
    )
    assert users == ["hookwise_app"]
    rights = "SELECT to_json(rolsuper OR rolcreaterole OR rolcreatedb) FROM pg_roles WHERE rolname = 'hookwise_app';"
    assert sql(rights) is False


def test_a_redis_volume_with_only_a_snapshot_keeps_its_data() -> None:
    """The Compose start command converts an old volume, and a later crash loses nothing."""
    service = json.loads(compose("config", "--format", "json"))["services"]["redis"]
    # `config` prints a literal "$" as "$$".
    command = [part.replace("$$", "$") for part in service["command"]]
    name = f"hookwise-it-redis-{secrets.token_hex(4)}"

    def docker(*args: str) -> str:
        return subprocess.run(["docker", *args], capture_output=True, text=True, check=True, timeout=60).stdout.strip()

    def cli(*args: str) -> str:
        script = 'redis-cli -a "$REDIS_PASSWORD" --no-auth-warning "$@"'
        return docker("exec", name, "sh", "-c", script, "redis-cli", *args)

    def wait() -> None:
        deadline = time.monotonic() + 60
        while True:
            try:
                if cli("PING") == "PONG":
                    return
            except subprocess.CalledProcessError:
                pass
            assert time.monotonic() < deadline, docker("logs", name)
            time.sleep(0.5)

    def start(*cmd: str) -> None:
        docker("run", "-d", "--name", name, "-v", f"{name}:/data", "-e", "REDIS_PASSWORD=it", service["image"], *cmd)
        wait()

    try:
        # The start command of the releases before the append-only file.
        start("sh", "-c", "redis-server --requirepass $REDIS_PASSWORD")
        cli("SET", "from-snapshot", "1")
        cli("SAVE")
        docker("rm", "-f", name)

        start(*command)
        assert cli("GET", "from-snapshot") == "1"
        cli("SET", "after-conversion", "2")
        docker("kill", name)
        docker("start", name)
        wait()
        assert [cli("GET", "from-snapshot"), cli("GET", "after-conversion")] == ["1", "2"]
    finally:
        subprocess.run(["docker", "rm", "-f", name], capture_output=True, check=False)
        subprocess.run(["docker", "volume", "rm", name], capture_output=True, check=False)
