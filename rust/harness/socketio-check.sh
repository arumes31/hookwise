#!/bin/sh
# Live-feed check: a signed-in operator completes a polling handshake and joins; an anonymous
# client and a foreign Origin are refused. Run after record.sh (needs cookies.json).
set -e
cd /src
PORT=5098 rust/app/target/debug/run-original >/tmp/fd.log 2>&1 &
pid=$!
trap 'kill $pid 2>/dev/null' EXIT
for i in $(seq 60); do curl -sf http://127.0.0.1:5098/health >/dev/null && break; sleep 1; done
python3 - <<'PY'
import json, requests
base = "http://127.0.0.1:5098/socket.io/"
cookies = json.load(open("rust/harness/cookies.json"))
def handshake(cookie=None, origin=None):
    h = {"User-Agent": "hookwise-harness/1"}
    if cookie: h["Cookie"] = cookie
    if origin: h["Origin"] = origin
    r = requests.get(base, params={"EIO": "4", "transport": "polling"}, headers=h)
    return r, h
r, _ = handshake(origin="http://evil.example")
assert r.status_code == 400 and r.text == '"Not an accepted origin."', (r.status_code, r.text)
for who, want in (("operator", "connect"), (None, "refused")):
    r, h = handshake(cookies[who]["cookie"] if who else None)
    assert r.status_code == 200 and r.text.startswith("0{"), r.text
    sid = json.loads(r.text[1:])["sid"]
    p = requests.post(base, params={"EIO": "4", "transport": "polling", "sid": sid}, data="40", headers=h)
    assert p.status_code == 200, p.text
    g = ""
    for _ in range(5):
        g = requests.get(base, params={"EIO": "4", "transport": "polling", "sid": sid}, headers=h).text
        packets = g.split("")
        hit = [p for p in packets if p.startswith(("40", "44"))]
        if hit:
            g = hit[0]
            break
        if "2" in packets:
            requests.post(base, params={"EIO": "4", "transport": "polling", "sid": sid}, data="3", headers=h)
    got = "connect" if g.startswith("40{") else "refused" if g.startswith("44") else g
    assert got == want, (who, g)
    print(who or "anonymous", got, g[:60])
    if who:
        import redis, time
        time.sleep(0.5)
        redis.Redis(host="redis").publish("hookwise:live", json.dumps({"timestamp": "t", "message": "m", "level": "info", "config_name": "c", "payload": {"a": 1}, "ticket_id": None}, separators=(",", ":")))
        ev = requests.get(base, params={"EIO": "4", "transport": "polling", "sid": sid}, headers=h).text
        assert 'new_log' in ev and '"payload":{"a":1}' in ev, ev
        print("event", ev[:120])
print("socketio-check: ok")
PY
