//! Rows the Rust side reads and writes, under the table names Flask-SQLAlchemy chose.

use chrono::{NaiveDateTime, Utc};
use sqlx::{FromRow, PgExecutor};

#[derive(Debug, Clone, FromRow)]
pub struct User {
    pub id: String,
    pub username: String,
    pub password_hash: String,
    pub otp_secret: Option<String>,
    pub is_2fa_enabled: bool,
    pub role: Option<String>,
    pub created_at: Option<NaiveDateTime>,
    pub auth_source: Option<String>,
    pub entra_tid: Option<String>,
    pub entra_oid: Option<String>,
    pub upn: Option<String>,
    pub is_active: Option<bool>,
    pub last_login_at: Option<NaiveDateTime>,
    pub entra_role: Option<String>,
    pub entra_role_synced_at: Option<NaiveDateTime>,
    pub is_override_active: bool,
    pub override_role: Option<String>,
}

pub const USER_COLUMNS: &str = "id, username, password_hash, otp_secret, is_2fa_enabled, role, created_at, auth_source, entra_tid, \
     entra_oid, upn, is_active, last_login_at, entra_role, entra_role_synced_at, is_override_active, override_role";

impl User {
    /// `aktiv`: NULL counts as active.
    pub fn aktiv(&self) -> bool {
        self.is_active != Some(false)
    }
    /// `quelle`.
    pub fn quelle(&self) -> String {
        self.auth_source
            .clone()
            .unwrap_or_else(|| "local".into())
            .to_lowercase()
    }

    pub async fn get(db: impl PgExecutor<'_>, id: &str) -> sqlx::Result<Option<User>> {
        sqlx::query_as::<_, User>(sqlx::AssertSqlSafe(format!(
            "SELECT {USER_COLUMNS} FROM \"user\" WHERE id = $1"
        )))
        .bind(id)
        .fetch_optional(db)
        .await
    }

    pub async fn by_username(
        db: impl PgExecutor<'_>,
        username: &str,
    ) -> sqlx::Result<Option<User>> {
        sqlx::query_as::<_, User>(sqlx::AssertSqlSafe(format!(
            "SELECT {USER_COLUMNS} FROM \"user\" WHERE username = $1 LIMIT 1"
        )))
        .bind(username)
        .fetch_optional(db)
        .await
    }
}

/// `datetime.now(timezone.utc)` as stored in a naive `timestamp` column.
pub fn now_naive() -> NaiveDateTime {
    Utc::now().naive_utc()
}

pub fn new_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

/// `log_audit(action, config_id, details)` with the identity the request carries.
pub async fn insert_audit(
    db: impl PgExecutor<'_>,
    user: &str,
    action: &str,
    config_id: Option<&str>,
    details: Option<&str>,
) -> sqlx::Result<()> {
    sqlx::query("INSERT INTO audit_log (id, config_id, action, \"user\", details, created_at) VALUES ($1, $2, $3, $4, $5, $6)")
        .bind(new_id())
        .bind(config_id)
        .bind(action)
        .bind(user)
        .bind(details)
        .bind(now_naive())
        .execute(db)
        .await?;
    Ok(())
}
