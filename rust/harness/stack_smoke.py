"""End-to-end smoke test of a running Rust stack (compose + tests/integration overlay).

Signs in as admin, creates an endpoint through the console, reads its token, sends a webhook,
and waits until the worker has opened a ticket in the ConnectWise mock. Then sends a close
payload and waits for the PATCH. Run from a container on the stack's network:
  docker run --rm --network <project>_default -e GUI_PASSWORD=... hookwise-ra python3 rust/harness/stack_smoke.py
"""

import json
import os
import re
import sys
import time

import requests

BASE = os.environ.get("HOOKWISE_URL", "http://hookwise-proxy:5000")
MOCK = os.environ.get("CW_MOCK_URL", "http://cw-mock:8080")


def step(msg):
    print(f"- {msg}", flush=True)


s = requests.Session()
# Production defaults mark the session cookie Secure; this smoke test talks plain HTTP inside the
# compose network, so keep every cookie regardless of the Secure flag.
for c in ("session",):
    pass
_orig = s.request


def _request(method, url, **kw):
    resp = _orig(method, url, **kw)
    for cookie in resp.cookies:
        cookie.secure = False
        s.cookies.set_cookie(cookie)
    return resp


s.request = _request
page = s.get(f"{BASE}/login")
token = re.search(r'name="csrf_token" value="([^"]+)"', page.text).group(1)
r = s.post(f"{BASE}/login", data={"username": "admin", "password": os.environ["GUI_PASSWORD"], "csrf_token": token}, allow_redirects=False)
assert r.status_code == 302, (r.status_code, r.text[:300])
step("signed in as admin")
form = s.get(f"{BASE}/endpoint/new")
assert form.status_code == 200, form.status_code
csrf = re.search(r'<meta name="csrf-token" content="([^"]+)"', form.text).group(1)
r = s.post(f"{BASE}/endpoint/new", data={
    "csrf_token": csrf, "name": "Smoke uptime", "board": "Service Board", "status": "New",
    "priority": "Priority 3", "customer_id_default": "ACME", "trigger_field": "heartbeat.status",
    "open_value": "0", "close_value": "1", "bearer_auth_enabled": "true",
}, allow_redirects=False)
assert r.status_code == 302, (r.status_code, r.text[:500])
listing = s.get(f"{BASE}/webhooks").text
config_id = re.search(r'data-id="([A-Za-z0-9_-]{40,64})"[^>]*>?[^<]*', listing) or re.search(r"/w/([A-Za-z0-9_-]{40,64})", listing)
config_id = config_id.group(1)
step(f"created endpoint {config_id[:12]}...")
tok = s.get(f"{BASE}/endpoint/token/{config_id}", headers={"Accept": "application/json"})
assert tok.status_code == 200, (tok.status_code, tok.text[:200])
bearer = tok.json().get("token") or tok.json().get("bearer_token")
assert bearer, tok.text
step("read the bearer token")
before = len(requests.get(f"{MOCK}/__requests").json())
r = requests.post(f"{BASE}/w/{config_id}", json={"heartbeat": {"status": 0, "msg": "down"}, "monitor": {"name": "smoke-web"}},
                  headers={"Authorization": f"Bearer {bearer}"})
assert r.status_code == 202, (r.status_code, r.text)
step(f"webhook accepted: {r.json()}")


def wait_for(pred, what, timeout=60):
    deadline = time.time() + timeout
    while time.time() < deadline:
        reqs = requests.get(f"{MOCK}/__requests").json()[before:]
        if any(pred(x) for x in reqs):
            return reqs
        time.sleep(1)
    sys.exit(f"FAIL: no {what} within {timeout}s; mock saw {json.dumps(requests.get(f'{MOCK}/__requests').json()[before:])[:800]}")


reqs = wait_for(lambda x: x.get("method") == "POST" and "/service/tickets" in x.get("path", ""), "ticket POST")
step("worker created a ticket in the ConnectWise mock")
r = requests.post(f"{BASE}/w/{config_id}", json={"heartbeat": {"status": 1}, "monitor": {"name": "smoke-web"}},
                  headers={"Authorization": f"Bearer {bearer}"})
assert r.status_code == 202, (r.status_code, r.text)
wait_for(lambda x: x.get("method") == "PATCH", "ticket close (PATCH)")
step("worker closed the ticket")
hist = s.get(f"{BASE}/history").text
assert "smoke-web" in hist or "Smoke uptime" in hist, "history page lacks the deliveries"
step("history page lists the deliveries")
print("stack smoke: ok")
