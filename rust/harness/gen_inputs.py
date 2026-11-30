"""Write rust/harness/inputs.jsonl (HTTP cases for `rust-anything app record`) from cases.py and cookies.json."""

import json
from pathlib import Path

from cases import CASES

HERE = Path(__file__).resolve().parent
cookies = json.loads((HERE / "cookies.json").read_text(encoding="utf-8"))

with open(HERE / "inputs.jsonl", "w", encoding="utf-8") as out:
    for case in CASES:
        headers = {"User-Agent": "hookwise-harness/1", **case.get("headers", {})}
        user = case.get("as")
        if user:
            headers["Cookie"] = cookies[user]["cookie"]
            if case.get("csrf", case["method"] not in ("GET", "HEAD")):
                headers["X-CSRFToken"] = cookies[user]["csrf"]
        item = {"name": case["name"], "method": case["method"], "path": case["path"], "headers": headers}
        if "json" in case:
            item["body"] = json.dumps(case["json"])
            headers.setdefault("Content-Type", "application/json")
        elif "body" in case:
            item["body"] = case["body"]
        elif "form" in case:
            from urllib.parse import urlencode
            item["body"] = urlencode(case["form"])
            headers.setdefault("Content-Type", "application/x-www-form-urlencoded")
        out.write(json.dumps(item, ensure_ascii=False) + "\n")
print(f"{len(CASES)} cases")
