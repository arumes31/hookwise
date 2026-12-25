//! Sign-in, 2FA, sign-out and own-account routes (auth.py), and `auth_required` (utils.py).

use std::sync::LazyLock;

use minijinja::Value;
use redis::AsyncCommands;
use serde_json::{Value as Json, json};
use sha2::{Digest, Sha256};

use crate::crypto::{
    decrypt_string, encrypt_string, generate_password_hash, hash_password, totp_verify,
    verify_password,
};
use crate::limiter::{self, Limit};
use crate::models::{User, insert_audit, now_naive};
use crate::routes::url;
use crate::web::{Ctx, Fail, Resp, Result, render_page};
use crate::{rbac, user_sessions};

static DUMMY_PASSWORD_HASH: LazyLock<String> =
    LazyLock::new(|| generate_password_hash(&user_sessions::token_urlsafe(16)));

/// `log_audit(action, config_id, details)` for the current request.
pub async fn audit(
    cx: &mut Ctx,
    action: &str,
    config_id: Option<&str>,
    details: &str,
) -> Result<()> {
    let user = rbac::audit_user(cx);
    insert_audit(&cx.app.db, &user, action, config_id, Some(details)).await?;
    Ok(())
}

/// `entra_aktiv()`.
pub fn entra_active() -> bool {
    let env = |k: &str| crate::pystr::strip(&std::env::var(k).unwrap_or_default()).to_string();
    if env("ENTRA_ENABLED").to_lowercase() != "true" {
        return false;
    }
    if env("ENTRA_TENANT_ID").is_empty()
        || env("ENTRA_CLIENT_ID").is_empty()
        || env("ENTRA_REDIRECT_URL").is_empty()
    {
        return false;
    }
    crate::entra::read_secret(&env("ENTRA_CLIENT_SECRET_FILE")).is_some()
}

pub fn user_value(u: &User) -> Value {
    crate::templates::from_serialize(json!({
        "id": u.id,
        "username": u.username,
        "role": u.role,
        "is_2fa_enabled": u.is_2fa_enabled,
        "quelle": u.quelle(),
        "aktiv": u.aktiv(),
        "upn": u.upn,
        "auth_source": u.auth_source,
        "is_active": u.is_active,
        "entra_role": u.entra_role,
        "override_role": u.override_role,
        "is_override_active": u.is_override_active,
    }))
}

fn basic_auth_enabled() -> bool {
    ["1", "true", "yes", "on"].contains(
        &std::env::var("GUI_BASIC_AUTH")
            .unwrap_or_default()
            .trim()
            .to_lowercase()
            .as_str(),
    )
}

/// `client_ip_trusted`: GUI_TRUSTED_IPS, unset trusts everyone.
pub fn client_ip_trusted(ip: &str) -> bool {
    let Ok(list) = std::env::var("GUI_TRUSTED_IPS") else {
        return true;
    };
    if list.is_empty() {
        return true;
    }
    let Ok(addr) = ip.parse::<std::net::IpAddr>() else {
        return false;
    };
    list.split(',')
        .map(str::trim)
        .any(|range| crate::netutil::ip_in_network(addr, range).unwrap_or(false))
}

const BASIC_FAILURE_LIMIT: Limit = Limit::per(5, "minute");

/// `check_auth(username, password)`: the local account these credentials match.
async fn check_auth(cx: &Ctx, username: &str, password: &str) -> Result<Option<User>> {
    let user = User::by_username(&cx.app.db, username).await?;
    match user {
        Some(u) if u.quelle() == "local" && !u.password_hash.is_empty() => {
            Ok(verify_password(&u.password_hash, password)
                .await?
                .then_some(u))
        }
        _ => {
            burn_dummy_hash(password).await?;
            Ok(None)
        }
    }
}

/// Seconds between the password step and the code step of one sign-in.
const OTP_STEP_SECONDS: i64 = 600;

/// The password step stored in this session (`pending_since`) is recent enough for the code step.
fn otp_step_open(since: Option<&Json>, now: i64) -> bool {
    since
        .and_then(Json::as_i64)
        .is_some_and(|t| (0..=OTP_STEP_SECONDS).contains(&(now - t)))
}

/// Spend the time of a real password check, so the answer does not reveal whether an account
/// exists.
async fn burn_dummy_hash(password: &str) -> Result<()> {
    let password = password.to_string();
    // The lazy dummy hash is built on the blocking pool too.
    tokio::task::spawn_blocking(move || {
        crate::crypto::check_password_hash(&DUMMY_PASSWORD_HASH, &password)
    })
    .await?;
    Ok(())
}

/// The refusal for a client outside `GUI_TRUSTED_IPS`.
pub fn untrusted_ip(cx: &Ctx) -> Option<Resp> {
    (!client_ip_trusted(&cx.remote_addr))
        .then(|| Resp::text(403, "Your IP is not authorized to access this GUI."))
}

/// `auth_required`: Some(response) ends the request before the view.
pub async fn required(cx: &mut Ctx) -> Result<Option<Resp>> {
    if let Some(r) = untrusted_ip(cx) {
        return Ok(Some(r));
    }
    // Basic auth or an API token was verified earlier in this request; there is no server-side
    // session to check.
    if cx.request_scoped_auth && cx.session.contains("user_id") {
        return Ok(None);
    }
    if cx.session.contains("user_id") {
        if user_sessions::ensure(cx).await? {
            return Ok(None);
        }
        cx.session.clear();
        return Ok(Some(if cx.wants_json() {
            Resp::json(
                401,
                &json!({"status": "error", "message": "Session has ended"}),
            )
        } else {
            Resp::redirect(&url("main.login", &[]), 302)
        }));
    }
    if let Some((username, password)) = crate::middleware::basic_credentials(cx)
        && basic_auth_enabled()
    {
        let ip = if cx.remote_addr.is_empty() {
            "unknown".to_string()
        } else {
            cx.remote_addr.clone()
        };
        if !limiter::test(cx, BASIC_FAILURE_LIMIT, &["basic-auth-failure", &ip]).await {
            return Ok(Some(Resp::text(
                429,
                "Too many failed sign-in attempts. Try again later.",
            )));
        }
        let user = if !username.is_empty() && !password.is_empty() {
            check_auth(cx, &username, &password).await?
        } else {
            None
        };
        let Some(user) = user else {
            limiter::hit(cx, BASIC_FAILURE_LIMIT, &["basic-auth-failure", &ip]).await;
            let shown: String = username.chars().take(64).collect();
            let details = format!(
                "Failed Basic-Auth attempt for {} from {ip}",
                crate::pyrepr::repr_str(&shown)
            );
            if let Err(e) = audit(cx, "basic_auth_failed", None, &details).await {
                tracing::warn!("Could not audit-log failed Basic-Auth attempt: {e:?}");
            }
            let mut r = Resp::text(
                401,
                "Could not verify your access level for that URL.\nYou have to login with proper credentials",
            );
            r.add_header("WWW-Authenticate", "Basic realm=\"Login Required\"");
            return Ok(Some(r));
        };
        if !user.aktiv() {
            return Ok(Some(Resp::text(
                403,
                "No active HookWise account for these credentials.",
            )));
        }
        if user.is_2fa_enabled {
            return Ok(Some(Resp::text(
                403,
                "This account requires two-factor authentication; sign in through the console.",
            )));
        }
        cx.request_scoped_auth = true;
        cx.session.set("user_id", json!(user.id));
        cx.session.set("username", json!(user.username));
        cx.session
            .set("role", user.role.clone().map_or(Json::Null, Json::String));
        rbac::set_session(cx, &user, None).await;
        if let Some(denied) = rbac::guard(cx).await? {
            return Ok(Some(denied));
        }
        return Ok(None);
    }
    Ok(Some(if cx.wants_json() {
        Resp::json(
            401,
            &json!({"status": "error", "message": "Authentication required"}),
        )
    } else {
        Resp::redirect(&url("main.login", &[]), 302)
    }))
}

/// Run `auth_required`, returning early with its answer.
#[macro_export]
macro_rules! auth_required {
    ($cx:expr) => {
        if let Some(r) = $crate::auth::required($cx).await? {
            return Ok(r);
        }
    };
}

async fn otp_redeem(cx: &Ctx, user_id: &str, otp: &str) -> Option<bool> {
    let digest = hex::encode(Sha256::digest(format!("{user_id}:{otp}").as_bytes()));
    let mut r = cx.app.redis.clone();
    let res: redis::RedisResult<Option<String>> = redis::cmd("SET")
        .arg(format!("hookwise:otp_used:{digest}"))
        .arg("1")
        .arg("NX")
        .arg("EX")
        .arg(180)
        .query_async(&mut r)
        .await;
    match res {
        Ok(v) => Some(v.is_some()),
        Err(e) => {
            tracing::error!("OTP replay guard unavailable; refusing the sign-in: {e}");
            None
        }
    }
}

/// None when the counter cannot be read: the lockout cannot be enforced, so the caller refuses.
async fn otp_budget_exhausted(cx: &Ctx, user_id: &str) -> Option<bool> {
    let mut r = cx.app.redis.clone();
    let raw: redis::RedisResult<Option<String>> =
        r.get(format!("hookwise:otp_failures:{user_id}")).await;
    match raw {
        Ok(v) => Some(v.is_some_and(|v| v.parse::<i64>().is_ok_and(|n| n >= 10))),
        Err(e) => {
            tracing::error!("OTP attempt counter unavailable; refusing the sign-in: {e}");
            None
        }
    }
}

async fn otp_failure_record(cx: &Ctx, user_id: &str) {
    let mut r = cx.app.redis.clone();
    let key = format!("hookwise:otp_failures:{user_id}");
    let res: redis::RedisResult<()> = async {
        r.incr::<_, _, ()>(&key, 1).await?;
        r.expire::<_, ()>(&key, 15 * 60).await
    }
    .await;
    if res.is_err() {
        tracing::warn!("Unable to record a failed 2FA attempt");
    }
}

async fn login_page(
    cx: &mut Ctx,
    status: u16,
    step: Option<&str>,
    entra_ready: Option<bool>,
) -> Result<Resp> {
    let mut extra = Vec::new();
    if let Some(e) = entra_ready {
        extra.push(("entra_ready", Value::from(e)));
    }
    if let Some(s) = step {
        extra.push(("step", Value::from(s)));
    }
    render_page(cx, status, "login.html", extra).await
}

/// `anmeldung_abschliessen(user)`: stamp the sign-in, backfill a role, resolve permissions.
pub async fn finish_sign_in(cx: &mut Ctx, user: &mut User) -> Result<()> {
    let now = now_naive();
    let res = sqlx::query("UPDATE \"user\" SET last_login_at = $1, auth_source = COALESCE(auth_source, 'local'), is_active = COALESCE(is_active, true) WHERE id = $2")
        .bind(now)
        .bind(&user.id)
        .execute(&cx.app.db)
        .await;
    if res.is_ok() {
        user.last_login_at = Some(now);
        user.auth_source.get_or_insert_with(|| "local".into());
        user.is_active.get_or_insert(true);
    }
    if rbac::schema_ready() {
        let _ = backfill(cx, user).await;
    }
    rbac::set_session(cx, user, None).await;
    Ok(())
}

/// `backfill_nutzer`: give an account without an assignment one from its legacy role.
async fn backfill(cx: &Ctx, user: &User) -> anyhow::Result<bool> {
    let db = &cx.app.db;
    let has: Option<String> =
        sqlx::query_scalar("SELECT user_id FROM rbac_user_role WHERE user_id = $1 LIMIT 1")
            .bind(&user.id)
            .fetch_optional(db)
            .await?;
    if has.is_some() {
        return Ok(false);
    }
    let key = user
        .role
        .clone()
        .unwrap_or_else(|| "user".into())
        .trim()
        .to_lowercase();
    let target = if key == "user" {
        "operator".to_string()
    } else {
        key
    };
    let mut role: Option<String> =
        sqlx::query_scalar("SELECT id FROM rbac_role WHERE key = $1 LIMIT 1")
            .bind(&target)
            .fetch_optional(db)
            .await?;
    if role.is_none() {
        role = sqlx::query_scalar("SELECT id FROM rbac_role WHERE key = 'viewer' LIMIT 1")
            .fetch_optional(db)
            .await?;
    }
    let Some(role_id) = role else {
        return Ok(false);
    };
    sqlx::query("INSERT INTO rbac_user_role (user_id, role_id, granted_at, granted_by) VALUES ($1, $2, $3, 'backfill')")
        .bind(&user.id)
        .bind(role_id)
        .bind(now_naive())
        .execute(db)
        .await?;
    Ok(true)
}

fn flash(cx: &mut Ctx, message: &str, category: &str) {
    cx.session.flash(message, category);
}

/// GET/POST /login.
pub async fn login(cx: &mut Ctx) -> Result<Resp> {
    if let Some(r) = untrusted_ip(cx) {
        return Ok(r);
    }
    let pending = cx
        .session
        .get("pending_user_id")
        .filter(|v| crate::pyjson::truthy(v))
        .cloned();
    let entra_ready = entra_active();
    if cx.method == axum::http::Method::POST {
        if let Some(pending) = pending.clone()
            && cx.form_has("otp")
        {
            let now = chrono::Utc::now().timestamp();
            if !otp_step_open(cx.session.get("pending_since"), now) {
                cx.session.pop("pending_user_id");
                flash(
                    cx,
                    "Your sign-in timed out. Enter your password again.",
                    "danger",
                );
                return login_page(cx, 200, None, Some(entra_ready)).await;
            }
            let otp = cx
                .form_get("otp")
                .unwrap_or_default()
                .trim()
                .replace(' ', "");
            let pending_id = match &pending {
                Json::String(s) => s.clone(),
                other => other.to_string(),
            };
            let user = User::get(&cx.app.db, &pending_id).await?;
            let mut secret_unavailable = user
                .as_ref()
                .is_some_and(|u| u.otp_secret.as_deref().unwrap_or("").is_empty());
            let otp_secret = match user
                .as_ref()
                .and_then(|u| u.otp_secret.clone())
                .filter(|s| !s.is_empty())
            {
                Some(enc) => match decrypt_string(&enc) {
                    Ok(s) => Some(s),
                    Err(_) => {
                        secret_unavailable = true;
                        tracing::error!(
                            "Unable to decrypt the 2FA secret for user {}; verify ENCRYPTION_KEY",
                            user.as_ref().map_or("unknown", |u| u.id.as_str())
                        );
                        None
                    }
                },
                None => None,
            };
            if let Some(u) = user.as_ref().filter(|u| !u.aktiv()) {
                cx.session.pop("pending_user_id");
                audit(
                    cx,
                    "login_denied",
                    None,
                    &format!("Disabled account {} attempted 2FA", u.username),
                )
                .await?;
                flash(cx, "Invalid username or password", "danger");
                return login_page(cx, 200, None, Some(entra_ready)).await;
            }
            let budget = match &user {
                Some(u) => otp_budget_exhausted(cx, &u.id).await,
                None => Some(false),
            };
            if let (Some(u), None) = (&user, budget) {
                // Counter outage, not a lockout: keep the pending sign-in, like the replay guard.
                audit(
                    cx,
                    "login_2fa_unavailable",
                    None,
                    &format!("2FA attempt counter unavailable for user {}", u.username),
                )
                .await?;
                flash(
                    cx,
                    "Two-factor authentication is temporarily unavailable. Please try again.",
                    "danger",
                );
                return login_page(cx, 503, Some("2fa"), Some(entra_ready)).await;
            }
            if let Some(u) = &user
                && budget == Some(true)
            {
                cx.session.pop("pending_user_id");
                audit(
                    cx,
                    "login_2fa_locked",
                    None,
                    &format!("2FA attempts exhausted for user {}", u.username),
                )
                .await?;
                flash(cx, "Too many invalid codes. Sign in again later.", "danger");
                return login_page(cx, 429, None, Some(entra_ready)).await;
            }
            if let (Some(u), Some(secret)) = (&user, &otp_secret)
                && !otp.is_empty()
                && totp_verify(secret, &otp, 1)
            {
                let mut u = u.clone();
                match otp_redeem(cx, &u.id, &otp).await {
                    None => {
                        audit(
                            cx,
                            "login_2fa_unavailable",
                            None,
                            &format!("2FA replay guard unavailable for user {}", u.username),
                        )
                        .await?;
                        flash(
                            cx,
                            "Two-factor authentication is temporarily unavailable. Please try again.",
                            "danger",
                        );
                        return login_page(cx, 503, Some("2fa"), Some(entra_ready)).await;
                    }
                    Some(false) => {
                        audit(
                            cx,
                            "login_2fa_replay",
                            None,
                            &format!("Reused 2FA code for user {}", u.username),
                        )
                        .await?;
                        flash(cx, "That one-time code has already been used", "danger");
                        return login_page(cx, 200, Some("2fa"), Some(entra_ready)).await;
                    }
                    Some(true) => {}
                }
                // Like the password-only path: nothing from before sign-in survives (pending_user_id included).
                cx.session.clear();
                cx.session.set("user_id", json!(u.id));
                cx.session.set("username", json!(u.username));
                cx.session
                    .set("role", u.role.clone().map_or(Json::Null, Json::String));
                finish_sign_in(cx, &mut u).await?;
                user_sessions::start(cx, &u).await;
                audit(
                    cx,
                    "login_2fa",
                    None,
                    &format!("User {} logged in with 2FA", u.username),
                )
                .await?;
                return Ok(Resp::redirect(&url("main.index", &[]), 302));
            }
            if let Some(u) = user.as_ref().filter(|_| secret_unavailable) {
                cx.session.pop("pending_user_id");
                audit(
                    cx,
                    "login_2fa_secret_error",
                    None,
                    &format!("Could not decrypt 2FA secret for user {}", u.id),
                )
                .await?;
                flash(
                    cx,
                    "Two-factor authentication is unavailable. Contact an administrator.",
                    "danger",
                );
                return login_page(cx, 503, None, Some(entra_ready)).await;
            }
            if let Some(u) = &user {
                otp_failure_record(cx, &u.id).await;
            }
            audit(
                cx,
                "login_2fa_failed",
                None,
                &format!("Failed 2FA attempt for pending user {pending_id}"),
            )
            .await?;
            flash(cx, "Invalid 2FA code", "danger");
            return login_page(cx, 200, Some("2fa"), Some(entra_ready)).await;
        }
        if pending.is_some() {
            cx.session.pop("pending_user_id");
        }
        let username = cx.form_get("username");
        // A missing field is an empty password: any other answer would tell whether the account exists.
        let password = cx.form_get("password").unwrap_or_default();
        let user = match &username {
            Some(n) => User::by_username(&cx.app.db, n).await?,
            None => None,
        };
        let local = user
            .as_ref()
            .filter(|u| u.quelle() == "local" && !u.password_hash.is_empty());
        if local.is_none() {
            burn_dummy_hash(&password).await?;
        }
        let shown = username.clone().unwrap_or_else(|| "None".into());
        let mut verified = false;
        if let Some(u) = user.as_ref().filter(|u| u.quelle() == "local") {
            verified = verify_password(&u.password_hash, &password).await?;
        }
        if let Some(u) = user.as_ref().filter(|_| verified) {
            let mut u = u.clone();
            if !u.aktiv() {
                audit(
                    cx,
                    "login_denied",
                    None,
                    &format!("Disabled account {shown} attempted sign-in"),
                )
                .await?;
                flash(cx, "Invalid username or password", "danger");
                return login_page(cx, 200, None, Some(entra_ready)).await;
            }
            if u.is_2fa_enabled {
                cx.session.set("pending_user_id", json!(u.id));
                cx.session
                    .set("pending_since", json!(chrono::Utc::now().timestamp()));
                return login_page(cx, 200, Some("2fa"), None).await;
            }
            cx.session.clear();
            cx.session.set("user_id", json!(u.id));
            cx.session.set("username", json!(u.username));
            cx.session
                .set("role", u.role.clone().map_or(Json::Null, Json::String));
            finish_sign_in(cx, &mut u).await?;
            user_sessions::start(cx, &u).await;
            audit(cx, "login", None, &format!("User {shown} logged in")).await?;
            return Ok(Resp::redirect(&url("main.index", &[]), 302));
        }
        audit(
            cx,
            "login_failed",
            None,
            &format!("Failed login attempt for username '{shown}'"),
        )
        .await?;
        flash(cx, "Invalid username or password", "danger");
    }
    if cx.session.contains("pending_user_id") {
        cx.session.pop("pending_user_id");
    }
    login_page(cx, 200, None, Some(entra_ready)).await
}

/// POST /logout.
pub async fn logout(cx: &mut Ctx) -> Result<Resp> {
    let username = cx.session.get("username").cloned();
    user_sessions::revoke_current(cx).await;
    cx.session.clear();
    let shown = match username {
        Some(Json::String(s)) => s,
        None | Some(Json::Null) => "None".into(),
        Some(other) => other.to_string(),
    };
    audit(cx, "logout", None, &format!("User {shown} logged out")).await?;
    Ok(Resp::redirect(&url("main.login", &[]), 302))
}

async fn session_user(cx: &mut Ctx) -> Result<User> {
    let id = cx.session.get("user_id").cloned().unwrap_or(Json::Null);
    let id = match id {
        Json::String(s) => s,
        other => other.to_string(),
    };
    User::get(&cx.app.db, &id).await?.ok_or(Fail::Abort(404))
}

fn pending_secret(cx: &mut Ctx) -> Option<String> {
    let stored = cx
        .session
        .get_str("pending_otp_secret")
        .filter(|s| !s.is_empty())?;
    match decrypt_string(&stored) {
        Ok(s) => Some(s),
        Err(_) => {
            cx.session.pop("pending_otp_secret");
            None
        }
    }
}

/// GET/POST /settings/2fa/setup.
pub async fn setup_2fa(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let user = session_user(cx).await?;
    let account = url("main.account_settings", &[]);
    if user.quelle() != "local" {
        flash(
            cx,
            "Two-factor authentication for this account is managed in Microsoft 365.",
            "info",
        );
        return Ok(Resp::redirect(&account, 302));
    }
    if user.is_2fa_enabled {
        flash(cx, "2FA is already enabled", "info");
        return Ok(Resp::redirect(&account, 302));
    }
    if cx.method == axum::http::Method::POST {
        let otp = cx
            .form_get("otp")
            .unwrap_or_default()
            .trim()
            .replace(' ', "");
        let confirmation = cx.form_get("current_password").unwrap_or_default();
        if !verify_password(&user.password_hash, &confirmation).await? {
            audit(
                cx,
                "2fa_enable_denied",
                None,
                &format!("Failed confirmation enabling 2FA for {}", user.username),
            )
            .await?;
            flash(
                cx,
                "Enter your current password to enable two-factor authentication.",
                "danger",
            );
        } else if let Some(secret) = pending_secret(cx)
            && !otp.is_empty()
            && totp_verify(&secret, &otp, 1)
        {
            // The model validator would encrypt again only if the value did not decrypt.
            let enc = crate::crypto::ensure_encrypted(&encrypt_string(&secret)?)?;
            sqlx::query("UPDATE \"user\" SET otp_secret = $1, is_2fa_enabled = true WHERE id = $2")
                .bind(enc)
                .bind(&user.id)
                .execute(&cx.app.db)
                .await?;
            cx.session.pop("pending_otp_secret");
            audit(
                cx,
                "2fa_enabled",
                None,
                &format!("User {} enabled 2FA", user.username),
            )
            .await?;
            flash(cx, "2FA has been enabled successfully!", "success");
            return Ok(Resp::redirect(&account, 302));
        } else {
            flash(cx, "Invalid 2FA code", "danger");
        }
    }
    let secret = pending_secret(cx).unwrap_or_else(crate::crypto::random_base32);
    cx.session
        .set("pending_otp_secret", json!(encrypt_string(&secret)?));
    let uri = crate::crypto::totp_provisioning_uri(&secret, &user.username, "HookWise");
    let qr = crate::qr::png_data_uri(&uri);
    render_page(
        cx,
        200,
        "setup_2fa.html",
        vec![
            ("qr_data", Value::from(qr)),
            ("secret", Value::from(secret)),
        ],
    )
    .await
}

/// POST /settings/2fa/disable.
pub async fn disable_2fa(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let user = session_user(cx).await?;
    let account = url("main.account_settings", &[]);
    if user.quelle() != "local" {
        flash(
            cx,
            "Two-factor authentication for this account is managed in Microsoft 365.",
            "info",
        );
        return Ok(Resp::redirect(&account, 302));
    }
    let confirmation = cx.form_get("current_password").unwrap_or_default();
    if !verify_password(&user.password_hash, &confirmation).await? {
        audit(
            cx,
            "2fa_disable_denied",
            None,
            &format!("Failed confirmation disabling 2FA for {}", user.username),
        )
        .await?;
        flash(
            cx,
            "Enter your current password to disable two-factor authentication.",
            "danger",
        );
        return Ok(Resp::redirect(&account, 302));
    }
    let current_sid = cx
        .session
        .get("session_id")
        .filter(|v| crate::pyjson::truthy(v))
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_default();
    if user_sessions::revoke_others(cx, &user.id, &current_sid)
        .await
        .is_err()
    {
        flash(
            cx,
            "2FA was not disabled because other sessions could not be signed out. Try again.",
            "danger",
        );
        return Ok(Resp::redirect(&account, 302));
    }
    sqlx::query("UPDATE \"user\" SET is_2fa_enabled = false, otp_secret = NULL WHERE id = $1")
        .bind(&user.id)
        .execute(&cx.app.db)
        .await?;
    audit(
        cx,
        "2fa_disabled",
        None,
        &format!("User {} disabled 2FA", user.username),
    )
    .await?;
    flash(cx, "2FA has been disabled.", "warning");
    Ok(Resp::redirect(&account, 302))
}

/// GET /settings/account.
pub async fn account_settings(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let user = session_user(cx).await?;
    let sessions = user_sessions::list(cx, &user.id).await;
    render_page(
        cx,
        200,
        "account_settings.html",
        vec![
            ("user", user_value(&user)),
            (
                "active_sessions",
                crate::templates::from_serialize(&sessions),
            ),
        ],
    )
    .await
}

/// POST /settings/account/password.
pub async fn change_own_password(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let user = session_user(cx).await?;
    let account = url("main.account_settings", &[]);
    if user.quelle() != "local" {
        flash(
            cx,
            "Password changes for this account are managed in Microsoft 365.",
            "info",
        );
        return Ok(Resp::redirect(&account, 302));
    }
    let current = cx.form_get("current_password").unwrap_or_default();
    let new = cx.form_get("new_password").unwrap_or_default();
    let confirm = cx.form_get("confirm_password").unwrap_or_default();
    let fail = |cx: &mut Ctx, m: &str| {
        flash(cx, m, "danger");
        Ok(Resp::redirect(&account, 302))
    };
    if !verify_password(&user.password_hash, &current).await? {
        return fail(cx, "Current password is incorrect.");
    }
    if new.chars().count() < 8 {
        return fail(cx, "New password must contain at least 8 characters.");
    }
    if new != confirm {
        return fail(cx, "New password and confirmation do not match.");
    }
    if verify_password(&user.password_hash, &new).await? {
        return fail(
            cx,
            "Choose a password different from your current password.",
        );
    }
    let current_sid = cx
        .session
        .get("session_id")
        .filter(|v| crate::pyjson::truthy(v))
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_default();
    let revoked = match user_sessions::revoke_others(cx, &user.id, &current_sid).await {
        Ok(n) => n,
        Err(_) => {
            return fail(
                cx,
                "Password was not changed because other sessions could not be signed out. Try again.",
            );
        }
    };
    let new_hash = hash_password(&new).await?;
    let mut tx = cx.app.db.begin().await?;
    sqlx::query("UPDATE \"user\" SET password_hash = $1 WHERE id = $2")
        .bind(new_hash)
        .bind(&user.id)
        .execute(&mut *tx)
        .await?;
    crate::api_tokens::revoke_all(&mut tx, &user.id).await?;
    tx.commit().await?;
    audit(
        cx,
        "user_password_change",
        None,
        &format!("User {} changed their password", user.username),
    )
    .await?;
    flash(
        cx,
        &format!(
            "Password changed. {revoked} other session{} signed out.",
            if revoked != 1 { "s" } else { "" }
        ),
        "success",
    );
    Ok(Resp::redirect(&account, 302))
}

/// POST /settings/account/sessions/<session_id>/revoke.
pub async fn revoke_own_session(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let session_id = cx.view_arg("session_id").to_string();
    let user_id = cx.session.get("user_id").cloned().unwrap_or(Json::Null);
    let user_id = user_id
        .as_str()
        .map(str::to_string)
        .unwrap_or_else(|| user_id.to_string());
    let current = cx
        .session
        .get("session_id")
        .filter(|v| crate::pyjson::truthy(v))
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_default();
    if session_id == current {
        flash(
            cx,
            "Use Sign out to end the session on this device.",
            "info",
        );
    } else if user_sessions::revoke(cx, &user_id, &session_id).await {
        let who = cx
            .session
            .get_str("username")
            .unwrap_or_else(|| "None".into());
        audit(
            cx,
            "user_session_revoke",
            None,
            &format!("User {who} revoked another session"),
        )
        .await?;
        flash(cx, "Session signed out.", "success");
    } else {
        flash(
            cx,
            "That session has already ended or could not be signed out.",
            "warning",
        );
    }
    Ok(Resp::redirect(&url("main.account_settings", &[]), 302))
}

/// POST /settings/account/sessions/revoke-others.
pub async fn revoke_other_own_sessions(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let user_id = cx.session.get("user_id").cloned().unwrap_or(Json::Null);
    let user_id = user_id
        .as_str()
        .map(str::to_string)
        .unwrap_or_else(|| user_id.to_string());
    let current = cx
        .session
        .get("session_id")
        .filter(|v| crate::pyjson::truthy(v))
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_default();
    let account = url("main.account_settings", &[]);
    let count = match user_sessions::revoke_others(cx, &user_id, &current).await {
        Ok(n) => n,
        Err(_) => {
            flash(
                cx,
                "Other sessions could not be signed out. Try again.",
                "danger",
            );
            return Ok(Resp::redirect(&account, 302));
        }
    };
    let who = cx
        .session
        .get_str("username")
        .unwrap_or_else(|| "None".into());
    audit(
        cx,
        "user_sessions_revoke",
        None,
        &format!("User {who} revoked {count} other sessions"),
    )
    .await?;
    flash(
        cx,
        &format!(
            "Signed out {count} other session{}.",
            if count != 1 { "s" } else { "" }
        ),
        "success",
    );
    Ok(Resp::redirect(&account, 302))
}

#[cfg(test)]
mod tests {
    #[test]
    fn otp_step_expires() {
        let open = |since: Option<i64>, now| {
            super::otp_step_open(since.map(|t| serde_json::json!(t)).as_ref(), now)
        };
        assert!(open(Some(1000), 1000) && open(Some(1000), 1600));
        // Too old, from the future, or a session of a release that stored no time.
        assert!(!open(Some(1000), 1601) && !open(Some(1000), 999) && !open(None, 1000));
    }
}
