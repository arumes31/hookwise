"""Print every table's rows in a stable form for record/replay.

Volatile values are masked before sorting, so row order does not depend on random ids:
UUIDs -> <uuid>, timestamps -> <ts>, random endpoint ids -> <endpoint-id>, a bearer_token_last4 that matches its token -> <last4-ok>,
tag links -> tag(<name>). Fernet ciphertext is decrypted with ENCRYPTION_KEY and shown as
fernet(<plaintext>), so a value encrypted wrongly is a difference even though ciphertext is random.
"""

import os
import re

import psycopg2
from cryptography.fernet import Fernet, InvalidToken

UUID = re.compile(r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}")
TS = re.compile(r"\d{4}-\d{2}-\d{2}[ T]\d{2}:\d{2}:\d{2}(\.\d+)?([+-]\d{2}(:?\d{2})?|Z)?")
# Replayed request ids embed the epoch and 8 random hex digits: replay_<epoch>_<hex>_<original>.
REPLAY_ID = re.compile(r"\breplay_\d{9,11}_[0-9a-f]{8}")
FERNET_TOKEN = re.compile(r"^gAAAAA[A-Za-z0-9_\-=]+$")
ENDPOINT_ID = re.compile(r"^[A-Za-z0-9_-]{64}$")
HEX64 = re.compile(r"^[0-9a-f]{64}$")
fernet = Fernet(os.environ["ENCRYPTION_KEY"].encode())


def show(value: object) -> str:
    if value is None:
        return r"\N"
    text = value.isoformat(sep=" ") if hasattr(value, "isoformat") else str(value)
    if ENDPOINT_ID.match(text) and not text.startswith("cfg-") and not HEX64.match(text):
        return "<endpoint-id>"  # token_urlsafe(48) id of an endpoint a case created
    if FERNET_TOKEN.match(text):
        try:
            text = "fernet(" + fernet.decrypt(text.encode()).decode("utf-8", "backslashreplace") + ")"
        except InvalidToken:
            text = "fernet(<undecryptable>)"
    return TS.sub("<ts>", UUID.sub("<uuid>", REPLAY_ID.sub("replay_<epoch>_<hex>", text))).replace("\t", r"\t").replace("\n", r"\n")


def main() -> None:
    conn = psycopg2.connect("")
    cur = conn.cursor()
    cur.execute("select tablename from pg_tables where schemaname='public' order by 1")
    tables = [t for (t,) in cur.fetchall()]
    tag_names = {}
    if "endpoint_tag" in tables:
        cur.execute("select id, name from endpoint_tag")
        tag_names = dict(cur.fetchall())
    for table in tables:
        print(f"## table {table}")
        cur.execute(f'select * from "{table}"')
        cols = [d[0] for d in cur.description]
        rows = [list(r) for r in cur.fetchall()]
        for r in rows:
            if table == "webhook_config" and r[cols.index("bearer_token_last4")]:
                # Random tokens are wildcarded; still prove the last4 hint belongs to the token.
                tok, i = r[cols.index("bearer_token")], cols.index("bearer_token_last4")
                try:
                    if fernet.decrypt(tok.encode()).decode().endswith(r[i]):
                        r[i] = "<last4-ok>"
                except InvalidToken:
                    pass
            if table == "endpoint_tag_association":
                r[1] = f"tag({tag_names.get(r[1], r[1])})"  # tag ids are random uuids; show which tag
        for row in sorted("\t".join(show(v) for v in r) for r in rows):
            print(row)
    conn.close()


if __name__ == "__main__":
    main()
