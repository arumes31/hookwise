//! Personal API tokens: the Bearer credential of the MCP endpoint (`mcp.rs`). A token acts as its
//! user, with that user's current permissions; only its SHA-256 digest is stored.

use sha2::{Digest, Sha256};
use sqlx::PgPool;

use crate::db::{self, Rec};
use crate::models::{User, new_id, now_naive};
use crate::web::{Ctx, Fail, Resp, Result};

const PREFIX: &str = "hw_";
/// Lifetimes the account page offers. A token always expires: an Entra account disabled at
/// Microsoft stays active here until someone deactivates it.
pub const LIFETIMES_DAYS: [i64; 3] = [30, 90, 365];
const MAX_ACTIVE_PER_USER: i64 = 10;

/// The stored digest. Tokens are 256 random bits, so a plain hash is enough (no salt, no KDF).
pub fn digest(token: &str) -> String {
    hex::encode(Sha256::digest(token.as_bytes()))
}

pub fn enabled() -> bool {
    crate::web::bool_env("MCP_ENABLED", "false")
}

/// The user's tokens that are neither revoked nor expired, newest first.
pub async fn list(db: &PgPool, user_id: &str) -> sqlx::Result<Vec<Rec>> {
    db::all(
        db,
        sqlx::query(
            "SELECT id, name, token_suffix, created_at, expires_at, last_used_at FROM api_token \
             WHERE user_id = $1 AND revoked_at IS NULL AND expires_at > $2 ORDER BY created_at DESC",
        )
        .bind(user_id)
        .bind(now_naive()),
    )
    .await
}

/// A new token for the user; the returned secret is not recoverable afterwards.
async fn create(db: &PgPool, user_id: &str, name: &str, days: i64) -> sqlx::Result<String> {
    let token = format!("{PREFIX}{}", crate::user_sessions::token_urlsafe(32));
    let now = now_naive();
    sqlx::query(
        "INSERT INTO api_token (id, user_id, name, token_hash, token_suffix, created_at, expires_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(new_id())
    .bind(user_id)
    .bind(name)
    .bind(digest(&token))
    .bind(&token[token.len() - 4..])
    .bind(now)
    .bind(now + chrono::Duration::days(days))
    .execute(db)
    .await?;
    Ok(token)
}

/// The active user and the token's name for a presented Bearer token.
pub async fn authenticate(db: &PgPool, token: &str) -> sqlx::Result<Option<(User, String)>> {
    if !token.starts_with(PREFIX) {
        return Ok(None);
    }
    let now = now_naive();
    let Some(row) = db::one(
        db,
        sqlx::query(
            "SELECT id, user_id, name FROM api_token \
             WHERE token_hash = $1 AND revoked_at IS NULL AND expires_at > $2",
        )
        .bind(digest(token))
        .bind(now),
    )
    .await?
    else {
        return Ok(None);
    };
    let Some(user) = User::get(db, &row.str_or("user_id", "")).await? else {
        return Ok(None);
    };
    if !user.aktiv() {
        return Ok(None);
    }
    // At most one write a minute per token.
    sqlx::query(
        "UPDATE api_token SET last_used_at = $2 WHERE id = $1 AND (last_used_at IS NULL OR last_used_at < $3)",
    )
    .bind(row.id())
    .bind(now)
    .bind(now - chrono::Duration::minutes(1))
    .execute(db)
    .await?;
    Ok(Some((user, row.str_or("name", ""))))
}

fn session_user_id(cx: &mut Ctx) -> String {
    cx.session.get_str("user_id").unwrap_or_default()
}

/// POST /settings/account/tokens: create a token and show it once on the account page.
pub async fn create_view(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    if !enabled() {
        return Err(Fail::Abort(404));
    }
    let user_id = session_user_id(cx);
    let name: String = crate::pystr::strip(&cx.form_get("name").unwrap_or_default())
        .chars()
        .take(100)
        .collect();
    let days = cx
        .form_get("days")
        .and_then(|d| d.parse::<i64>().ok())
        .filter(|d| LIFETIMES_DAYS.contains(d))
        .unwrap_or(90);
    let back = crate::routes::url("main.account_settings", &[]);
    if name.is_empty() {
        cx.session.flash("Give the API token a name.", "danger");
        return Ok(Resp::redirect(&back, 302));
    }
    if list(&cx.app.db, &user_id).await?.len() as i64 >= MAX_ACTIVE_PER_USER {
        cx.session.flash(
            "You already have 10 active API tokens. Revoke one first.",
            "danger",
        );
        return Ok(Resp::redirect(&back, 302));
    }
    let token = create(&cx.app.db, &user_id, &name, days).await?;
    crate::auth::audit(
        cx,
        "api_token_created",
        None,
        &format!("API token {name:?}, valid {days} days"),
    )
    .await?;
    // Rendered into this response only: a flash would put the secret into the session cookie.
    let mut page = crate::auth::account_page(cx, Some(token)).await?;
    page.set_header("Cache-Control", "no-store");
    Ok(page)
}

/// POST /settings/account/tokens/<token_id>/revoke: revoke one of the caller's own tokens.
pub async fn revoke_view(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let user_id = session_user_id(cx);
    let token_id = cx.view_arg("token_id").to_string();
    let name: Option<String> = sqlx::query_scalar(
        "UPDATE api_token SET revoked_at = $3 WHERE id = $1 AND user_id = $2 AND revoked_at IS NULL RETURNING name",
    )
    .bind(&token_id)
    .bind(&user_id)
    .bind(now_naive())
    .fetch_optional(&cx.app.db)
    .await?;
    match name {
        Some(name) => {
            crate::auth::audit(
                cx,
                "api_token_revoked",
                None,
                &format!("API token {name:?}"),
            )
            .await?;
            cx.session.flash("API token revoked.", "success");
        }
        None => cx.session.flash("API token not found.", "danger"),
    }
    Ok(Resp::redirect(
        &crate::routes::url("main.account_settings", &[]),
        302,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digest_is_sha256_hex() {
        assert_eq!(
            digest("abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
