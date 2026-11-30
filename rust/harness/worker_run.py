"""Run one Celery task of the Python app in-process (worker-check.sh), the way a worker would.

`Task.retry` is replaced so a retry is recorded as the Rust worker records it (a job in the
`hookwise:jobs:scheduled` sorted set) instead of being re-run eagerly; Celery's max_retries rule
is kept. Results of the polled tasks are stored as the Rust worker stores them.
"""

import json
import sys
import time

sys.path.insert(0, "/src")

from celery.app.task import Task  # noqa: E402
from celery.exceptions import Retry  # noqa: E402

call = json.loads(sys.argv[1])

from hookwise.extensions import redis_client  # noqa: E402
from hookwise.tasks import celery  # noqa: E402


def fake_retry(self, args=None, kwargs=None, exc=None, throw=True, eta=None, countdown=None, max_retries=None, **options):
    retries = self.request.retries + 1
    if self.max_retries is not None and retries > self.max_retries:
        raise exc
    job = {"id": self.request.id, "task": self.name, "args": list(self.request.args), "kwargs": dict(self.request.kwargs), "retries": retries}
    redis_client.zadd("hookwise:jobs:scheduled", {json.dumps(job, separators=(",", ":")): time.time() + float(countdown or 0)})
    return Retry(exc=exc, when=countdown)


Task.retry = fake_retry
task = celery.tasks[call["task"]]
result = task.apply(args=call["args"], kwargs=call["kwargs"], retries=call["retries"])
if call["task"] in ("hookwise.run_llm_rca", "hookwise.run_llm_test") and result.state == "SUCCESS":
    redis_client.set(f"hookwise:job-result:{result.id}", json.dumps({"status": "SUCCESS", "result": result.result}, separators=(",", ":")), ex=86400)
print(f"python {call['task']}: {result.state}", file=sys.stderr)
