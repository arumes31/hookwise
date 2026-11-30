"""Processing cases: dry-run, manual test, debug preview, LLM RCA enqueue/poll and the cached
ConnectWise lookups (800-899). ConnectWise answers come from record.sh's canned sink replies."""

A = "cfg-alpha-0000000000000000000000000000000000000000000000000001"
B = "cfg-bravo-0000000000000000000000000000000000000000000000000002"
DOWN = {"heartbeat": {"status": 0}, "monitor": {"name": "web-1 #CW-ACME2"}, "msg": "down"}
RULE_HIT = {"heartbeat": {"status": 1}, "monitor": {"name": "db-prod-1"}, "msg": "up", "x": [1, 2.5, True, None]}
DEBUG_CONFIG = {
    "trigger_field": "$.heartbeat.status", "open_value": "0, 2", "close_value": "1",
    "json_mapping": '{"summary": "$.monitor.name", "description": "$.msg", "customer_id": "$.missing", "ticket_type": "$.x"}',
    "routing_rules": '[{"path": "$.monitor.name", "regex": "WEB", "overrides": {"priority": "P1", "board": "Ops"}},'
                     ' {"path": "$.msg", "regex": "nomatch", "overrides": {"x": 1}}, {"path": "$..name", "regex": "(?<=web)-1"}]',
    "ticket_prefix": "Ping:",
}

CASES = [
    # dry run
    {"name": "800-dry-run-anon", "method": "POST", "path": f"/endpoint/dry-run/{A}", "json": DOWN},
    {"name": "801-dry-run-down", "method": "POST", "path": f"/endpoint/dry-run/{A}", "as": "operator", "json": DOWN},
    {"name": "802-dry-run-rule", "method": "POST", "path": f"/endpoint/dry-run/{B}", "as": "admin", "json": RULE_HIT},
    {"name": "803-dry-run-list-body", "method": "POST", "path": f"/endpoint/dry-run/{A}", "as": "admin", "json": [1, 2]},
    {"name": "804-dry-run-unknown", "method": "POST", "path": "/endpoint/dry-run/nope", "as": "admin", "json": DOWN},
    {"name": "805-dry-run-viewer", "method": "POST", "path": f"/endpoint/dry-run/{A}", "as": "viewer", "json": DOWN},
    {"name": "806-dry-run-generic", "method": "POST", "path": f"/endpoint/dry-run/{A}", "as": "admin",
     "json": {"title": "Disk ✓", "heartbeat": {"status": "7"}}},
    # debug preview (CSRF exempt)
    {"name": "810-debug-ok", "method": "POST", "path": "/api/debug/process", "as": "operator", "csrf": False,
     "json": {"payload": DOWN | {"x": {"a": [1, None]}}, "config": DEBUG_CONFIG}},
    {"name": "811-debug-no-payload", "method": "POST", "path": "/api/debug/process", "as": "operator", "csrf": False, "json": {"config": {}}},
    {"name": "812-debug-bad-json", "method": "POST", "path": "/api/debug/process", "as": "operator", "csrf": False,
     "body": "{nope", "headers": {"Content-Type": "application/json"}},
    {"name": "813-debug-wrong-type", "method": "POST", "path": "/api/debug/process", "as": "operator", "csrf": False,
     "body": "payload=1", "headers": {"Content-Type": "text/plain"}},
    {"name": "814-debug-list-body", "method": "POST", "path": "/api/debug/process", "as": "operator", "csrf": False, "json": [1]},
    {"name": "815-debug-bad-config", "method": "POST", "path": "/api/debug/process", "as": "admin", "csrf": False,
     "json": {"payload": {"a": 1}, "config": {"trigger_field": "$..a..b", "json_mapping": "{bad", "routing_rules": "[1]"}}},
    {"name": "816-debug-anon", "method": "POST", "path": "/api/debug/process", "csrf": False, "json": {"payload": {"a": 1}}},
    # LLM RCA enqueue and poll
    {"name": "820-dry-run-llm", "method": "POST", "path": f"/endpoint/dry-run-llm/{A}", "as": "operator", "json": DOWN},
    {"name": "821-dry-run-llm-unknown", "method": "POST", "path": "/endpoint/dry-run-llm/nope", "as": "operator", "json": DOWN},
    {"name": "822-dry-run-llm-status", "method": "GET", "path": "/endpoint/dry-run-llm/status/0b7e1a52-3f7c-4a0e-9a59-1f0d2c3b4a5d", "as": "operator"},
    {"name": "823-dry-run-llm-no-body", "method": "POST", "path": f"/endpoint/dry-run-llm/{B}", "as": "admin", "body": "x"},
    # manual test delivery
    {"name": "830-test-endpoint", "method": "POST", "path": f"/endpoint/test/{A}", "as": "operator"},
    {"name": "831-test-endpoint-paused", "method": "POST", "path": f"/endpoint/test/{B}", "as": "admin"},
    {"name": "832-test-endpoint-unknown", "method": "POST", "path": "/endpoint/test/nope", "as": "admin"},
    {"name": "833-test-endpoint-viewer", "method": "POST", "path": f"/endpoint/test/{A}", "as": "viewer"},
    # ConnectWise lookups (the second boards call is served from the Redis cache)
    {"name": "840-cw-boards", "method": "GET", "path": "/api/cw/boards", "as": "operator"},
    {"name": "841-cw-boards-cached", "method": "GET", "path": "/api/cw/boards", "as": "operator"},
    {"name": "842-cw-priorities", "method": "GET", "path": "/api/cw/priorities", "as": "viewer"},
    {"name": "843-cw-statuses", "method": "GET", "path": "/api/cw/statuses/1", "as": "operator"},
    {"name": "844-cw-statuses-bad-id", "method": "GET", "path": "/api/cw/statuses/abc", "as": "operator"},
    {"name": "845-cw-types", "method": "GET", "path": "/api/cw/types/1", "as": "operator"},
    {"name": "846-cw-subtypes", "method": "GET", "path": "/api/cw/subtypes/1", "as": "operator"},
    {"name": "847-cw-items", "method": "GET", "path": "/api/cw/items/2", "as": "operator"},
    {"name": "848-cw-companies", "method": "GET", "path": "/api/cw/companies", "as": "operator"},
    {"name": "849-cw-companies-search", "method": "GET", "path": "/api/cw/companies?search=O%27Brien+%26+Co", "as": "operator"},
    {"name": "850-cw-boards-anon", "method": "GET", "path": "/api/cw/boards"},
    {"name": "851-cw-companies-cached", "method": "GET", "path": "/api/cw/companies", "as": "admin"},
]
