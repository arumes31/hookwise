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

/// `limiter.hit`: count one and say whether it is still within the limit.
pub async fn hit(cx: &Ctx, limit: Limit, parts: &[&str]) -> bool {
    let mut r = cx.app.redis.clone();
    let n: redis::RedisResult<u64> = redis::Script::new(INCR_EXPIRE)
        .key(limit.key(parts))
        .arg(limit.expiry())
        .arg(1)
        .invoke_async(&mut r)
        .await;
    n.map(|n| n <= limit.amount).unwrap_or(true)
}

/// `limiter.test`: whether one more would still be allowed, without counting.
pub async fn test(cx: &Ctx, limit: Limit, parts: &[&str]) -> bool {
    let mut r = cx.app.redis.clone();
    let n: redis::RedisResult<Option<u64>> = r.get(limit.key(parts)).await;
    n.map(|n| n.unwrap_or(0) < limit.amount).unwrap_or(true)
}

const DEFAULTS: [Limit; 2] = [Limit::per(500, "hour"), Limit::per(2000, "day")];

/// Decorated limits per endpoint: (limit, methods it applies to, empty for all).
fn decorated(endpoint: &str) -> Option<(Limit, &'static [&'static str])> {
    match endpoint {
        "main.login" => Some((Limit::per(5, "minute"), &["POST"])),
        "main.change_own_password" | "main.disable_2fa" => Some((Limit::per(5, "minute"), &[])),
        _ => None,
    }
}

/// The before_request check. The request filter (`header_whitelist`) reads the session first.
pub async fn check_request(cx: &mut Ctx) -> Result<Option<Resp>> {
    let Some(endpoint) = cx.endpoint else {
        return Ok(None);
    };
    if endpoint == "static" {
        return Ok(None);
    }
    let sensitive = matches!(
        endpoint,
        "main.login" | "main.change_own_password" | "main.disable_2fa"
    );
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
    if let Some((limit, methods)) = decorated(endpoint) {
        if methods.is_empty() || methods.contains(&cx.method.as_str()) {
            ok &= hit(cx, limit, &[&ip, endpoint]).await;
        }
    } else {
        for limit in DEFAULTS {
            ok &= hit(cx, limit, &[&ip, endpoint]).await;
        }
    }
    if ok { Ok(None) } else { Err(Fail::Abort(429)) }
}
