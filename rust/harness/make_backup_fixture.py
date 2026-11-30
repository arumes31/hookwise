"""Write fixtures/python-backup.hwbackup: a configuration backup made by the Python app from the seeded
fixture (run after seed.py, in the harness toolbox). The Rust unit tests and restore cases use it to prove
that a Python backup restores in Rust. The plaintext goes next to it for the unit test to compare."""

import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1]))

from hookwise import create_app  # noqa: E402
from hookwise.services.backups import BACKUP_PURPOSE_PREFIX, export_backup  # noqa: E402
from hookwise.utils import get_fernet  # noqa: E402

app = create_app()
with app.app_context():
    token = export_backup()
(HERE / "fixtures").mkdir(exist_ok=True)
(HERE / "fixtures" / "python-backup.hwbackup").write_bytes(token)
plain = get_fernet().decrypt(token)
assert plain.startswith(BACKUP_PURPOSE_PREFIX)
(HERE / "fixtures" / "python-backup.json").write_bytes(plain[len(BACKUP_PURPOSE_PREFIX):])
print(len(token), "bytes")
