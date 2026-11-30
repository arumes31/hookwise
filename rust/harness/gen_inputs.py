"""Write rust/harness/inputs.jsonl (HTTP cases for `rust-anything app record`) from cases.py and cookies.json."""

import json
from pathlib import Path

from cases import CASES

HERE = Path(__file__).resolve().parent
cookies = json.loads((HERE / "cookies.json").read_text(encoding="utf-8"))


def _ids() -> dict:
    """`{uid:<username>}` / `{rid:<role key>}` in a path stand for that fixture row's random id."""
    import psycopg2

    with psycopg2.connect("") as conn, conn.cursor() as cur:
        cur.execute('select username, id from "user"')
        found = {f"{{uid:{name}}}": i for name, i in cur.fetchall()}
        cur.execute("select key, id from rbac_role")
        found.update({f"{{rid:{key}}}": i for key, i in cur.fetchall()})
    return found


IDS = _ids()

with open(HERE / "inputs.jsonl", "w", encoding="utf-8") as out:
    for case in CASES:
        for placeholder, value in IDS.items():
            case["path"] = case["path"].replace(placeholder, value)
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
