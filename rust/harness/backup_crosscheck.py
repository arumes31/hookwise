"""Manual cross-check (harness toolbox, after record.sh): the Rust front door's /admin/backup decrypts to
the same document as Python's export_backup of the same database (generated_at aside), and Python
restores the Rust-made token. Usage: python3 rust/harness/backup_crosscheck.py <rust-base-url>"""

import json
import sys
from pathlib import Path

import requests

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1]))

from hookwise import create_app  # noqa: E402
from hookwise.services.backups import BACKUP_PURPOSE_PREFIX, export_backup, parse_backup, restore_backup  # noqa: E402
from hookwise.utils import get_fernet  # noqa: E402

cookies = json.loads((HERE / "cookies.json").read_text())
r = requests.get(sys.argv[1] + "/admin/backup", headers={"Cookie": cookies["admin"]["cookie"], "User-Agent": "hookwise-harness/1"})
assert r.status_code == 200, r.status_code
rust_plain = get_fernet().decrypt(r.content)
app = create_app()
with app.app_context():
    py_plain = get_fernet().decrypt(export_backup())
    strip = lambda b: {k: v for k, v in json.loads(b[len(BACKUP_PURPOSE_PREFIX):]).items() if k != "generated_at"}  # noqa: E731
    assert rust_plain.startswith(BACKUP_PURPOSE_PREFIX)
    assert strip(rust_plain) == strip(py_plain), "documents differ"
    # Byte-level: same serialisation once generated_at is equal.
    rust_doc = json.loads(rust_plain[len(BACKUP_PURPOSE_PREFIX):])
    py_doc = json.loads(py_plain[len(BACKUP_PURPOSE_PREFIX):])
    py_doc["generated_at"] = rust_doc["generated_at"]
    assert rust_plain[len(BACKUP_PURPOSE_PREFIX):] == json.dumps(py_doc, separators=(",", ":"), sort_keys=True).encode()
    print("restored by Python:", restore_backup(parse_backup(r.content)))
print("backup cross-check OK")
