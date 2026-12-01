"""GUI_TRUSTED_IPS=10.0.0.0/8, with and without USE_PROXY (rust/harness/profiles.sh).

Requests come from 127.0.0.1: without the proxy every console route is 403; with USE_PROXY and
one trusted hop, X-Forwarded-For 10.1.2.3 is the client address.
"""

A = "cfg-alpha-0000000000000000000000000000000000000000000000000001"
IN = {"X-Forwarded-For": "10.1.2.3"}

CASES = [
    {"name": "t01-api-viewer", "method": "GET", "path": "/api/stats", "as": "viewer"},
    {"name": "t02-index-admin", "method": "GET", "path": "/", "as": "admin"},
    {"name": "t03-login-page", "method": "GET", "path": "/login", "as": "anon"},
    {"name": "t04-login-post", "method": "POST", "path": "/login", "as": "anon", "form": {"username": "operator", "password": "nope"}},
    {"name": "t05-health", "method": "GET", "path": "/health"},
    {"name": "t06-api-anon", "method": "GET", "path": "/api/stats"},
    {"name": "t07-ingest", "method": "POST", "path": f"/w/{A}", "json": {"heartbeat": {"status": 0}},
     "headers": {"Authorization": "Bearer alpha-bearer-token-0001"}},
    {"name": "t10-api-viewer-forwarded-in", "method": "GET", "path": "/api/stats", "as": "viewer", "headers": IN},
    {"name": "t11-index-admin-forwarded-in", "method": "GET", "path": "/", "as": "admin", "headers": IN},
    {"name": "t12-api-viewer-forwarded-spoof", "method": "GET", "path": "/api/stats", "as": "viewer",
     "headers": {"X-Forwarded-For": "10.1.2.3, 8.8.8.8"}},
    {"name": "t13-api-viewer-forwarded-out", "method": "GET", "path": "/api/stats", "as": "viewer", "headers": {"X-Forwarded-For": "8.8.8.8"}},
    {"name": "t14-account-operator-forwarded-in", "method": "GET", "path": "/settings/account", "as": "operator", "headers": IN},
]
