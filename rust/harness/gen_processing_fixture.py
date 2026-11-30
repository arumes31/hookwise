"""Write rust/core/tests/processing_fixture.json: Python's answers for the pure processing
helpers (jsonpath-ng resolution and str(), routing mapping/rules, CIPP formatting, configuration
hints), which `cargo test` checks the Rust ports against. Run in the harness toolbox."""

import json
import sys
from pathlib import Path

sys.path.insert(0, "/src")

from hookwise.services.configuration_matching import extract_configuration_hints  # noqa: E402
from hookwise.services.routing import apply_mapping, apply_rules, routing_regex_matches  # noqa: E402
from hookwise.utils import format_cipp_results, resolve_jsonpath  # noqa: E402

DATA = {
    "heartbeat": {"status": 0},
    "monitor": {"name": "web-1 #CW-ACME", "tags": ["a", "b"]},
    "a": [{"b": 1}, {"b": 2.5, "c": None}, {"b": True}],
    "x-y": "dash",
    "0": "zero",
    "n": None,
    "f": 1e16,
    "big": 12345678901234567890,
    "u": "Ünïcødé ✓ 'q'",
    "nested": {"deep": {"deeper": [1, [2, {"k": "v"}]]}},
}
PATHS = [
    "heartbeat.status", "$.heartbeat.status", "$.a[1].b", "$.a[-1].b", "$.a[5]", "$..b", "$..k", "$.a[*].b",
    "$.a[1:]", "$.a[:2]", "$.a[::2]", "$.a[-2:]", "$['monitor']['name']", '$["x-y"]', "$.x-y", "$.0", "$.n", "$.*",
    "$.missing", "$.a[?(@.b)]", "$.monitor.name.x", "monitor,heartbeat", "$.a", "$.f", "$.big", "$.u", "$",
    "$.nested..deeper[1][1]", "$.monitor.tags[0,1]", "$.a[*]", "a[0].b", "$.a.b", "`this`.heartbeat", "$..[0]",
    "$.heartbeat.status where $", "$.[0]", "$..", "", "$.monitor.(name)", "$.monitor.name|$.x-y", "$.monitor.'name'",
]
MAPPINGS = [
    json.dumps({"summary": "Host $.monitor.name down $.missing", "description": "lit only", "item": "$.n", "priority": "$.a", "board": "$.u"}),
    json.dumps({"summary": "$.missing x", "customer_id": "$.heartbeat.status", "severity": "  $.u  "}),
    "not json",
    json.dumps([1]),
]
RULES = [
    json.dumps([{"path": "$.monitor.name", "regex": "WEB-\\d", "overrides": {"priority": 1}}, {"path": "$.u", "regex": "(?<=ï)c", "stop_processing": 1}, {"path": "$.u", "regex": "x"}]),
    json.dumps([{"path": "$.n", "regex": "^None$", "overrides": "bad"}, {"path": "$.a", "regex": "\\[\\{'b': 1\\}"}, {"path": 1, "regex": "x"}]),
]
REGEX = [("(a+)+$", "a" * 40 + "!"), ("^db-(?=prod)", "DB-prod"), ("(", "x"), ("\\bü", "Ü"), ("a{2,}", "caab"), ("^a$", "a\n"), ("\\d+", "٣")]
CIPP = [
    {"TaskInfo": {"Command": "Get-CIPPAlertDefenderIncidents"}, "Results": [{"Title": "Bad", "RecommendedActions": "Do x\\n2. y", "IncidentId": 7, "customField_x": "z", "Empty": "", "MitreTechniques": ["T1", "T2"], "Nested": {"a": [1, None]}}]},
    {"TaskInfo": {"Command": "Get-CIPPAlertAppSecretExpiry"}, "Results": [{"DisplayName": "App", "Expires": "2026-12-01", "Extra": [{"x": 1}]}, "plain"]},
    {"Results": []},
    {"Results": "single text"},
]
HINTS = [
    ({"host": {"IP": "10.0.0.5:443", "macAddress": "AA-BB-CC-DD-EE-01"}, "hostname": "SRV-01", "serial": [" abc ", 5]}, {}, "Alert 10.0.0.6 http://192.168.1.1:8080/x", "Serial Number: abc123\n- MAC address = 0011.2233.4455\nother: x"),
    ({"target": "[2001:db8::1]:443", "deviceId": "dev 1", "ip": "127.0.0.1"}, {"configuration_id": "42", "configuration_name": "localhost"}, "", ""),
]

out = {
    "data": DATA,
    "jsonpath": [[p, (lambda v: None if v is None else str(v))(resolve_jsonpath(DATA, p))] for p in PATHS],
    "mapping": [[m, apply_mapping(DATA, m)] for m in MAPPINGS],
    "rules": [[r, list(apply_rules(DATA, r))] for r in RULES],
    "regex": [[p, v, routing_regex_matches(p, v)] for p, v in REGEX],
    "cipp": [[d, format_cipp_results(d)] for d in CIPP],
    "hints": [[p, m, t, d, {k: list(getattr(h, k)) for k in h.__dataclass_fields__}] for p, m, t, d in HINTS for h in [extract_configuration_hints(p, m, title=t, description=d)]],
}
target = Path("/src/rust/core/tests/processing_fixture.json")
target.parent.mkdir(exist_ok=True)
target.write_text(json.dumps(out, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
print(f"wrote {target}")
