//! The Alembic revisions in `migrations/versions` as plain SQL (ADR-006), applied with Alembic's own
//! `alembic_version` bookkeeping, so a database at any revision made by the Python app upgrades in place
//! and a fresh one ends up with the schema `flask db upgrade` builds (proved by the harness migrate-check at tag `python-oracle`, ADR-006).

use std::collections::HashSet;

use anyhow::{Context, Result, anyhow, bail};
use sqlx::{PgConnection, PgPool, Row};

/// The revision this code expects; `ensure_head` refuses any other (ADR-002).
pub const HEAD: &str = "e9a1b3c5d7f9";

/// The lock `migrations/env.py` takes, so Rust and Python migrators never run at the same time.
const LOCK_KEY: i64 = 0x484F_4F4B_4442;

macro_rules! rev {
    ($file:literal, $rev:literal, [$($parent:literal),*]) => {
        ($rev, &[$($parent),*], include_str!(concat!("../migrations/", $file, "_", $rev, ".sql")))
    };
}

/// (revision, down_revisions, SQL) in the order Alembic applies them to an empty database.
pub const REVISIONS: &[(&str, &[&str], &str)] = &[
    rev!("01", "8ed2564b4bb6", []),
    rev!("02", "a1b2c3d4e5f6", ["8ed2564b4bb6"]),
    rev!("03", "c2d3e4f5g6h7", ["a1b2c3d4e5f6"]),
    rev!("04", "d3e4f5g6h7i8", ["c2d3e4f5g6h7"]),
    rev!("05", "aa0069cc86c2", ["d3e4f5g6h7i8"]),
    rev!("06", "f3d1f91804f7", ["aa0069cc86c2"]),
    rev!("07", "fb8dcb0fbd26", ["f3d1f91804f7"]),
    rev!("08", "2a87581868f5", ["fb8dcb0fbd26"]),
    rev!("09", "13be59e49f08", ["2a87581868f5"]),
    rev!("10", "e5f6a7b8c9d0", ["13be59e49f08"]),
    rev!("11", "f3a1d2c6e5b4", ["e5f6a7b8c9d0"]),
    rev!("12", "b7c8d9e0f1a2", ["f3a1d2c6e5b4"]),
    rev!("13", "e7d4f6c5b2a1", ["b7c8d9e0f1a2"]),
    rev!("14", "4f9e6d8c9a3b", ["13be59e49f08"]),
    rev!("15", "49f76b520c64", ["4f9e6d8c9a3b", "e7d4f6c5b2a1"]),
    rev!("16", "7d1b333a4362", ["49f76b520c64"]),
    rev!("17", "28b844700e7a", ["7d1b333a4362"]),
    rev!("18", "3f8d9c123abc", ["28b844700e7a"]),
    rev!("19", "c4e5f6a7b8c9", ["3f8d9c123abc"]),
    rev!("20", "9a2d4f6e8b1c", ["c4e5f6a7b8c9"]),
    rev!("21", "4bd1a6b2c3d4", ["9a2d4f6e8b1c"]),
    rev!("22", "a6c1d9e2f4b7", ["4bd1a6b2c3d4"]),
    rev!("23", "c8e3f1a2b5d6", ["a6c1d9e2f4b7"]),
    rev!("24", "9a4b7c1d2e3f", ["c8e3f1a2b5d6"]),
    rev!("25", "5c8d2e9f1a4b", ["9a4b7c1d2e3f"]),
    rev!("26", "6b4e2d1f9a7c", ["5c8d2e9f1a4b"]),
    rev!("27", "d9f1a7c4e2b6", ["6b4e2d1f9a7c"]),
    rev!("28", "e4b7c1d9a2f6", ["d9f1a7c4e2b6"]),
    rev!("29", "a7d3e5f9b1c4", ["e4b7c1d9a2f6"]),
    rev!("30", "b4e2c7a9d1f3", ["a7d3e5f9b1c4"]),
    rev!("31", "c9a7b2e4d6f8", ["b4e2c7a9d1f3"]),
    rev!("32", "d7f3a9b2c5e1", ["c9a7b2e4d6f8"]),
    rev!("33", "e8b4c2d6f9a3", ["d7f3a9b2c5e1"]),
    rev!("34", "f2a8c4d6e9b1", ["e8b4c2d6f9a3"]),
    rev!("35", "a8c2d4e6f901", ["f2a8c4d6e9b1"]),
    rev!("36", "b6d8e0f2a4c6", ["a8c2d4e6f901"]),
    rev!("37", "c7e9f1a3b5d7", ["b6d8e0f2a4c6"]),
    rev!("38", "d8f0a2b4c6e8", ["c7e9f1a3b5d7"]),
    rev!("39", "e9a1b3c5d7f9", ["d8f0a2b4c6e8"]),
];

/// The rows of `alembic_version` (one per head; two while the 13be59e49f08 fork is half applied).
async fn heads(conn: &mut PgConnection) -> Result<Vec<String>> {
    let exists: bool = sqlx::query_scalar("SELECT to_regclass('alembic_version') IS NOT NULL")
        .fetch_one(&mut *conn)
        .await?;
    if !exists {
        return Ok(Vec::new());
    }
    let mut rows: Vec<String> = sqlx::query_scalar("SELECT version_num FROM alembic_version")
        .fetch_all(&mut *conn)
        .await?;
    rows.sort();
    Ok(rows)
}

/// Revisions already applied: every head and all of its ancestors. An unknown head is an error, as in Alembic.
fn applied(heads: &[String]) -> Result<HashSet<&'static str>> {
    let mut done = HashSet::new();
    let mut todo: Vec<&str> = heads.iter().map(String::as_str).collect();
    while let Some(r) = todo.pop() {
        let (rev, parents, _) = REVISIONS
            .iter()
            .find(|(rev, _, _)| *rev == r)
            .ok_or_else(|| anyhow!("Can't locate revision identified by '{r}': the database is newer than this HookWise build"))?;
        if done.insert(*rev) {
            todo.extend(parents.iter());
        }
    }
    Ok(done)
}

/// The revision in `alembic_version`; None for an empty database, comma-joined while two heads exist.
pub async fn current(db: &PgPool) -> Result<Option<String>> {
    let rows = heads(&mut *db.acquire().await?).await?;
    Ok((!rows.is_empty()).then(|| rows.join(",")))
}

/// Errors unless the database is exactly at `HEAD` (ADR-002).
pub async fn ensure_head(db: &PgPool) -> Result<()> {
    match current(db).await? {
        Some(rev) if rev == HEAD => Ok(()),
        Some(rev) => bail!(
            "database schema is at revision {rev}, this build needs {HEAD}; run the migrate command"
        ),
        None => bail!(
            "database schema is empty, this build needs revision {HEAD}; run the migrate command"
        ),
    }
}

/// Applies every revision after the current one in a single transaction under env.py's advisory
/// lock, as Alembic did: a failing revision leaves the database at the revision it started from.
pub async fn upgrade(db: &PgPool) -> Result<()> {
    upgrade_to(db, HEAD).await
}

/// `upgrade` that stops after revision `target` (tests seed data at older revisions).
async fn upgrade_to(db: &PgPool, target: &str) -> Result<()> {
    let mut tx = db.begin().await?;
    sqlx::query("SELECT pg_advisory_xact_lock($1)")
        .bind(LOCK_KEY)
        .execute(&mut *tx)
        .await?;
    let current = heads(&mut tx).await?;
    let done = applied(&current)?;
    let mut table: bool = sqlx::query_scalar("SELECT to_regclass('alembic_version') IS NOT NULL")
        .fetch_one(&mut *tx)
        .await?;
    for (rev, parents, sql) in REVISIONS {
        if done.contains(rev) {
            continue;
        }
        tracing::info!("Running upgrade {} -> {rev}", parents.join(", "));
        if !table {
            sqlx::raw_sql("CREATE TABLE alembic_version (version_num VARCHAR(32) NOT NULL, CONSTRAINT alembic_version_pkc PRIMARY KEY (version_num))")
                .execute(&mut *tx)
                .await?;
            table = true;
        }
        match *rev {
            "a6c1d9e2f4b7" => encrypt_endpoint_secrets(&mut tx).await?,
            "c8e3f1a2b5d6" => encrypt_legacy_otp_secrets(&mut tx).await?,
            _ => {}
        }
        sqlx::raw_sql(sqlx::AssertSqlSafe(*sql))
            .execute(&mut *tx)
            .await
            .with_context(|| format!("revision {rev}"))?;
        // Alembic's bookkeeping: the parents stop being heads, the revision becomes one.
        sqlx::query("DELETE FROM alembic_version WHERE version_num = ANY($1)")
            .bind(*parents)
            .execute(&mut *tx)
            .await?;
        sqlx::query("INSERT INTO alembic_version (version_num) VALUES ($1)")
            .bind(*rev)
            .execute(&mut *tx)
            .await?;
        if *rev == target {
            break;
        }
    }
    tx.commit().await?;
    Ok(())
}

/// Creates or updates the role the app works as: it reads and writes rows, owns nothing and is no
/// superuser, so an SQL injection could not reach the server's files or programs.
pub async fn ensure_app_role(db: &PgPool, role: &str, password: &str) -> Result<()> {
    let mut tx = db.begin().await?;
    // Web, worker and beat start together; two of them changing the same role would fail.
    sqlx::query("SELECT pg_advisory_xact_lock($1)")
        .bind(LOCK_KEY)
        .execute(&mut *tx)
        .await?;
    let superuser: Option<bool> =
        sqlx::query_scalar("SELECT rolsuper FROM pg_roles WHERE rolname = $1")
            .bind(role)
            .fetch_optional(&mut *tx)
            .await?;
    let create = match superuser {
        Some(true) => bail!("DATABASE_APP_USER names a superuser ({role}); use another role name"),
        Some(false) => "",
        None => "CREATE ROLE %1$I;",
    };
    // These statements take no bind parameters, so the server quotes the values itself.
    let sql: String = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT format('{create} ALTER ROLE %1$I LOGIN PASSWORD %2$L; \
         GRANT USAGE ON SCHEMA public TO %1$I; \
         GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA public TO %1$I; \
         GRANT USAGE, SELECT, UPDATE ON ALL SEQUENCES IN SCHEMA public TO %1$I', $1::text, $2::text)"
    )))
    .bind(role)
    .bind(password)
    .fetch_one(&mut *tx)
    .await?;
    sqlx::raw_sql(sqlx::AssertSqlSafe(sql))
        .execute(&mut *tx)
        .await
        .context("database role of the app")?;
    tx.commit().await?;
    Ok(())
}

/// The migrations' own `Fernet(os.environ["ENCRYPTION_KEY"])`: unlike `crypto::fernet`, no published-key check.
fn migration_fernet(what: &str) -> Result<fernet::Fernet> {
    let key = std::env::var("ENCRYPTION_KEY").unwrap_or_default();
    if key.is_empty() {
        bail!("ENCRYPTION_KEY is required to migrate stored {what}");
    }
    crate::crypto::fernet_from_key(&key).ok_or_else(|| {
        anyhow!("Invalid ENCRYPTION_KEY: Fernet key must be 32 url-safe base64-encoded bytes.")
    })
}

/// a6c1d9e2f4b7 `_encrypt_existing_secrets`: encrypt plaintext bearer tokens and HMAC secrets.
async fn encrypt_endpoint_secrets(conn: &mut PgConnection) -> Result<()> {
    let rows = sqlx::query("SELECT id, bearer_token, hmac_secret FROM webhook_config")
        .fetch_all(&mut *conn)
        .await?;
    if rows.is_empty() {
        return Ok(());
    }
    let fernet = migration_fernet("endpoint secrets")?;
    for row in rows {
        let id: String = row.try_get("id")?;
        let mut updates: [Option<String>; 2] = [None, None];
        for (slot, field) in updates.iter_mut().zip(["bearer_token", "hmac_secret"]) {
            let value: Option<String> = row.try_get(field)?;
            let Some(value) = value.filter(|v| !v.is_empty()) else {
                continue;
            };
            if crate::crypto::fernet_decrypt(&fernet, &value).is_none() {
                if value.starts_with("gAAAA") {
                    bail!(
                        "Stored {field} for endpoint {id} cannot be decrypted; restore the ENCRYPTION_KEY used when it was created"
                    );
                }
                *slot = Some(fernet.encrypt(value.as_bytes()));
            }
        }
        if updates.iter().any(Option::is_some) {
            let [bearer_token, hmac_secret] = updates;
            sqlx::query("UPDATE webhook_config SET bearer_token = COALESCE($1, bearer_token), hmac_secret = COALESCE($2, hmac_secret) WHERE id = $3")
                .bind(bearer_token)
                .bind(hmac_secret)
                .bind(&id)
                .execute(&mut *conn)
                .await?;
        }
    }
    Ok(())
}

/// c8e3f1a2b5d6 `_is_legacy_otp_secret`: a Base32 seed `base64.b32decode(..., casefold=True)` accepts.
fn is_legacy_otp_secret(value: &str) -> bool {
    // str.strip() also strips the ASCII separators \x1c-\x1f, which char::is_whitespace does not.
    let normalized = value
        .trim_matches(|c: char| c.is_whitespace() || ('\x1c'..='\x1f').contains(&c))
        .to_uppercase();
    let len = normalized.chars().count();
    if !(16..=128).contains(&len)
        || !normalized
            .chars()
            .all(|c| "ABCDEFGHIJKLMNOPQRSTUVWXYZ234567=".contains(c))
    {
        return false;
    }
    let padded = format!("{normalized}{}", "=".repeat((8 - len % 8) % 8));
    let digits = padded.trim_end_matches('=');
    let padchars = padded.len() - digits.len();
    !digits.is_empty() && !digits.contains('=') && [0, 1, 3, 4, 6].contains(&padchars)
}

/// c8e3f1a2b5d6 `upgrade`: encrypt plaintext OTP seeds; undecryptable tokens and junk abort the migration.
async fn encrypt_legacy_otp_secrets(conn: &mut PgConnection) -> Result<()> {
    let rows = sqlx::query(r#"SELECT id, otp_secret FROM "user" WHERE otp_secret IS NOT NULL"#)
        .fetch_all(&mut *conn)
        .await?;
    if rows.is_empty() {
        return Ok(());
    }
    let fernet = migration_fernet("OTP secrets")?;
    for row in rows {
        let id: String = row.try_get("id")?;
        let value: String = row.try_get("otp_secret")?;
        if crate::crypto::fernet_decrypt(&fernet, &value).is_some() {
            continue;
        }
        if value.starts_with("gAAAA") {
            bail!(
                "Stored OTP secret for user {id} cannot be decrypted; restore the ENCRYPTION_KEY used when 2FA was enabled"
            );
        }
        if !is_legacy_otp_secret(&value) {
            bail!("Stored OTP secret for user {id} is not a valid legacy Base32 seed");
        }
        sqlx::query(r#"UPDATE "user" SET otp_secret = $1 WHERE id = $2"#)
            .bind(fernet.encrypt(value.as_bytes()))
            .bind(&id)
            .execute(&mut *conn)
            .await?;
    }
    Ok(())
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A new, empty database on the server of `url`, for one test; `drop_scratch_db` removes it.
    pub(crate) async fn scratch_db(url: &str, prefix: &str) -> PgPool {
        let admin = PgPool::connect(url).await.unwrap();
        let name = format!("{prefix}_{}", std::process::id());
        for sql in [
            format!("DROP DATABASE IF EXISTS {name}"),
            format!("CREATE DATABASE {name}"),
        ] {
            sqlx::raw_sql(sqlx::AssertSqlSafe(sql))
                .execute(&admin)
                .await
                .unwrap();
        }
        let opts: sqlx::postgres::PgConnectOptions = url.parse().unwrap();
        PgPool::connect_with(opts.database(&name)).await.unwrap()
    }

    pub(crate) async fn drop_scratch_db(url: &str, db: PgPool) {
        let opts = db.connect_options();
        db.close().await;
        let admin = PgPool::connect(url).await.unwrap();
        let name = opts.get_database().unwrap();
        sqlx::raw_sql(sqlx::AssertSqlSafe(format!("DROP DATABASE {name}")))
            .execute(&admin)
            .await
            .unwrap();
    }

    /// Needs `DATABASE_URL` with a superuser; skipped without it.
    #[tokio::test]
    async fn app_role_reads_and_writes_rows_only() {
        let Ok(url) = std::env::var("DATABASE_URL") else {
            return eprintln!("skipped: no DATABASE_URL");
        };
        let db = scratch_db(&url, "hookwise_role").await;
        upgrade(&db).await.unwrap();
        let role = format!("Hookwise app {}", std::process::id());
        // The second call is a restart with another SECRET_KEY.
        for _ in 0..2 {
            let password = format!("{}'%s", crate::models::new_id());
            ensure_app_role(&db, &role, &password).await.unwrap();
            let opts = (*db.connect_options()).clone();
            let app = PgPool::connect_with(opts.username(&role).password(&password))
                .await
                .unwrap();
            ensure_head(&app).await.unwrap();
            sqlx::query(
                "INSERT INTO rbac_role (id, key, name, is_builtin) VALUES ('t', 't', 't', false)",
            )
            .execute(&app)
            .await
            .unwrap();
            sqlx::query("DELETE FROM rbac_role WHERE id = 't'")
                .execute(&app)
                .await
                .unwrap();
            for refused in [
                "CREATE TABLE x (id int)",
                "DROP TABLE rbac_role",
                "COPY rbac_role TO PROGRAM 'true'",
                "SELECT pg_read_file('/etc/passwd')",
            ] {
                assert!(
                    sqlx::raw_sql(refused).execute(&app).await.is_err(),
                    "{refused}"
                );
            }
            app.close().await;
        }
        assert!(
            ensure_app_role(&db, db.connect_options().get_username(), &role)
                .await
                .is_err()
        );
        drop_scratch_db(&url, db).await;
        let admin = PgPool::connect(&url).await.unwrap();
        sqlx::raw_sql(sqlx::AssertSqlSafe(format!("DROP ROLE \"{role}\"")))
            .execute(&admin)
            .await
            .unwrap();
    }

    #[test]
    fn revisions_are_in_dependency_order_with_one_head() {
        for (i, (rev, parents, _)) in REVISIONS.iter().enumerate() {
            for p in *parents {
                assert!(
                    REVISIONS[..i].iter().any(|(r, _, _)| r == p),
                    "{rev} comes before its parent {p}"
                );
            }
        }
        let heads: Vec<_> = REVISIONS
            .iter()
            .map(|r| r.0)
            .filter(|r| !REVISIONS.iter().any(|(_, ps, _)| ps.contains(r)))
            .collect();
        assert_eq!(heads, [HEAD]);
    }

    #[test]
    fn applied_follows_both_sides_of_the_fork() {
        let one_side = applied(&["4f9e6d8c9a3b".into()]).unwrap();
        assert!(one_side.contains("13be59e49f08") && !one_side.contains("e5f6a7b8c9d0"));
        assert_eq!(applied(&[HEAD.into()]).unwrap().len(), REVISIONS.len());
        assert!(applied(&["ffffffffffff".into()]).is_err());
    }

    #[test]
    fn legacy_otp_secret_matches_python() {
        // Expected values from c8e3f1a2b5d6._is_legacy_otp_secret on Python 3.14.
        for (value, legacy) in [
            ("JBSWY3DPEHPK3PXP", true),
            (" jbswy3dpehpk3pxp\n", true),
            ("JBSWY3DPEHPK3PX", false),
            ("JBSWY3DPEHPK3PXP1", false),
            ("JBSWY3DPEHPK3PXPA", false),
            ("JBSWY3DPEHPK3PXPAB", true),
            ("JBSWY3DPEHPK3PXPABC", false),
            ("JBSWY3DPEHPK3PXPABCD", true),
            ("JBSWY3DP=HPK3PXP", false),
            ("JBSWY3DPEHPK3PX=", true),
            ("JBSWY3DPEHPK3P==", false),
            ("================", false),
            ("ıBSWY3DPEHPK3PXP", true),
            ("\x1cJBSWY3DPEHPK3PXP", true),
            ("JBSWY3DPEHPK3PXPß", true),
            ("", false),
        ] {
            assert_eq!(is_legacy_otp_secret(value), legacy, "{value:?}");
        }
    }

    /// Needs Postgres (`DATABASE_URL`, as in the harness toolbox); skipped without it.
    #[tokio::test]
    async fn ensure_head_only_accepts_head() {
        let Ok(url) = std::env::var("DATABASE_URL") else {
            return;
        };
        let db = scratch_db(&url, "hw_migrate_test").await;

        assert!(ensure_head(&db).await.is_err(), "empty database");
        upgrade(&db).await.unwrap();
        ensure_head(&db).await.unwrap();
        upgrade(&db).await.unwrap();
        assert_eq!(current(&db).await.unwrap().as_deref(), Some(HEAD));

        sqlx::query("UPDATE alembic_version SET version_num = 'b6d8e0f2a4c6'")
            .execute(&db)
            .await
            .unwrap();
        assert!(ensure_head(&db).await.is_err(), "older revision");
        sqlx::query("UPDATE alembic_version SET version_num = 'ffffffffffff'")
            .execute(&db)
            .await
            .unwrap();
        assert!(ensure_head(&db).await.is_err(), "unknown revision");
        assert!(
            upgrade(&db).await.is_err(),
            "unknown revision must not be upgraded"
        );

        drop_scratch_db(&url, db).await;
    }

    /// Revision-21 data upgraded to head with the values the Python migrations give
    /// (a6c1d9e2f4b7 `_encrypt_existing_secrets` and `_deduplicate_request_ids`, c8e3f1a2b5d6), in one
    /// transaction. Needs Postgres (`DATABASE_URL`) and `ENCRYPTION_KEY`, as set in CI; skipped without them.
    #[tokio::test]
    async fn data_migrations_from_revision_21() {
        let (Ok(url), Ok(key)) = (
            std::env::var("DATABASE_URL"),
            std::env::var("ENCRYPTION_KEY"),
        ) else {
            return;
        };
        let fernet = fernet::Fernet::new(&key).unwrap();
        let db = scratch_db(&url, "hw_migrate_data_test").await;

        upgrade_to(&db, "4bd1a6b2c3d4").await.unwrap();
        assert_eq!(current(&db).await.unwrap().as_deref(), Some("4bd1a6b2c3d4"));
        let long = "r".repeat(90);
        sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
            r#"INSERT INTO webhook_config (id, name, bearer_token, hmac_secret) VALUES
                 ('cfg-1', 'one', 'plain-token', 'plain-hmac'), ('cfg-2', 'two', 'token-2', NULL);
               INSERT INTO webhook_log (id, config_id, request_id, payload, status, created_at) VALUES
                 ('aaaaaaaa-1', 'cfg-1', '{long}', '{{}}', 'ok', '2026-01-01'),
                 ('cccccccc-3', 'cfg-1', '{long}', '{{}}', 'ok', NULL),
                 ('bbbbbbbb-2', 'cfg-1', '{long}', '{{}}', 'ok', '2026-01-02'),
                 ('dddddddd-4', 'cfg-2', '{long}', '{{}}', 'ok', '2026-01-03'),
                 ('ffffffff-6', 'cfg-1', 'short', '{{}}', 'ok', '2026-01-01'),
                 ('eeeeeeee-5', 'cfg-1', 'short', '{{}}', 'ok', '2026-01-01');
               INSERT INTO "user" (id, username, password_hash, otp_secret) VALUES
                 ('u1', 'alice', 'x', 'JBSWY3DPEHPK3PXP'), ('u2', 'bob', 'x', 'not base32!');"#
        )))
        .execute(&db)
        .await
        .unwrap();

        // c8e3f1a2b5d6 refuses the junk seed, so everything after revision 21 is rolled back.
        let err = format!("{:#}", upgrade(&db).await.unwrap_err());
        assert!(err.contains("not a valid legacy Base32 seed"), "{err}");
        assert_eq!(current(&db).await.unwrap().as_deref(), Some("4bd1a6b2c3d4"));
        let outbox: bool = sqlx::query_scalar("SELECT to_regclass('delivery_outbox') IS NOT NULL")
            .fetch_one(&db)
            .await
            .unwrap();
        assert!(!outbox, "revision a6c1d9e2f4b7 must be rolled back");
        let token: String =
            sqlx::query_scalar("SELECT bearer_token FROM webhook_config WHERE id = 'cfg-1'")
                .fetch_one(&db)
                .await
                .unwrap();
        assert_eq!(token, "plain-token");

        sqlx::query(r#"UPDATE "user" SET otp_secret = NULL WHERE id = 'u2'"#)
            .execute(&db)
            .await
            .unwrap();
        upgrade(&db).await.unwrap();
        ensure_head(&db).await.unwrap();

        let decrypt = |v: &str| String::from_utf8(fernet.decrypt(v).unwrap()).unwrap();
        let configs: Vec<(String, String, Option<String>)> =
            sqlx::query_as("SELECT id, bearer_token, hmac_secret FROM webhook_config ORDER BY id")
                .fetch_all(&db)
                .await
                .unwrap();
        assert_eq!(decrypt(&configs[0].1), "plain-token");
        assert_eq!(decrypt(configs[0].2.as_deref().unwrap()), "plain-hmac");
        assert_eq!(decrypt(&configs[1].1), "token-2");
        assert_eq!(configs[1].2, None);
        let otp: String = sqlx::query_scalar(r#"SELECT otp_secret FROM "user" WHERE id = 'u1'"#)
            .fetch_one(&db)
            .await
            .unwrap();
        assert_eq!(decrypt(&otp), "JBSWY3DPEHPK3PXP");

        // Python: f"{request_id[:75]}_dedup_{id[:8]}_{n}"[:100], n by created_at (NULL last), then id.
        let r75 = "r".repeat(75);
        let logs: Vec<(String, String)> =
            sqlx::query_as("SELECT id, request_id FROM webhook_log ORDER BY id")
                .fetch_all(&db)
                .await
                .unwrap();
        let expected: Vec<(String, String)> = [
            ("aaaaaaaa-1", long.clone()),
            ("bbbbbbbb-2", format!("{r75}_dedup_bbbbbbbb_2")),
            ("cccccccc-3", format!("{r75}_dedup_cccccccc_3")),
            ("dddddddd-4", long.clone()),
            ("eeeeeeee-5", "short".into()),
            ("ffffffff-6", "short_dedup_ffffffff_2".into()),
        ]
        .into_iter()
        .map(|(id, r)| (id.into(), r))
        .collect();
        assert_eq!(logs, expected);

        drop_scratch_db(&url, db).await;
    }
}
