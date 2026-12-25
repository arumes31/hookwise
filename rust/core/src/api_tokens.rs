//! Personal API tokens: the Bearer credential of the MCP endpoint (`mcp.rs`). A token acts as its
//! user, with that user's current permissions; only its SHA-256 digest is stored.

use minijinja::Value;
use sha2::{Digest, Sha256};
use sqlx::PgPool;

use crate::db::{self, Rec};
use crate::models::{User, insert_audit, new_id, now_naive};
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

/// Ends every token of a user whose password changed.
pub async fn revoke_all(db: &mut sqlx::PgConnection, user_id: &str) -> sqlx::Result<()> {
    sqlx::query("UPDATE api_token SET revoked_at = $2 WHERE user_id = $1 AND revoked_at IS NULL")
        .bind(user_id)
        .bind(now_naive())
        .execute(db)
        .await?;
    Ok(())
}

/// A new token for the user, with its audit record, as (token id, secret); None when the user
/// already has the maximum of active tokens. The secret is not recoverable afterwards.
async fn create(
    db: &PgPool,
    user_id: &str,
    actor: &str,
    name: &str,
    days: i64,
) -> sqlx::Result<Option<(String, String)>> {
    let mut tx = db.begin().await?;
    // Serialises concurrent creations for one user, so the limit holds.
    sqlx::query("SELECT id FROM \"user\" WHERE id = $1 FOR UPDATE")
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    let now = now_naive();
    let active: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM api_token WHERE user_id = $1 AND revoked_at IS NULL AND expires_at > $2",
    )
    .bind(user_id)
    .bind(now)
    .fetch_one(&mut *tx)
    .await?;
    if active >= MAX_ACTIVE_PER_USER {
        return Ok(None);
    }
    let id = new_id();
    let token = format!("{PREFIX}{}", crate::user_sessions::token_urlsafe(32));
    sqlx::query(
        "INSERT INTO api_token (id, user_id, name, token_hash, token_suffix, created_at, expires_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(&id)
    .bind(user_id)
    .bind(name)
    .bind(digest(&token))
    .bind(&token[token.len() - 4..])
    .bind(now)
    .bind(now + chrono::Duration::days(days))
    .execute(&mut *tx)
    .await?;
    let details = format!("API token {name:?}, valid {days} days");
    insert_audit(&mut *tx, actor, "api_token_created", None, Some(&details)).await?;
    tx.commit().await?;
    Ok(Some((id, token)))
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

/// GET /settings/mcp: the caller's tokens and how to connect an assistant.
pub async fn settings_view(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    if !enabled() {
        return Err(Fail::Abort(404));
    }
    page(cx, None).await
}

/// The endpoint under a configured public HTTPS origin: behind a proxy that is not trusted for
/// X-Forwarded-Proto, the request's own scheme would be http and the snippet would send the token
/// in clear text.
fn origin_mcp_url(origin: &str) -> Option<String> {
    let o = crate::pyurl::urlsplit(origin.trim());
    (o.scheme == "https"
        && o.hostname().is_some()
        && o.username().is_none()
        && o.password().is_none()
        && (o.path.is_empty() || o.path == "/"))
        .then(|| format!("https://{}/mcp", o.netloc))
}

/// The MCP page; `new_api_token` is a token created by this request, shown this once.
async fn page(cx: &mut Ctx, new_api_token: Option<String>) -> Result<Resp> {
    let user_id = session_user_id(cx);
    let tokens = list(&cx.app.db, &user_id).await?;
    let mcp_url = std::env::var("HTTPS_ORIGIN")
        .ok()
        .and_then(|o| origin_mcp_url(&o))
        .unwrap_or_else(|| format!("{}/mcp", cx.base_url()));
    crate::web::render_page(
        cx,
        200,
        "mcp_settings.html",
        vec![
            ("api_tokens", crate::db::values(&tokens)),
            ("new_api_token", Value::from(new_api_token)),
            ("mcp_url", Value::from(mcp_url)),
        ],
    )
    .await
}

/// POST /settings/mcp/tokens: create a token and show it once on the MCP page.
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
    let back = crate::routes::url("main.mcp_settings", &[]);
    if name.is_empty() {
        cx.session.flash("Give the API token a name.", "danger");
        return Ok(Resp::redirect(&back, 302));
    }
    let actor = crate::rbac::audit_user(cx);
    let Some((token_id, token)) = create(&cx.app.db, &user_id, &actor, &name, days).await? else {
        cx.session.flash(
            "You already have 10 active API tokens. Revoke one first.",
            "danger",
        );
        return Ok(Resp::redirect(&back, 302));
    };
    // Rendered into this response only: a flash would put the secret into the session cookie.
    match page(cx, Some(token)).await {
        Ok(mut page) => {
            page.set_header("Cache-Control", "no-store");
            Ok(page)
        }
        Err(e) => {
            // Nobody will ever see this secret: do not leave it active.
            if let Err(revoke) = sqlx::query("UPDATE api_token SET revoked_at = $2 WHERE id = $1")
                .bind(&token_id)
                .bind(now_naive())
                .execute(&cx.app.db)
                .await
            {
                tracing::error!("Could not revoke an API token whose page failed: {revoke}");
            }
            Err(e)
        }
    }
}

/// POST /settings/mcp/tokens/<token_id>/revoke: revoke one of the caller's own tokens.
pub async fn revoke_view(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let user_id = session_user_id(cx);
    let token_id = cx.view_arg("token_id").to_string();
    let actor = crate::rbac::audit_user(cx);
    let mut tx = cx.app.db.begin().await?;
    let name: Option<String> = sqlx::query_scalar(
        "UPDATE api_token SET revoked_at = $3 WHERE id = $1 AND user_id = $2 AND revoked_at IS NULL RETURNING name",
    )
    .bind(&token_id)
    .bind(&user_id)
    .bind(now_naive())
    .fetch_optional(&mut *tx)
    .await?;
    if let Some(name) = &name {
        let details = format!("API token {name:?}");
        insert_audit(&mut *tx, &actor, "api_token_revoked", None, Some(&details)).await?;
    }
    tx.commit().await?;
    match name {
        Some(_) => cx.session.flash("API token revoked.", "success"),
        None => cx.session.flash("API token not found.", "danger"),
    }
    Ok(Resp::redirect(
        &crate::routes::url("main.mcp_settings", &[]),
        302,
    ))
}

#[cfg(test)]
mod tests {
    #[test]
    fn mcp_url_uses_the_https_origin() {
        assert_eq!(
            super::origin_mcp_url("https://hookwise.example.com/").as_deref(),
            Some("https://hookwise.example.com/mcp")
        );
        assert_eq!(super::origin_mcp_url("http://hookwise.example.com"), None);
        assert_eq!(
            super::origin_mcp_url("https://hookwise.example.com/sub"),
            None
        );
        assert_eq!(super::origin_mcp_url(""), None);
    }

    use super::*;

    #[test]
    fn digest_is_sha256_hex() {
        assert_eq!(
            digest("abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
