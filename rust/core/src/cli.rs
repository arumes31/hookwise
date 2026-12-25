//! The Flask CLI commands (commands.py), same output and exit codes as click:
//! `bootstrap-admin [--reset-password]`, `clear-cw-cache`, `rotate-encryption-key`.

use anyhow::{Result, anyhow};
use base64::Engine;
use redis::AsyncCommands;
use sqlx::Row;

use crate::app::App;
use crate::crypto::{hash_password, verify_password};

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
    let sample = || {
        anyhow::ensure!(
            password != "admin",
            "GUI_PASSWORD is the sample value from .env.example; set your own password"
        );
        Ok(())
    };
    match row {
        None => {
            sample()?;
            sqlx::query(
                "INSERT INTO \"user\" (id, username, password_hash, is_2fa_enabled, role, created_at, auth_source, is_active, is_override_active) \
                 VALUES ($1, 'admin', $2, false, 'admin', $3, 'local', true, false)",
            )
            .bind(crate::models::new_id())
            .bind(hash_password(&password).await?)
            .bind(crate::models::now_naive())
            .execute(&app.db)
            .await?;
        }
        Some(r) if reset_password => {
            sample()?;
            let (id, hash): (String, String) = (r.get("id"), r.get("password_hash"));
            if !verify_password(&hash, &password).await? {
                // Abort without changing the password if the registry cannot prove it.
                crate::user_sessions::revoke_all(&mut app.redis.clone(), &id)
                    .await
                    .map_err(|e| anyhow!("{}", e.0))?;
                let mut tx = app.db.begin().await?;
                sqlx::query("UPDATE \"user\" SET password_hash = $1 WHERE id = $2")
                    .bind(hash_password(&password).await?)
                    .bind(&id)
                    .execute(&mut *tx)
                    .await?;
                crate::api_tokens::revoke_all(&mut tx, &id).await?;
                tx.commit().await?;
                tracing::warn!("Admin password reset to GUI_PASSWORD on explicit request.");
            }
        }
        Some(_) => {}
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
                keys.push(k?);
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
        .decode(crate::crypto::python_b64_canonical(token.as_bytes())?)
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
    let plain = crate::crypto::fernet_decrypt(new, token)
        .or_else(|| crate::crypto::fernet_decrypt(old, token))
        .ok_or_else(|| anyhow!("InvalidToken"))?;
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
    let Some(old) = crate::crypto::fernet_from_key(&old_key) else {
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
            (
                "customer_webhook",
                &[
                    "target_url",
                    "additional_urls",
                    "bearer_token",
                    "signing_secret",
                    "pagerduty_routing_key",
                ][..],
            ),
        ] {
            let rows = sqlx::query(sqlx::AssertSqlSafe(format!(
                "SELECT id, {} FROM {table}",
                columns.join(", ")
            )))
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
                    sqlx::query(sqlx::AssertSqlSafe(format!(
                        "UPDATE {table} SET {col} = $1 WHERE id = $2"
                    )))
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
