"""FORCE_HTTPS=true with HTTPS_ORIGIN unset, matching (https://127.0.0.1) or foreign (profiles.sh)."""

A = "cfg-alpha-0000000000000000000000000000000000000000000000000001"

CASES = [
    {"name": "h01-health", "method": "GET", "path": "/health"},
    {"name": "h02-login-query", "method": "GET", "path": "/login?next=%2Fwebhooks&x=1", "as": "anon"},
    {"name": "h03-index-admin", "method": "GET", "path": "/", "as": "admin"},
    {"name": "h04-ingest", "method": "POST", "path": f"/w/{A}", "json": {"heartbeat": {"status": 0}},
     "headers": {"Authorization": "Bearer alpha-bearer-token-0001"}},
    {"name": "h05-forwarded-proto-from-loopback", "method": "GET", "path": "/login", "headers": {"X-Forwarded-Proto": "https"}},
    {"name": "h06-static", "method": "GET", "path": "/static/css/prism.css"},
    {"name": "h07-unknown-path", "method": "GET", "path": "/nope/here?a=b"},
]
