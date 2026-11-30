"""Print every table's rows in a stable form for record/replay.

Volatile values are masked before sorting, so row order does not depend on random ids:
UUIDs -> <uuid>, timestamps -> <ts>. Fernet ciphertext is decrypted with ENCRYPTION_KEY and shown as
fernet(<plaintext>), so a value encrypted wrongly is a difference even though ciphertext is random.
"""

import os
import re

import psycopg2
from cryptography.fernet import Fernet, InvalidToken

UUID = re.compile(r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}")
TS = re.compile(r"\d{4}-\d{2}-\d{2}[ T]\d{2}:\d{2}:\d{2}(\.\d+)?([+-]\d{2}(:?\d{2})?|Z)?")
FERNET_TOKEN = re.compile(r"^gAAAAA[A-Za-z0-9_\-=]+$")
fernet = Fernet(os.environ["ENCRYPTION_KEY"].encode())


def show(value: object) -> str:
    if value is None:
        return r"\N"
    text = value.isoformat(sep=" ") if hasattr(value, "isoformat") else str(value)
    if FERNET_TOKEN.match(text):
        try:
            text = "fernet(" + fernet.decrypt(text.encode()).decode("utf-8", "backslashreplace") + ")"
        except InvalidToken:
            text = "fernet(<undecryptable>)"
    return TS.sub("<ts>", UUID.sub("<uuid>", text)).replace("\t", r"\t").replace("\n", r"\n")


def main() -> None:
    conn = psycopg2.connect("")
    cur = conn.cursor()
    cur.execute("select tablename from pg_tables where schemaname='public' order by 1")
    for (table,) in cur.fetchall():
        print(f"## table {table}")
        cur.execute(f'select * from "{table}"')
        for row in sorted("\t".join(show(v) for v in r) for r in cur.fetchall()):
            print(row)
    conn.close()


if __name__ == "__main__":
    main()
