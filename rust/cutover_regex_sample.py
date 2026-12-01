"""Cutover gate, Python side (ADR-005): print how the Python release evaluates every stored routing rule.

Runs inside the *old* (Python) image, so it uses the app's own `resolve_jsonpath` and
`routing_regex_matches` (PyPI `regex`, IGNORECASE, 50 ms timeout). For every endpoint with
routing rules it evaluates each rule against the endpoint's most recent payloads and prints one
JSON line per (rule, payload): the pattern, the value the rule saw and whether it matched.
`hookwise check-regexes --compare` (new image) reads these lines and repeats each evaluation
with PCRE2; any difference blocks the cutover.
"""

import json
import os
import sys

import psycopg2

from hookwise.services.routing import routing_regex_matches
from hookwise.utils import resolve_jsonpath

LIMIT = int(os.environ.get("REGEX_SAMPLE_LOGS", "500"))


def main() -> None:
    conn = psycopg2.connect(os.environ["DATABASE_URL"])
    cur = conn.cursor()
    cur.execute("SELECT id, routing_rules FROM webhook_config WHERE routing_rules IS NOT NULL AND routing_rules <> ''")
    for config_id, raw in cur.fetchall():
        try:
            rules = json.loads(raw)
        except ValueError:
            continue
        if not isinstance(rules, list):
            continue
        cur.execute(
            "SELECT payload FROM webhook_log WHERE config_id = %s ORDER BY created_at DESC NULLS LAST LIMIT %s",
            (config_id, LIMIT),
        )
        payloads = []
        for (payload,) in cur.fetchall():
            try:
                data = json.loads(payload)
            except ValueError:
                continue
            if isinstance(data, dict):
                payloads.append(data)
        for index, rule in enumerate(rules):
            if not isinstance(rule, dict):
                continue
            path, pattern = rule.get("path"), rule.get("regex")
            if not isinstance(path, str) or not isinstance(pattern, str):
                continue
            for data in payloads:
                value = str(resolve_jsonpath(data, path))
                record = {"config_id": config_id, "rule": index + 1, "pattern": pattern, "value": value,
                          "matched": routing_regex_matches(pattern, value)}
                sys.stdout.write(json.dumps(record) + "\n")
    conn.close()


if __name__ == "__main__":
    main()
