//! Flask-Limiter with the `limits` fixed-window strategy on Redis, under the same keys
//! (`LIMITS:LIMITER/<ip>/<scope>/<amount>/<multiples>/<granularity>`), so counters carry over.

use redis::AsyncCommands;

use crate::web::{Ctx, Fail, Resp, Result};

#[derive(Clone, Copy, Debug)]
pub struct Limit {
    pub amount: u64,
    pub multiples: u64,
    pub granularity: &'static str,
}

impl Limit {
    pub const fn per(amount: u64, granularity: &'static str) -> Limit {
        Limit {
            amount,
            multiples: 1,
            granularity,
        }
    }
    pub fn expiry(&self) -> u64 {
        self.multiples
            * match self.granularity {
                "second" => 1,
                "minute" => 60,
                "hour" => 3600,
                "day" => 86400,
                "month" => 30 * 86400,
                "year" => 12 * 30 * 86400,
                _ => 60,
            }
    }
    pub fn key(&self, parts: &[&str]) -> String {
        format!(
            "LIMITS:LIMITER/{}/{}/{}/{}",
            parts.join("/"),
            self.amount,
            self.multiples,
            self.granularity
        )
    }
}

const INCR_EXPIRE: &str = "local current = redis.call('incrby', KEYS[1], ARGV[2])\nif tonumber(current) == tonumber(ARGV[2]) then\n    redis.call('expire', KEYS[1], ARGV[1])\nend\nreturn current\n";

/// `limiter.hit`: count one and say whether it is still within the limit. A storage error
/// is the caller's to handle (flask-limiter re-raises it).
pub async fn try_hit(cx: &Ctx, limit: Limit, parts: &[&str]) -> redis::RedisResult<bool> {
    let mut r = cx.app.limiter_redis.clone();
    let n: u64 = redis::Script::new(INCR_EXPIRE)
        .key(limit.key(parts))
        .arg(limit.expiry())
        .arg(1)
        .invoke_async(&mut r)
        .await?;
    Ok(n <= limit.amount)
}

/// `try_hit` that fails closed (Basic auth, MCP and ingest throttles): a Redis outage cannot lift it.
pub async fn hit(cx: &Ctx, limit: Limit, parts: &[&str]) -> bool {
    try_hit(cx, limit, parts).await.unwrap_or(false)
}

/// `limiter.test`: whether one more would still be allowed, without counting.
pub async fn try_test(cx: &Ctx, limit: Limit, parts: &[&str]) -> redis::RedisResult<bool> {
    let mut r = cx.app.limiter_redis.clone();
    let n: Option<u64> = r.get(limit.key(parts)).await?;
    Ok(n.unwrap_or(0) < limit.amount)
}

/// `try_test` that fails closed, like `hit`.
pub async fn test(cx: &Ctx, limit: Limit, parts: &[&str]) -> bool {
    try_test(cx, limit, parts).await.unwrap_or(false)
}

const DEFAULTS: [Limit; 2] = [Limit::per(500, "hour"), Limit::per(2000, "day")];

/// Decorated limits per endpoint: (limit, methods it applies to, empty for all).
fn decorated(endpoint: &str) -> Option<(Limit, &'static [&'static str])> {
    match endpoint {
        "main.login" => Some((Limit::per(5, "minute"), &["POST"])),
        "main.change_own_password" | "main.disable_2fa" => Some((Limit::per(5, "minute"), &[])),
        // Not in the Python app: OTP enrolment, secret reveals, backups and LLM calls also count
        // for signed-in sessions.
        "main.setup_2fa" | "main.restore_config" | "main.generate_api_key" => {
            Some((Limit::per(5, "minute"), &["POST"]))
        }
        "main.llm_test" | "main.dry_run_llm" => Some((Limit::per(10, "minute"), &["POST"])),
        "main.get_endpoint_token" => Some((Limit::per(20, "minute"), &[])),
        _ => None,
    }
}

/// Endpoints with `@limiter.limit`: flask-limiter checks them when the view is called, after
/// every before_request handler (CSRF, FORCE_HTTPS, maintenance, RBAC), not in its own
/// before_request; a request those handlers answer is not counted.
fn decorated_view(endpoint: &str) -> bool {
    endpoint == "main.dynamic_webhook" || decorated(endpoint).is_some()
}

/// The before_request check (undecorated endpoints only). For decorated ones flask-limiter
/// still runs the request filter, whose session read adds `Vary: Cookie`.
pub async fn check_request(cx: &mut Ctx) -> Result<Option<Resp>> {
    match cx.endpoint {
        Some(e) if !decorated_view(e) => check(cx).await,
        Some(_) => {
            cx.session.contains("user_id");
            Ok(None)
        }
        None => Ok(None),
    }
}

/// The view-call check of decorated endpoints, run after the before_request chain.
pub async fn check_view(cx: &mut Ctx) -> Result<Option<Resp>> {
    match cx.endpoint {
        Some(e) if decorated_view(e) => check(cx).await,
        _ => Ok(None),
    }
}

/// The request filter (`header_whitelist`) reads the session first.
async fn check(cx: &mut Ctx) -> Result<Option<Resp>> {
    let Some(endpoint) = cx.endpoint else {
        return Ok(None);
    };
    if endpoint == "static" {
        return Ok(None);
    }
    // main.mcp: its identity is the Bearer token, so a browser cookie sent along must not lift the
    // per-address limit.
    let sensitive =
        decorated(endpoint).is_some() || (endpoint == "main.mcp" && crate::api_tokens::enabled());
    if cx.session.contains("user_id") && !sensitive {
        return Ok(None);
    }
    if crate::routes::limiter_exempt(endpoint) {
        return Ok(None);
    }
    if endpoint == "main.dynamic_webhook" {
        // Two decorated limits, tested now and deducted by response status afterwards.
        return if crate::views::ingest::check_limits(cx).await? {
            Ok(None)
        } else {
            Err(Fail::Abort(429))
        };
    }
    let ip = cx.remote_addr.clone();
    let mut ok = true;
    let decorated = decorated(endpoint)
        .filter(|(_, methods)| methods.is_empty() || methods.contains(&cx.method.as_str()));
    if let Some((limit, _)) = decorated {
        ok &= try_hit(cx, limit, &[&ip, endpoint]).await?;
    } else {
        // Undecorated, or every decorated limit is method-exempt (GET /login): the defaults.
        for limit in DEFAULTS {
            ok &= try_hit(cx, limit, &[&ip, endpoint]).await?;
        }
    }
    if ok { Ok(None) } else { Err(Fail::Abort(429)) }
}
