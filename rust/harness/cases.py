"""HTTP cases for record/replay. Names sort in send order (state carries across requests in one run).

Keys: name, method, path, as (fixture user whose cookie is sent), headers, json | form, csrf (default: on for non-GET).
"""

A = "cfg-alpha-0000000000000000000000000000000000000000000000000001"
B = "cfg-bravo-0000000000000000000000000000000000000000000000000002"

CASES = [
    {"name": "000-health", "method": "GET", "path": "/health"},
    {"name": "001-login-page", "method": "GET", "path": "/login"},
    {"name": "002-index-anon", "method": "GET", "path": "/"},
    {"name": "003-api-stats-anon", "method": "GET", "path": "/api/stats"},
    {"name": "010-index-admin", "method": "GET", "path": "/", "as": "admin"},
    {"name": "011-api-stats-viewer", "method": "GET", "path": "/api/stats", "as": "viewer"},
    {"name": "012-users-viewer-denied", "method": "GET", "path": "/api/users", "as": "viewer"},
    {"name": "013-webhook-detail-json", "method": "GET", "path": f"/api/webhooks/{A}/detail", "as": "operator"},
    {"name": "020-toggle-no-csrf", "method": "POST", "path": f"/endpoint/toggle/{B}", "as": "admin", "csrf": False},
    {"name": "021-toggle", "method": "POST", "path": f"/endpoint/toggle/{B}", "as": "admin"},
    {"name": "030-ingest-no-auth", "method": "POST", "path": f"/w/{A}", "json": {"heartbeat": {"status": 0}}},
    {"name": "031-ingest-bearer", "method": "POST", "path": f"/w/{A}", "json": {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}},
     "headers": {"Authorization": "Bearer alpha-bearer-token-0001"}},
    {"name": "999-unknown-route", "method": "GET", "path": "/does-not-exist"},
]
