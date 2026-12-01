"""Dump or load the app's Redis state for record/replay.

dump: prints every key except broker internals and rate-limiter counters, sorted, plus queued
background jobs in a queue-format-neutral form (task name and arguments), so the Python app
(Celery) and the Rust app (its own queue) can be compared.
load: restores the keys written by `dump --json` (used for the seeded fixture).
"""

import base64
import re
import json
import os
import sys

import redis

SKIP_PREFIXES = ("_kombu", "unacked", "celery-task-meta-", "LIMITS:", "LIMITER", "flask-socketio")
KEEP_ALIVE = 3600
CELERY_QUEUE = "celery"
RUST_QUEUE = "hookwise:jobs"  # the Rust worker's queue (ADR-003: Celery queue is drained at cutover)


def client() -> redis.Redis:
    return redis.Redis(host=os.environ.get("REDIS_HOST", "redis"), port=int(os.environ.get("REDIS_PORT", "6379")))


def queued_jobs(r: redis.Redis) -> list[str]:
    jobs = []
    for raw in r.lrange(CELERY_QUEUE, 0, -1):
        msg = json.loads(raw)
        body = json.loads(base64.b64decode(msg["body"]))
        args, kwargs = body[0], body[1]
        jobs.append(json.dumps({"task": msg["headers"]["task"], "args": args, "kwargs": kwargs}, sort_keys=True))
    for raw in r.lrange(RUST_QUEUE, 0, -1):
        job = json.loads(raw)
        jobs.append(json.dumps({"task": job["task"], "args": job["args"], "kwargs": job["kwargs"]}, sort_keys=True))
    # LPUSH order differs between the two queues; FIFO order is what the worker sees.
    return list(reversed(jobs))


def read_key(r: redis.Redis, key: bytes) -> tuple[str, object]:
    kind = r.type(key).decode()
    if kind == "string":
        return kind, r.get(key).decode("utf-8", "backslashreplace")
    if kind == "set":
        return kind, sorted(v.decode("utf-8", "backslashreplace") for v in r.smembers(key))
    if kind == "list":
        return kind, [v.decode("utf-8", "backslashreplace") for v in r.lrange(key, 0, -1)]
    if kind == "hash":
        return kind, {k.decode(): v.decode("utf-8", "backslashreplace") for k, v in sorted(r.hgetall(key).items())}
    if kind == "zset":
        return kind, [[m.decode(), s] for m, s in r.zrange(key, 0, -1, withscores=True)]
    return kind, None


SESSION_ID_KEY = re.compile(r"(hookwise:(?:user-session|revoked-session):)([A-Za-z0-9_-]{43})$")


def mask_session_ids(line: str, ids: set[str]) -> str:
    """Browser-session ids are random (token_urlsafe(32)); mask them in key names and values."""
    for sid in ids:
        line = line.replace(sid, "<sid>")
    return line


def app_keys(r: redis.Redis, keep_limits: bool = False) -> list[bytes]:
    skip = tuple(p for p in SKIP_PREFIXES if not (keep_limits and p == "LIMITS:"))
    keys = [k for k in r.scan_iter() if not k.decode().startswith(skip)]
    return sorted(k for k in keys if k.decode() not in (CELERY_QUEUE, RUST_QUEUE))


def dump(as_json: bool) -> None:
    r = client()
    state = {}
    # HARNESS_KEEP_LIMITS=1 (rate-limit profile): compare limiter counters too; never in the seed.
    for key in app_keys(r, keep_limits=not as_json and os.environ.get("HARNESS_KEEP_LIMITS") == "1"):
        ttl = r.ttl(key)
        # A TenantMap undo snapshot (random name) lives 15 s: whether a later case still sees it
        # depends on timing, so only persistent (fixture) snapshots are compared.
        if key.startswith(b"hookwise:tenantmap:undo:") and ttl != -1:
            continue
        kind, value = read_key(r, key)
        state[key.decode()] = {"type": kind, "value": value, "ttl": ttl}
        # Short TTLs (rate-limit buckets: 120 s) would expire mid-run at a speed-dependent case;
        # keep them alive for the rest of the run so every dump sees the same keys.
        if not as_json and 0 <= state[key.decode()]["ttl"] < KEEP_ALIVE:
            r.expire(key, KEEP_ALIVE)
    if as_json:
        print(json.dumps(state, indent=1, sort_keys=True))
        return
    print("## redis")
    lines = []
    for name, item in state.items():
        # TTLs tick down between runs; only whether a key expires is compared.
        expires = "expiring" if item["ttl"] >= 0 else "persistent"
        lines.append(f"{name} {item['type']} {expires} {json.dumps(item['value'], sort_keys=True)}")
    ids = {m.group(2) for name in state for m in [SESSION_ID_KEY.match(name)] if m}
    lines = [mask_session_ids(line, ids) for line in lines]
    # Masking can change the order (random ids no longer sort the keys), so sort after it.
    for line in sorted(lines):
        print(line)
    print("## queued jobs")
    for job in queued_jobs(r):
        print(job)


def load(path: str) -> None:
    r = client()
    r.flushall()
    with open(path, encoding="utf-8") as fh:
        state = json.load(fh)
    for name, item in state.items():
        kind, value, ttl = item["type"], item["value"], item["ttl"]
        if kind == "string":
            r.set(name, value)
        elif kind == "set":
            r.sadd(name, *value)
        elif kind == "list":
            r.rpush(name, *value)
        elif kind == "hash":
            r.hset(name, mapping=value)
        elif kind == "zset":
            r.zadd(name, {m: s for m, s in value})
        if ttl and ttl > 0:
            r.expire(name, ttl)


if __name__ == "__main__":
    if sys.argv[1] == "dump":
        dump("--json" in sys.argv)
    elif sys.argv[1] == "load":
        load(sys.argv[2])
    else:
        sys.exit("usage: redis_state.py dump [--json] | load <file>")
