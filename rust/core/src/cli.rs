//! The Flask CLI commands (commands.py), same output and exit codes as click:
//! `bootstrap-admin [--reset-password]`, `clear-cw-cache`, `rotate-encryption-key`.

use anyhow::{Result, anyhow, bail};
use base64::Engine;
use redis::AsyncCommands;
use sqlx::Row;

use crate::app::App;
use crate::crypto::{check_password_hash, generate_password_hash};

/// click's exit: (stdout lines, stderr lines, exit code).
pub struct Outcome {
    pub out: Vec<String>,
    pub err: Vec<String>,
    pub code: i32,
}

impl Outcome {
    fn ok(line: impl Into<String>) -> Outcome {
        Outcome {
            out: vec![line.into()],
            err: vec![],
            code: 0,
        }
    }
    fn error(line: impl Into<String>, code: i32) -> Outcome {
        Outcome {
            out: vec![],
            err: vec![line.into()],
            code,
        }
    }
}

/// `_init_db_data(app, reset_password=...)`: create the admin, or reset its password on request.
pub async fn init_admin(app: &App, reset_password: bool) -> Result<()> {
    let password = std::env::var("GUI_PASSWORD")
        .ok()
        .filter(|p| !p.is_empty())
        .ok_or_else(|| {
            tracing::error!("GUI_PASSWORD must be set!");
            anyhow!("GUI_PASSWORD env var is required")
        })?;
    let row =
        sqlx::query("SELECT id, password_hash FROM \"user\" WHERE username = 'admin' LIMIT 1")
            .fetch_optional(&app.db)
            .await?;
    match row {
        None => {
            sqlx::query(
                "INSERT INTO \"user\" (id, username, password_hash, is_2fa_enabled, role, created_at, auth_source, is_active, is_override_active) \
                 VALUES ($1, 'admin', $2, false, 'admin', $3, 'local', true, false)",
            )
            .bind(crate::models::new_id())
            .bind(generate_password_hash(&password))
            .bind(crate::models::now_naive())
            .execute(&app.db)
            .await?;
        }
        Some(r) if reset_password => {
            let (id, hash): (String, String) = (r.get("id"), r.get("password_hash"));
            if !check_password_hash(&hash, &password) {
                revoke_all_sessions(app, &id).await?;
                sqlx::query("UPDATE \"user\" SET password_hash = $1 WHERE id = $2")
                    .bind(generate_password_hash(&password))
                    .bind(&id)
                    .execute(&app.db)
                    .await?;
                tracing::warn!("Admin password reset to GUI_PASSWORD on explicit request.");
            }
        }
        Some(_) => {}
    }
    Ok(())
}

/// `revoke_all_user_sessions` outside a request: the account-wide marker plus every registered session.
async fn revoke_all_sessions(app: &App, user_id: &str) -> Result<()> {
    let mut r = app.redis.clone();
    let ttl = crate::user_sessions::RETENTION_SECONDS;
    let now = crate::jobs::now_f64();
    r.set_ex::<_, _, ()>(
        format!("hookwise:user-sessions-revoked-at:{user_id}"),
        crate::pyjson::float_repr(now),
        ttl,
    )
    .await?;
    r.set_ex::<_, _, ()>(
        format!("hookwise:user-sessions-revoked-by:{user_id}"),
        "-",
        ttl,
    )
    .await?;
    let set_key = format!("hookwise:user-sessions:{user_id}");
    let members: Vec<String> = r.smembers(&set_key).await?;
    for sid in members {
        let exists: bool = r.exists(format!("hookwise:user-session:{sid}")).await?;
        if exists {
            r.set_ex::<_, _, ()>(format!("hookwise:revoked-session:{sid}"), "1", ttl)
                .await?;
            r.del::<_, ()>(format!("hookwise:user-session:{sid}"))
                .await?;
        }
        r.srem::<_, _, ()>(&set_key, &sid).await?;
    }
    Ok(())
}

pub async fn bootstrap_admin(app: &App, reset_password: bool) -> Outcome {
    match init_admin(app, reset_password).await {
        Ok(()) => Outcome::ok(if reset_password {
            "Administrator password reset completed."
        } else {
            "Administrator bootstrap completed."
        }),
        Err(e) => {
            tracing::error!("Admin bootstrap failed: {e:#}");
            Outcome::error(format!("Error: {e}"), 1)
        }
    }
}

pub async fn clear_cw_cache(app: &App) -> Outcome {
    let res: redis::RedisResult<usize> = async {
        let mut r = app.redis.clone();
        let mut keys: Vec<String> = Vec::new();
        {
            let mut it = r.scan_match::<_, String>("hookwise_cw_*").await?;
            while let Some(k) = futures_util::StreamExt::next(&mut it).await {
                keys.push(k);
            }
        }
        for k in &keys {
            r.del::<_, ()>(k).await?;
        }
        Ok(keys.len())
    }
    .await;
    match res {
        Ok(n) => {
            tracing::info!("Cleared {n} ConnectWise API cache keys via CLI.");
            Outcome::ok(format!(
                "Successfully cleared {n} ConnectWise API cache keys."
            ))
        }
        Err(e) => {
            tracing::error!("Error clearing cache via CLI: {e}");
            Outcome {
                out: vec![],
                err: vec![format!("Error clearing cache: {e}")],
                code: 0,
            }
        }
    }
}

fn token_timestamp(token: &str) -> Option<u64> {
    let raw = base64::engine::general_purpose::URL_SAFE
        .decode(token)
        .ok()?;
    if raw.len() < 9 {
        return None;
    }
    Some(u64::from_be_bytes(raw[1..9].try_into().ok()?))
}

/// MultiFernet([new, old]).rotate(token): decrypt with either key, re-encrypt with the new key
/// keeping the original timestamp.
fn rotate_token(new: &fernet::Fernet, old: &fernet::Fernet, token: &str) -> Result<String> {
    let ts = token_timestamp(token).ok_or_else(|| anyhow!("InvalidToken"))?;
    let plain = new
        .decrypt(token)
        .or_else(|_| old.decrypt(token))
        .map_err(|_| anyhow!("InvalidToken"))?;
    Ok(new.encrypt_at_time(&plain, ts))
}

pub async fn rotate_encryption_key(app: &App) -> Outcome {
    let usage = |m: String| {
        Outcome::error(
            format!(
                "Usage: flask rotate-encryption-key [OPTIONS]\nTry 'flask rotate-encryption-key --help' for help.\n\nError: {m}"
            ),
            2,
        )
    };
    let Some(old_key) = std::env::var("OLD_ENCRYPTION_KEY")
        .ok()
        .filter(|k| !k.is_empty())
    else {
        return usage(
            "Set OLD_ENCRYPTION_KEY to the key the stored secrets were encrypted with.".into(),
        );
    };
    let Some(old) = fernet::Fernet::new(old_key.trim()) else {
        return usage("OLD_ENCRYPTION_KEY is not a valid Fernet key: Fernet key must be 32 url-safe base64-encoded bytes.".into());
    };
    let new = match crate::crypto::fernet() {
        Ok(f) => f,
        Err(e) => return Outcome::error(format!("Error: {e}"), 1),
    };
    let res: Result<usize> = async {
        let mut tx = app.db.begin().await?;
        let mut rotated = 0;
        for (table, columns) in [
            ("\"user\"", &["otp_secret"][..]),
            ("webhook_config", &["bearer_token", "hmac_secret"][..]),
        ] {
            let rows = sqlx::query(&format!("SELECT id, {} FROM {table}", columns.join(", ")))
                .fetch_all(&mut *tx)
                .await?;
            for row in rows {
                let id: String = row.get("id");
                for col in columns {
                    let value: Option<String> = row.get(*col);
                    let Some(value) = value.filter(|v| !v.is_empty()) else {
                        continue;
                    };
                    let rotated_value =
                        rotate_token(new, &old, &value).map_err(|_| anyhow!("InvalidToken"))?;
                    sqlx::query(&format!("UPDATE {table} SET {col} = $1 WHERE id = $2"))
                        .bind(rotated_value)
                        .bind(&id)
                        .execute(&mut *tx)
                        .await?;
                    rotated += 1;
                }
            }
        }
        tx.commit().await?;
        Ok(rotated)
    }
    .await;
    match res {
        Ok(n) => {
            tracing::info!("Rotated encryption key for {n} stored secrets via CLI.");
            Outcome::ok(format!(
                "Re-encrypted {n} stored secrets with the current ENCRYPTION_KEY."
            ))
        }
        Err(e) if e.to_string() == "InvalidToken" => Outcome::error(
            "Error: A stored secret matches neither key; nothing was changed. Check OLD_ENCRYPTION_KEY.",
            1,
        ),
        Err(e) => Outcome::error(format!("Error: {e}"), 1),
    }
}

pub fn ensure(cond: bool, msg: &str) -> Result<()> {
    if !cond {
        bail!("{msg}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotation_keeps_timestamp_and_plaintext() {
        let old = fernet::Fernet::new(&fernet::Fernet::generate_key()).unwrap();
        let new = fernet::Fernet::new(&fernet::Fernet::generate_key()).unwrap();
        let token = old.encrypt_at_time(b"seed", 1_700_000_000);
        let rotated = rotate_token(&new, &old, &token).unwrap();
        assert_eq!(token_timestamp(&rotated), Some(1_700_000_000));
        assert_eq!(new.decrypt(&rotated).unwrap(), b"seed");
        assert!(rotate_token(&new, &old, "gAAAAAbad").is_err());
    }
}
