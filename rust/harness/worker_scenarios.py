"""Worker-check scenarios: a fixture overlay on the seeded database and one task call each.

`python3 worker_scenarios.py list` prints the scenario names; `setup <name>` applies the overlay;
`call <name>` prints the task call as JSON: {"task", "args", "kwargs", "retries"}; `env <name>`
the extra environment (K=V ...); `expect <name>` the required (or "!"-prefixed forbidden) dump text.
"""

import json
import os
import sys
from datetime import datetime, timedelta, timezone

import psycopg2
import redis as redis_lib

A = "cfg-alpha-0000000000000000000000000000000000000000000000000001"
B = "cfg-bravo-0000000000000000000000000000000000000000000000000002"
LOG = "11111111-2222-3333-4444-"  # + 12 digits per scenario


def log_id(n: int) -> str:
    return f"{LOG}{n:012d}"


def payload(name: str, status: int, **extra: object) -> dict:
    return {"heartbeat": {"status": status}, "monitor": {"name": name}, "msg": f"{name} changed", **extra}


def pw(n: int, config: str, data: dict, retries: int = 0) -> dict:
    return {
        "task": "hookwise.process_webhook",
        "args": [config, data, f"req-w{n}"],
        "kwargs": {"source_ip": "203.0.113.9", "log_id": log_id(n)},
        "retries": retries,
        "log": (n, config, data),
    }


SCENARIOS = {
    "pw-create": pw(1, A, payload("web-9", 0, x={"token": "s3cr3t"})),
    "pw-update": pw(2, A, payload("web-upd", 0)),
    "pw-close": pw(3, A, payload("web-upd", 1)),
    "pw-maintenance": pw(4, A, payload("web-m", 0)),
    "pw-paused": pw(5, B, payload("web-p", 0)),
    "pw-routing": pw(6, B, payload("db-prod-1", 0)),
    "pw-fail-retry": pw(7, A, payload("web-fail", 0)),
    "pw-fail-dlq": pw(8, A, payload("web-fail", 0), retries=4),
    "pw-rca-resolve": pw(9, A, payload("web-rca", 0)),
    "pw-retry-cap": pw(10, A, payload("web-fail", 0), retries=5),
    "cleanup-logs": {"task": "hookwise.cleanup_logs", "args": [], "kwargs": {}, "retries": 0},
    "check-timeouts": {"task": "hookwise.check_webhook_timeouts", "args": [], "kwargs": {}, "retries": 0},
    "verify-health": {"task": "hookwise.verify_endpoint_health", "args": [], "kwargs": {}, "retries": 0},
    "llm-rca": {"task": "hookwise.run_llm_rca", "args": [A, {"a": 1}, None], "kwargs": {}, "retries": 0},
    "fwd-dispatch-unresolvable": {"task": "hookwise.dispatch_customer_webhooks", "args": [], "kwargs": {}, "retries": 0},
    "fwd-dispatch-rejected": {"task": "hookwise.dispatch_customer_webhooks", "args": [], "kwargs": {}, "retries": 0},
    # Soft time limit (worker_stub.py answers these slowly): SoftTimeLimitExceeded in the ticket
    # POST is retried; in the RCA call it is swallowed by call_llm; the clamped soft limit
    # (9 >= 3 becomes 2) behaves the same; run_llm_rca's own limit is LLM_TIMEOUT + 15.
    "pw-soft-limit": pw(11, A, payload("cw-slow-1", 0)),
    "pw-soft-clamp": pw(12, A, payload("cw-slow-2", 0)),
    "pw-soft-rca": pw(13, A, payload("llm-slow-1", 0)),
    "llm-soft-limit": {"task": "hookwise.run_llm_rca", "args": [A, {"a": "llm-trickle"}, None], "kwargs": {}, "retries": 0},
}

# Extra environment per scenario (both sides), and text the dump must (or, with "!", must not)
# contain, so a PASS means the limit fired on both sides rather than on neither.
SOFT = {"CELERY_TASK_SOFT_TIME_LIMIT": "2", "CELERY_TASK_TIME_LIMIT": "6"}
ENV = {
    "pw-soft-limit": SOFT,
    "pw-soft-clamp": {"CELERY_TASK_SOFT_TIME_LIMIT": "9", "CELERY_TASK_TIME_LIMIT": "3"},
    "pw-soft-rca": SOFT,
    "llm-soft-limit": {"LLM_TIMEOUT": "2"},
}
EXPECT = {
    "pw-soft-limit": ["SoftTimeLimitExceeded()", "retrying"],
    "pw-soft-clamp": ["SoftTimeLimitExceeded()", "retrying"],
    "pw-soft-rca": ["/api/generate", "!/notes", "!SoftTimeLimitExceeded"],
    "llm-soft-limit": ["LLM returned no response"],
}

FWD = [f"00000000-0000-4000-8000-0000000006{i:02d}" for i in range(1, 5)]  # seed.py FWD_IDS


def fernet(text: str) -> str:
    """Connector URLs are Fernet columns (the app's ENCRYPTION_KEY)."""
    from cryptography.fernet import Fernet

    return Fernet(os.environ["ENCRYPTION_KEY"].encode()).encrypt(text.encode()).decode()


def delivery(n: int) -> str:
    return f"00000000-0000-4000-9000-{n:012d}"


def stage_deliveries(cur, now: datetime, rows: list[tuple]) -> None:
    """Replace the seeded deliveries (their example.com targets resolve publicly) with these rows:
    (n, webhook, target_index, generation, payload, attempts)."""
    cur.execute("DELETE FROM customer_webhook_delivery")
    for n, webhook, index, generation, body, attempts in rows:
        cur.execute(
            "INSERT INTO customer_webhook_delivery (id, webhook_id, event_key, payload, status, attempts, next_attempt_at, created_at, destination_generation, target_index) "
            "VALUES (%s, %s, %s, %s, 'pending', %s, %s, %s, %s, %s)",
            (delivery(n), webhook, f"wc-{n}", body, attempts, now - timedelta(minutes=n), now - timedelta(minutes=n, seconds=1), generation, index),
        )


def setup(name: str) -> None:
    sc = SCENARIOS[name]
    now = datetime.now(timezone.utc).replace(tzinfo=None)
    conn = psycopg2.connect("")
    cur = conn.cursor()
    r = redis_lib.Redis(host="redis")
    if "log" in sc:
        n, config, data = sc["log"]
        cur.execute(
            "INSERT INTO webhook_log (id, config_id, request_id, correlation_id, payload, status, source_ip, received_at, queued_at, retry_count, created_at) "
            "VALUES (%s, %s, %s, %s, %s, 'queued', '203.0.113.9', %s, %s, 0, %s)",
            (log_id(n), config, f"req-w{n}", f"req-w{n}", json.dumps(data), now, now, now),
        )
    if name == "pw-maintenance":
        cur.execute("UPDATE webhook_config SET maintenance_windows = %s WHERE id = %s", (json.dumps([{"type": "daily", "start": "00:00", "end": "23:59"}]), A))
    if name == "pw-routing":
        cur.execute("UPDATE webhook_config SET is_enabled = true, auto_link_configuration_enabled = true WHERE id = %s", (B,))
    if name == "pw-rca-resolve":
        cur.execute("UPDATE webhook_config SET ai_rca_enabled = true, timeout_ticket_id = 7100, description_template = %s WHERE id = %s", ("{{ msg }} / {$.monitor.name} / {$.x}", A))
    if name == "pw-soft-rca":
        cur.execute("UPDATE webhook_config SET ai_rca_enabled = true WHERE id = %s", (A,))
    if name == "pw-retry-cap":
        cur.execute("UPDATE webhook_config SET retry_max_attempts = 10 WHERE id = %s", (A,))
    if name == "cleanup-logs":
        r.set("hookwise_log_retention_days", "2")
        cur.execute("UPDATE webhook_log SET created_at = %s WHERE request_id = 'req-0002'", (now - timedelta(days=3),))
    if name == "check-timeouts":
        cur.execute("UPDATE webhook_config SET timeout_alerts_enabled = true, timeout_hours = 1, last_seen_at = %s WHERE id = %s", (now - timedelta(hours=3), A))
        cur.execute(
            "UPDATE webhook_config SET is_enabled = true, timeout_alerts_enabled = true, timeout_hours = 1, timeout_ticket_id = 7002, last_seen_at = %s, last_stale_alert_at = %s WHERE id = %s",
            (now - timedelta(hours=5), now - timedelta(hours=2), B),
        )
    alert = json.dumps({"event": "hookwise.customer_alert", "company_id": "ACME", "alert": {"Severity": "High"}})
    if name == "fwd-dispatch-unresolvable":
        # The target never resolves (.invalid): a retryable gaierror, or failed on the last attempt.
        # The other rows end before any network I/O: bad target index, attempts used up,
        # a stale destination generation, a stored payload that is not JSON.
        cur.execute("UPDATE customer_webhook SET target_url = %s, additional_urls = NULL WHERE id = %s", (fernet("https://hookwise-unresolvable.invalid/hook?k=1"), FWD[0]))
        stage_deliveries(cur, now, [
            (1, FWD[0], 0, 1, alert, 0), (2, FWD[0], 0, 1, alert, 4), (3, FWD[0], 5, 1, alert, 0),
            (4, FWD[0], 0, 1, alert, 5), (5, FWD[0], 0, 0, alert, 0), (6, FWD[0], 0, 1, "not json", 0),
        ])
    if name == "fwd-dispatch-rejected":
        # Non-retryable ValueErrors: a name that resolves to loopback,
        # a PagerDuty connector without a routing key; plus a disabled connector and a paused endpoint.
        # (A private literal such as https://10.0.0.5/ never gets this far: destination_urls
        # rejects it as "Ungültiges Zustellziel.", like the bad index of row 2.)
        cur.execute("UPDATE customer_webhook SET target_url = %s, additional_urls = NULL WHERE id = %s",
                    (fernet("https://localhost/hook"), FWD[0]))
        cur.execute("UPDATE customer_webhook SET pagerduty_routing_key = NULL WHERE id = %s", (FWD[2],))
        stage_deliveries(cur, now, [
            (1, FWD[0], 0, 1, alert, 0), (2, FWD[0], 1, 1, alert, 2), (3, FWD[2], 0, 3, alert, 0),
            (4, FWD[1], 0, 1, alert, 0), (5, FWD[3], 0, 1, alert, 0),
        ])
    if name == "verify-health":
        cur.execute("UPDATE webhook_config SET priority = 'Priority 9', timeout_alerts_enabled = true, customer_id_default = 'your_company_id' WHERE id = %s", (A,))
    conn.commit()
    conn.close()


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "list":
        print("\n".join(SCENARIOS))
    elif cmd == "setup":
        setup(sys.argv[2])
    elif cmd == "env":
        print(" ".join(f"{k}={v}" for k, v in ENV.get(sys.argv[2], {}).items()))
    elif cmd == "expect":
        print("\n".join(EXPECT.get(sys.argv[2], [])))
    elif cmd == "call":
        sc = {k: v for k, v in SCENARIOS[sys.argv[2]].items() if k != "log"}
        print(json.dumps(sc))
