"""Observable state after one worker task, comparable between the Python and the Rust worker:
every table (db_state masking, plus run-dependent columns), the Redis keys (scheduled jobs and
job results in a neutral form), and the outbound requests the stub received (argv[1])."""

import json
import re
import sys

import psycopg2

sys.path.insert(0, "/src/rust/harness")
import db_state  # noqa: E402
import redis_state  # noqa: E402

class _ShapeTS:
    """Mask timestamp digits only, so naive vs aware text and the separator still compare."""

    pattern = db_state.TS

    def sub(self, _repl: str, text: str) -> str:
        return self.pattern.sub(lambda m: re.sub(r"\d", "9", m.group()), text)


db_state.TS = _ShapeTS()

VOLATILE_COLUMNS = {"processing_time", "connectwise_duration_ms"}


def cell(column: str, value: object) -> str:
    if column in VOLATILE_COLUMNS and value is not None:
        return "<v>"
    # A jittered retry countdown (x0.8-1.2, random.uniform vs rand) is never a round number; a
    # countdown set by Retry-After or the delay cap is, and stays compared exactly.
    if column == "retry_interval_seconds" and isinstance(value, float) and value != round(value, 3):
        return "<jitter>"
    return db_state.show(value)
HEX_RUN_ID = re.compile(r"\b[0-9a-f]{32}\b")
EPOCH_SUFFIX = re.compile(r"timeout-resolved-\d+")
HOURS = re.compile(r'("hours_stale": )[0-9.]+|(over )[0-9.]+( hours)')


def norm(text: str) -> str:
    text = HEX_RUN_ID.sub("<hex>", text)
    text = EPOCH_SUFFIX.sub("timeout-resolved-<epoch>", text)
    return HOURS.sub(lambda m: (m.group(1) or m.group(2)) + "<h>" + (m.group(3) or ""), text)


def tables() -> None:
    conn = psycopg2.connect("")
    cur = conn.cursor()
    cur.execute("select tablename from pg_tables where schemaname='public' order by 1")
    for (table,) in cur.fetchall():
        print(f"## table {table}")
        cur.execute(f'select * from "{table}"')
        cols = [d[0] for d in cur.description]
        rows = []
        for r in cur.fetchall():
            cells = [cell(c, v) for c, v in zip(cols, r)]
            rows.append(norm("\t".join(cells)))
        for row in sorted(rows):
            print(row)
    conn.close()


def neutral_job(raw: str) -> str:
    job = json.loads(raw)
    return json.dumps({"task": job["task"], "args": job["args"], "kwargs": job["kwargs"], "retries": job["retries"]}, sort_keys=True)


def redis() -> None:
    r = redis_state.client()
    print("## redis")
    for key in redis_state.app_keys(r):
        name = key.decode()
        kind, value = redis_state.read_key(r, key)
        expires = "expiring" if r.ttl(key) >= 0 else "persistent"
        if name == "hookwise:jobs:scheduled":
            value = sorted(neutral_job(m) for m, _ in value)
        elif name.startswith("hookwise:job-result:"):
            name = "hookwise:job-result:<id>"
        print(norm(db_state.TS.sub("<ts>", f"{name} {kind} {expires} {json.dumps(value, sort_keys=True)}")))
    print("## queued jobs")
    for job in redis_state.queued_jobs(r):
        print(norm(job))


def requests(path: str) -> None:
    print("## outbound requests")
    try:
        lines = open(path, encoding="utf-8").read().splitlines()
    except FileNotFoundError:
        lines = []
    for line in lines:
        print(norm(db_state.TS.sub("<ts>", db_state.UUID.sub("<uuid>", line))))


tables()
redis()
requests(sys.argv[1])
