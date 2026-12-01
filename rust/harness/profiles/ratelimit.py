"""Rate limits with the limiter counters compared (HARNESS_KEEP_LIMITS=1, rust/harness/profiles.sh).

/login allows 5 POSTs per minute; anonymous routes get the defaults (2000/day, 500/hour);
ratelimit.sql sets Echo's rate_limit_per_minute to 1, so its second ingest is 429.
"""

E = "cfg-ep-echo-".ljust(63, "0") + "5"
ECHO = {"Authorization": "Bearer echo-bearer-token-0005"}
BEAT = {"heartbeat": {"status": 0}, "monitor": {"name": "echo-1"}}

CASES = [
    *({"name": f"l0{i}-login-post-{i}", "method": "POST", "path": "/login", "as": "anon",
       "form": {"username": "operator", "password": "nope"}} for i in range(1, 7)),
    {"name": "l10-login-page-anon", "method": "GET", "path": "/login", "as": "anon"},
    {"name": "l11-api-anon", "method": "GET", "path": "/api/stats"},
    {"name": "l12-index-anon", "method": "GET", "path": "/"},
    {"name": "l13-api-signed-in-exempt", "method": "GET", "path": "/api/stats", "as": "viewer"},
    {"name": "l14-health-exempt", "method": "GET", "path": "/health"},
    {"name": "l20-ingest-echo-1", "method": "POST", "path": f"/w/{E}", "json": BEAT, "headers": ECHO},
    {"name": "l21-ingest-echo-2", "method": "POST", "path": f"/w/{E}", "json": BEAT, "headers": ECHO},
    {"name": "l15-ingest-echo-bad-token", "method": "POST", "path": f"/w/{E}", "json": BEAT, "headers": {"Authorization": "Bearer wrong"}},
]
