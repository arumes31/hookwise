"""Helpers for migrate-check.sh: seed a database at an Alembic revision, and print its rows.

  python3 -I migrate_check.py seed <db> <scenario>   rows (and pre-existing objects) the later migrations act on
  python3 -I migrate_check.py rows <db>              every table's rows, sorted; Fernet values as fernet(<plaintext>)

Fernet ciphertext is random, so it is the only thing shown decrypted; nothing else is masked.
"""

import os
import sys

import psycopg2
from cryptography.fernet import Fernet, InvalidToken

FERNET = Fernet(os.environ["ENCRYPTION_KEY"].encode())
ENCRYPTED = FERNET.encrypt(b"already-encrypted").decode()
LONG = "r" * 90  # request ids longer than the 75 characters a6c1d9e2f4b7 keeps

CONFIG = "INSERT INTO webhook_config (id, name, bearer_token) VALUES ('{id}', '{id}', '{token}')"
LOG = (
    "INSERT INTO webhook_log (id, config_id, request_id, payload, status, created_at) "
    "VALUES ('{id}', '{config}', '{request}', '{{}}', 'processed', {created})"
)
USER = (
    'INSERT INTO "user" (id, username, password_hash, otp_secret) '
    "VALUES ('{id}', '{id}', 'pbkdf2:sha256:1$x$y', {otp})"
)


def base() -> list[str]:
    return [
        CONFIG.format(id="cfg-a", token="plain-token-a"),
        CONFIG.format(id="cfg-b", token="plain-token-b"),
        LOG.format(id="log-1", config="cfg-a", request="req-1", created="'2026-01-01 00:00:00'"),
        LOG.format(id="log-2", config="cfg-b", request="req-1", created="NULL"),
        "INSERT INTO audit_log (id, config_id, action, details) VALUES ('aud-1', 'cfg-a', 'create', 'x')",
    ]


def users(encrypted: bool = True) -> list[str]:
    plain = [
        USER.format(id="u-plain", otp="'JBSWY3DPEHPK3PXP'"),
        USER.format(id="u-spaced", otp="' jbswy3dpehpk3pxp '"),
        USER.format(id="u-none", otp="NULL"),
    ]
    # A Fernet token only fits once 4bd1a6b2c3d4 widened otp_secret to 256 characters.
    return plain + [USER.format(id="u-enc", otp=f"'{ENCRYPTED}'")] if encrypted else plain


SCENARIOS = {
    "base": base,
    # db.create_all() made "user" before d3e4f5g6h7i8 ran.
    "precreated-user": lambda: base()
    + [
        'CREATE TABLE "user" (id VARCHAR(36) NOT NULL, username VARCHAR(100) NOT NULL, '
        "password_hash VARCHAR(256) NOT NULL, otp_secret VARCHAR(32), "
        "is_2fa_enabled BOOLEAN DEFAULT 'false' NOT NULL, role VARCHAR(20), "
        "created_at TIMESTAMP WITHOUT TIME ZONE, PRIMARY KEY (id), UNIQUE (username))",
        USER.format(id="u-early", otp="'JBSWY3DPEHPK3PXP'"),
    ],
    # 3f8d9c123abc finds its column already there.
    "stale-column": lambda: base() + ["ALTER TABLE webhook_config ADD COLUMN last_stale_alert_at TIMESTAMP"],
    # 9a2d4f6e8b1c finds part of its schema already there.
    "partial-lifecycle": lambda: base()
    + [
        "ALTER TABLE webhook_config ADD COLUMN bearer_token_last4 VARCHAR(4)",
        "ALTER TABLE webhook_log ADD COLUMN replay_of_log_id VARCHAR(36)",
        "ALTER TABLE webhook_log ADD CONSTRAINT replay_fk_custom FOREIGN KEY (replay_of_log_id) REFERENCES webhook_log (id)",
        "CREATE TABLE endpoint_tag (id VARCHAR(36) NOT NULL, name VARCHAR(64) NOT NULL, "
        "created_at TIMESTAMP NOT NULL, PRIMARY KEY (id), UNIQUE (name))",
        "CREATE INDEX ix_endpoint_tag_name ON endpoint_tag (name)",
        "INSERT INTO endpoint_tag VALUES ('tag-1', 'prod', '2026-01-01')",
    ],
    "lifecycle-rows": lambda: base()
    + users(encrypted=False)
    + [
        "INSERT INTO endpoint_tag VALUES ('tag-1', 'prod', '2026-01-01')",
        "INSERT INTO user_preference (id, user_id, created_at, updated_at) VALUES ('p-1', 'u-plain', '2026-01-01', '2026-01-01')",
    ],
    # a6c1d9e2f4b7: endpoint secrets in every state, and duplicate request ids to rename.
    "endpoint-secrets": lambda: [
        CONFIG.format(id="cfg-a", token="plain-token-a"),
        CONFIG.format(id="cfg-b", token=ENCRYPTED),
        CONFIG.format(id="cfg-c", token=""),
        "UPDATE webhook_config SET hmac_secret = 'plain-hmac' WHERE id = 'cfg-b'",
        "UPDATE webhook_config SET hmac_secret = '' WHERE id = 'cfg-a'",
        LOG.format(id="log-1", config="cfg-a", request=LONG, created="'2026-01-02'"),
        LOG.format(id="log-2", config="cfg-a", request=LONG, created="'2026-01-01'"),
        LOG.format(id="log-3", config="cfg-a", request=LONG, created="NULL"),
        LOG.format(id="log-4", config="cfg-b", request=LONG, created="'2026-01-01'"),
        LOG.format(id="log-5", config="cfg-b", request="short", created="'2026-01-01'"),
        LOG.format(id="log-6", config="cfg-b", request="short", created="'2026-01-01'"),
    ],
    # c8e3f1a2b5d6: OTP seeds in every state.
    "otp-secrets": lambda: base() + users(),
    # c8e3f1a2b5d6 must refuse a seed that is neither Fernet nor Base32 (both tools stop at a6c1d9e2f4b7).
    "bad-otp": lambda: [USER.format(id="u-bad", otp="'not base32!'")],
    # d9f1a7c4e2b6 after the RBAC schema bridge added its columns (migrate-check.sh runs the bridge first).
    "entra-users": lambda: base()
    + users()
    + [
        "UPDATE \"user\" SET auth_source = 'Entra' WHERE id IN ('u-plain', 'u-enc')",
        "UPDATE \"user\" SET entra_role = 'operator' WHERE id = 'u-enc'",
    ],
    "entra-users-no-epoch": lambda: SCENARIOS["entra-users"]() + ["DELETE FROM rbac_meta"],
    "mappings": lambda: base()
    + [
        "INSERT INTO global_mapping (id, tenant_value, company_id) VALUES ('m-1', 'contoso', 'C1')",
        "INSERT INTO global_mapping (id, tenant_value, company_id) VALUES ('m-2', 'fabrikam', 'C2')",
    ],
    "deliveries": lambda: base()
    + ["INSERT INTO customer_webhook (id, name, config_id, company_id, target_url, score_path, minimum_score, is_enabled, created_at) "
       "VALUES ('cw-1', 'n', 'cfg-a', 'C1', 'https://x.invalid', 'score', 1.5, true, '2026-01-01')"]
    + [
        "INSERT INTO customer_webhook_delivery (id, webhook_id, event_key, payload, status, attempts, next_attempt_at, created_at) "
        f"VALUES ('d-{s}', 'cw-1', 'e-{s}', '{{\"k\": 1}}', '{s}', 1, '2026-01-01', '2026-01-01')"
        for s in ("pending", "delivered", "failed", "cancelled", "retrying")
    ],
}


def connect(db: str):
    return psycopg2.connect(dbname=db)


def seed(db: str, scenario: str) -> None:
    with connect(db) as conn, conn.cursor() as cur:
        for sql in SCENARIOS[scenario]():
            cur.execute(sql)


def show(value: object) -> str:
    if value is None:
        return r"\N"
    text = value.isoformat(sep=" ") if hasattr(value, "isoformat") else str(value)
    if text.startswith("gAAAA"):
        try:
            text = "fernet(" + FERNET.decrypt(text.encode()).decode() + ")"
        except InvalidToken:
            pass
    return text.replace("\t", r"\t").replace("\n", r"\n")


def rows(db: str) -> None:
    with connect(db) as conn, conn.cursor() as cur:
        cur.execute("SELECT tablename FROM pg_tables WHERE schemaname = 'public' ORDER BY 1")
        for (table,) in cur.fetchall():
            cur.execute(f'SELECT * FROM "{table}"')
            print(f"## {table}: " + "\t".join(d[0] for d in cur.description))
            for row in sorted("\t".join(show(v) for v in r) for r in cur.fetchall()):
                print(row)


if __name__ == "__main__":
    if sys.argv[1] == "seed":
        seed(sys.argv[2], sys.argv[3])
    else:
        rows(sys.argv[2])
