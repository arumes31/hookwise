"""USE_PROXY=true PROXY_FIX_COUNT=1: X-Forwarded-* from one trusted hop (rust/harness/profiles.sh).

X-Forwarded-Proto https turns on Flask-WTF's HTTPS-only referrer check for every CSRF-protected
request. proxy.sql enables Bravo (trusted_ips 10.0.0.0/8) so ingest reaches the IP check.
"""

B = "cfg-bravo-0000000000000000000000000000000000000000000000000002"
HOST = "hookwise.example.test"
FWD = {"X-Forwarded-For": "203.0.113.5", "X-Forwarded-Proto": "https", "X-Forwarded-Host": HOST}
SAME = {**FWD, "Referer": f"https://{HOST}/login"}
BRAVO = {"Authorization": "Bearer bravo-bearer-token-0002"}
BEAT = {"heartbeat": {"status": 0}, "monitor": {"name": "db-prod-7"}}

CASES = [
    {"name": "p01-login-page-forwarded", "method": "GET", "path": "/login", "as": "anon", "headers": FWD},
    {"name": "p02-login-https-no-referer", "method": "POST", "path": "/login", "as": "anon", "headers": FWD,
     "form": {"username": "operator", "password": "nope"}},
    {"name": "p03-login-https-foreign-referer", "method": "POST", "path": "/login", "as": "anon",
     "headers": {**FWD, "Referer": "https://evil.example/login"}, "form": {"username": "operator", "password": "nope"}},
    {"name": "p04-login-https-http-referer", "method": "POST", "path": "/login", "as": "anon",
     "headers": {**FWD, "Referer": f"http://{HOST}/login"}, "form": {"username": "operator", "password": "nope"}},
    {"name": "p05-login-https-other-port-referer", "method": "POST", "path": "/login", "as": "anon",
     "headers": {**FWD, "Referer": f"https://{HOST}:8443/login"}, "form": {"username": "operator", "password": "nope"}},
    {"name": "p06-login-https-same-origin-wrong-pw", "method": "POST", "path": "/login", "as": "anon", "headers": SAME,
     "form": {"username": "operator", "password": "nope"}},
    {"name": "p07-login-http-no-referer", "method": "POST", "path": "/login", "as": "anon",
     "headers": {**FWD, "X-Forwarded-Proto": "http"}, "form": {"username": "operator", "password": "nope"}},
    {"name": "p08-login-https-same-origin-ok", "method": "POST", "path": "/login", "as": "anon", "headers": SAME,
     "form": {"username": "operator", "password": "harness-operator-pass"}},
    {"name": "p10-prefs-delete-https-no-referer", "method": "DELETE", "path": "/api/dashboard/preferences", "as": "viewer", "headers": FWD},
    {"name": "p11-prefs-delete-https-same-origin", "method": "DELETE", "path": "/api/dashboard/preferences", "as": "viewer", "headers": SAME},
    {"name": "p12-webhooks-forwarded-host", "method": "GET", "path": "/webhooks?partial=true", "as": "admin", "headers": FWD},
    {"name": "p13-endpoint-summary-forwarded", "method": "GET", "path": "/api/endpoints/summary", "as": "admin", "headers": FWD},
    {"name": "p14-account-forwarded", "method": "GET", "path": "/settings/account", "as": "operator", "headers": FWD},
    {"name": "p20-ingest-trusted-forwarded", "method": "POST", "path": f"/w/{B}", "json": BEAT,
     "headers": {**BRAVO, "X-Forwarded-For": "10.1.2.3"}},
    {"name": "p21-ingest-untrusted-forwarded", "method": "POST", "path": f"/w/{B}", "json": BEAT,
     "headers": {**BRAVO, "X-Forwarded-For": "8.8.8.8"}},
    {"name": "p22-ingest-spoofed-chain", "method": "POST", "path": f"/w/{B}", "json": BEAT,
     "headers": {**BRAVO, "X-Forwarded-For": "10.1.2.3, 8.8.8.8"}},
    {"name": "p23-ingest-no-forwarded", "method": "POST", "path": f"/w/{B}", "json": BEAT, "headers": BRAVO},
    {"name": "p24-ingest-trusted-https", "method": "POST", "path": f"/w/{B}", "json": BEAT,
     "headers": {**BRAVO, "X-Forwarded-For": "10.9.9.9", "X-Forwarded-Proto": "https"}},
]
