"""Stale-endpoint alerting across the real stack: ingress, broker, worker, beat, Postgres.

Runs only when the integration stack is up and HOOKWISE_IT_BASE_URL points at it;
see tests/integration/README.md.
"""

import json
import secrets
import subprocess
import time
import urllib.request
from typing import Any

from cryptography.fernet import Fernet

from .stack import (
    BASE_URL,
    COMPOSE,
    ROOT,
    compose,
    http_session,
    literal,
    requires_stack,
    run_timeout_check,
    seed_local_users,
    sql,
)

pytestmark = requires_stack

ADMIN_PASSWORD = "Integration-Only-Stack-2026"


def _endpoint_state(name: str) -> Any:
    """Stale check state, history entries and audit actions of an endpoint."""
    return sql(
        f"""
SELECT json_build_object(
  'result', c.stale_check_result, 'error', c.stale_check_error, 'ticket', c.timeout_ticket_id,
  'logs', COALESCE((SELECT json_agg(json_build_object('status', l.status, 'action', l.action,
            'source_ip', l.source_ip, 'error_type', l.error_type, 'ticket_id', l.ticket_id)
            ORDER BY l.created_at DESC) FROM webhook_log l WHERE l.config_id = c.id), '[]'::json),
  'audits', COALESCE((SELECT json_agg(a.action) FROM audit_log a WHERE a.config_id = c.id), '[]'::json))
FROM webhook_config c WHERE c.name = {literal(name)};
"""
    )


def _create_endpoint(name: str, company: str, token: str) -> str:
    """Insert a stale-alerting endpoint as the app's model would store it; returns its id."""
    endpoint_id = secrets.token_urlsafe(48)
    # The app stores bearer tokens Fernet-encrypted with its ENCRYPTION_KEY. Read the key from the
    # stack itself: the unit-test conftest overrides this process's environment.
    key = compose("exec", "-T", "hookwise-proxy", "printenv", "ENCRYPTION_KEY").strip()
    encrypted = Fernet(key.encode()).encrypt(token.encode()).decode()
    sql(
        f"""
INSERT INTO webhook_config (id, name, bearer_token, bearer_token_last4, customer_id_default, board, status,
    trigger_field, open_value, close_value, created_at, display_order, config_health_status,
    global_routing_enabled, timeout_alerts_enabled, timeout_hours, retry_enabled)
VALUES ({literal(endpoint_id)}, {literal(name)}, {literal(encrypted)}, {literal(token[-4:])}, {literal(company)},
    'Monitoring', 'New', 'status', 'down', 'up', now() AT TIME ZONE 'utc', 0, 'OK', false, true, 1, false);
"""
    )
    return endpoint_id


def test_stale_alert_outcomes_are_recorded_across_the_stack() -> None:
    """A rejected and an accepted stale ticket both leave a visible trace wherever an operator looks."""
    rejected, accepted = "IT stale rejected", "IT stale accepted"
    names = f"{literal(rejected)}, {literal(accepted)}"
    sql(
        f"DELETE FROM audit_log WHERE config_id IN (SELECT id FROM webhook_config WHERE name IN ({names}));"
        f"DELETE FROM webhook_config WHERE name IN ({names});"
    )
    token = secrets.token_urlsafe(32)
    ids = {
        name: _create_endpoint(name, company, token) for name, company in ((rejected, "UNKNOWN-CO"), (accepted, "ACME"))
    }

    # A real heartbeat through ingress, the outbox and the worker.
    request = urllib.request.Request(
        f"{BASE_URL}/w/{ids[accepted]}",
        data=json.dumps({"status": "up"}).encode(),
        headers={"Authorization": f"Bearer {token}", "Content-Type": "application/json"},
        method="POST",
    )
    with urllib.request.urlopen(request, timeout=10) as response:
        assert response.status == 202
    deadline = time.monotonic() + 60
    while True:
        state = _endpoint_state(accepted)
        if state["logs"] and state["logs"][0]["status"] in {"processed", "skipped"}:
            break
        assert time.monotonic() < deadline, f"heartbeat was not processed: {state}"
        time.sleep(2)

    # Pretend an hour has passed, then run the check through the job queue.
    sql(
        "UPDATE webhook_config SET last_seen_at = (now() AT TIME ZONE 'utc') - interval '61 minutes' "
        f"WHERE name IN ({names});"
    )
    summary = run_timeout_check()
    assert summary["status"] == "partial_failed", summary
    assert [failure["name"] for failure in summary["failures"]] == [rejected], summary

    refused = _endpoint_state(rejected)
    assert refused["result"] == "create_failed"
    assert "UNKNOWN-CO" in (refused["error"] or "")
    assert refused["ticket"] is None
    assert {"status": "failed", "action": "create", "source_ip": "system"}.items() <= refused["logs"][0].items()
    assert refused["logs"][0]["error_type"] == "TicketCreationRejected"
    assert "timeout_error" in refused["audits"]

    created = _endpoint_state(accepted)
    assert created["result"] == "alert_created"
    assert created["ticket"] is not None
    assert any(log["action"] == "create" and log["ticket_id"] == created["ticket"] for log in created["logs"])

    sent = json.loads(
        compose(
            "exec",
            "-T",
            "cw-mock",
            "python",
            "-c",
            "import urllib.request; print(urllib.request.urlopen('http://localhost:8080/__requests').read().decode())",
        )
    )
    creates = {
        (entry["body"]["company"]["identifier"], entry["status"])
        for entry in sent
        if entry["method"] == "POST" and entry["path"].endswith("/service/tickets")
    }
    assert {("UNKNOWN-CO", 400), ("ACME", 201)} <= creates

    # The console's service health reads the same run summary.
    admin = seed_local_users(ADMIN_PASSWORD, ("admin",))["admin"]
    with http_session(admin, ADMIN_PASSWORD).open(f"{BASE_URL}/health/services", timeout=10) as response:
        health = json.loads(response.read())
    assert health["stale_monitor_detail"]["state"] == "partial_failed", health
    assert health["stale_monitor"] == "warning", health


def test_scheduler_and_worker_report_healthy() -> None:
    """Beat's and the worker's container healthchecks both report healthy."""
    result = subprocess.run(
        [*COMPOSE, "ps", "--format", "json", "hookwise-beat", "hookwise-worker"],
        capture_output=True,
        text=True,
        cwd=ROOT,
        check=True,
    )
    services = [json.loads(line) for line in result.stdout.splitlines() if line.strip()]
    health = {service["Service"]: service.get("Health") for service in services}
    assert health == {"hookwise-beat": "healthy", "hookwise-worker": "healthy"}
