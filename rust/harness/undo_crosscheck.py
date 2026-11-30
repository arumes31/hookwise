"""Manual check (harness toolbox, after reset.sh, Rust front door running): delete a TenantMap group
through Rust, read the snapshot it wrote with Python's loader, then undo with the cookie the delete set.
Also restores a backup sent with a browser-style mixed-case multipart boundary.
Usage: python3 rust/harness/undo_crosscheck.py <rust-base-url>"""

import json
import sys
from pathlib import Path

import psycopg2
import redis
import requests

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1]))
base = sys.argv[1]
cookies = json.loads((HERE / "cookies.json").read_text())
op = cookies["operator"]
headers = {"User-Agent": "hookwise-harness/1", "X-CSRFToken": op["csrf"]}

r = requests.post(base + "/tenantmap/delete/map-legacy-0001", headers={**headers, "Cookie": op["cookie"]}, allow_redirects=False)
assert r.status_code == 302, r.status_code
session_cookie = r.cookies["session"]
keys = redis.Redis(host="redis").keys("hookwise:tenantmap:undo:*")
token = [k.decode().rsplit(":", 1)[1] for k in keys if b"harness-undo" not in k][0]

from hookwise import create_app  # noqa: E402
from hookwise.services.tenant_mappings import load_mapping_undo_snapshot  # noqa: E402

with create_app().app_context():
    conn = psycopg2.connect("")
    cur = conn.cursor()
    cur.execute("select id from \"user\" where username='operator'")
    owner = f"user:{cur.fetchone()[0]}"
    snap = load_mapping_undo_snapshot(token, owner)
    assert snap is not None and snap.tenant_values == ("Fabrikam.Example",), snap
    print("Python reads the Rust snapshot:", snap)

page = requests.get(base + "/tenantmap", headers={"User-Agent": "hookwise-harness/1", "Cookie": f"session={session_cookie}"})
assert "Mapping deleted" in page.text, "undo banner missing"
r = requests.post(base + "/tenantmap/delete/undo", headers={**headers, "Cookie": f"session={session_cookie}"}, allow_redirects=False)
assert r.status_code == 302
cur.execute("select id, mapping_group_id, tenant_value from global_mapping where id='map-legacy-0001'")
print("restored row:", cur.fetchone())
assert not redis.Redis(host="redis").exists(f"hookwise:tenantmap:undo:{token}")

admin = cookies["admin"]
boundary = "----WebKitFormBoundaryAbCdEf123XyZ"
body = (f"--{boundary}\r\nContent-Disposition: form-data; name=\"backup_file\"; filename=\"b.hwbackup\"\r\n"
        f"Content-Type: application/octet-stream\r\n\r\n[]\r\n--{boundary}--\r\n")
r = requests.post(base + "/admin/restore", data=body.encode(), headers={"User-Agent": "hookwise-harness/1", "Cookie": admin["cookie"],
                  "X-CSRFToken": admin["csrf"], "Content-Type": f"multipart/form-data; boundary={boundary}"})
assert r.status_code == 200 and r.json() == {"status": "success", "restored": 0}, r.text
print("undo and mixed-case boundary checks OK")
