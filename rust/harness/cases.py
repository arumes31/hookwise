"""HTTP cases for record/replay, collected from cases/*.py (one file per ported module).

Each module file defines CASES. Names sort in send order across all files (state carries across
requests in one run), so each module keeps to its number range (see rust/core/PORTING.md).
Keys: name, method, path, as (fixture user whose cookie is sent), headers, json | form | body,
csrf (default: on for non-GET).
"""

import importlib.util
import os
from pathlib import Path

A = "cfg-alpha-0000000000000000000000000000000000000000000000000001"
B = "cfg-bravo-0000000000000000000000000000000000000000000000000002"

# HARNESS_CASES: another case directory or a single case file (rust/harness/profiles/<name>.py).
_src = Path(__file__).resolve().parent / os.environ.get("HARNESS_CASES", "cases")
CASES = []
for _file in sorted(_src.glob("*.py")) if _src.is_dir() else [_src]:
    _spec = importlib.util.spec_from_file_location(f"cases_{_file.stem}", _file)
    _mod = importlib.util.module_from_spec(_spec)
    _spec.loader.exec_module(_mod)
    CASES.extend(_mod.CASES)
CASES.sort(key=lambda c: c["name"])
_names = [c["name"] for c in CASES]
assert len(_names) == len(set(_names)), "duplicate case names"
