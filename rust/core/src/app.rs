//! App state built once at start: configuration from the same environment variables, the
//! Postgres pool, Redis, templates and the static asset manifest (`_configure_app`).

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{Context, Result, bail};
use hmac::{Hmac, KeyInit, Mac};
use minijinja::value::Value;
use sha2::{Digest, Sha256};
use sqlx::postgres::PgConnectOptions;

use crate::flask_session::Codec;
use crate::templates::Templates;

pub struct Config {
    pub secret_key: String,
    pub session_cookie_secure: bool,
    pub max_content_length: usize,
    pub database_url: String,
    /// The role the app works as (`DATABASE_APP_USER`); unset: the user of `database_url`.
    pub database_app_user: Option<String>,
    pub rbac_enforce: String,
    pub redis_url: String,
    pub limiter_storage: String,
}

impl Config {
    pub fn from_env() -> Result<Config> {
        let env = |k: &str| std::env::var(k).ok();
        let secret_key = match env("SECRET_KEY").filter(|s| !s.is_empty()) {
            Some(k) => k,
            None if env("DEBUG_MODE").unwrap_or_default().to_lowercase() == "true" => {
                tracing::warn!(
                    "SECRET_KEY not set! Using a temporary key for development. Sessions will be invalidated on restart."
                );
                hex::encode(rand::random::<[u8; 32]>())
            }
            None => bail!("SECRET_KEY env var is required"),
        };
        if secret_key == "your_very_secret_key" {
            bail!(
                "SECRET_KEY is the sample value from .env.example, so anyone could sign their own session. Set a random value; everyone then signs in again."
            );
        }
        if let Some(key) = env("ENCRYPTION_KEY") {
            crate::crypto::reject_published_encryption_key(&key)?;
        }
        let rbac = env("RBAC_ENFORCE")
            .unwrap_or_else(|| "on".into())
            .trim()
            .to_lowercase();
        let testing = env("TESTING").unwrap_or_default().to_lowercase() == "true";
        let secure_default = if testing { "false" } else { "true" };
        let max_kb = env("MAX_CONTENT_LENGTH_KB").unwrap_or_else(|| "1024".into());
        let max_kb: usize = if !max_kb.is_empty() && max_kb.chars().all(|c| c.is_ascii_digit()) {
            max_kb.parse().unwrap_or(1024)
        } else {
            1024
        };
        let redis_url = redis_uri(
            env("REDIS_PASSWORD").as_deref(),
            &env("REDIS_HOST").unwrap_or_else(|| "localhost".into()),
            &env("REDIS_PORT").unwrap_or_else(|| "6379".into()),
            0,
        );
        Ok(Config {
            secret_key,
            session_cookie_secure: env("SESSION_COOKIE_SECURE")
                .unwrap_or_else(|| secure_default.into())
                .to_lowercase()
                == "true",
            max_content_length: max_kb * 1024,
            // No built-in credentials: a missing DATABASE_URL is a configuration error.
            database_url: env("DATABASE_URL")
                .filter(|u| !u.is_empty())
                .ok_or_else(|| anyhow::anyhow!("DATABASE_URL must be set"))?,
            database_app_user: env("DATABASE_APP_USER").filter(|u| !u.is_empty()),
            rbac_enforce: if ["off", "log", "on"].contains(&rbac.as_str()) {
                rbac
            } else {
                "on".into()
            },
            limiter_storage: env("LIMITER_STORAGE_URI")
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| redis_url.clone()),
            redis_url,
        })
    }
}

impl Config {
    /// The connection of `DATABASE_URL`, whose user owns the schema.
    pub fn owner_options(&self) -> Result<PgConnectOptions> {
        self.database_url
            .replacen("postgresql+psycopg2://", "postgresql://", 1)
            .parse()
            .context("database URL")
    }

    /// The password of `database_app_user`: derived, so that every process of the stack knows it.
    pub fn app_role_password(&self) -> String {
        let mut mac =
            Hmac::<Sha256>::new_from_slice(self.secret_key.as_bytes()).expect("any key length");
        mac.update(b"hookwise database role");
        hex::encode(mac.finalize().into_bytes())
    }
}

/// `build_redis_uri`: the password URL-quoted with no safe characters.
pub fn redis_uri(password: Option<&str>, host: &str, port: &str, db: u32) -> String {
    match password.filter(|p| !p.is_empty()) {
        Some(p) => format!("redis://:{}@{host}:{port}/{db}", crate::web::quote(p, "")),
        None => format!("redis://{host}:{port}/{db}"),
    }
}

/// Content versions of every file under `static/` (first 12 hex digits of SHA-256).
pub struct StaticAssets {
    pub root: PathBuf,
    versions: HashMap<String, String>,
}

impl StaticAssets {
    pub(crate) fn build(root: &Path) -> Result<StaticAssets> {
        let mut versions = HashMap::new();
        let mut stack = vec![root.to_path_buf()];
        while let Some(dir) = stack.pop() {
            for entry in
                std::fs::read_dir(&dir).with_context(|| format!("reading {}", dir.display()))?
            {
                let path = entry?.path();
                if path.is_dir() {
                    stack.push(path);
                } else if path.is_file() {
                    let rel = path
                        .strip_prefix(root)?
                        .to_string_lossy()
                        .replace('\\', "/");
                    let digest = hex::encode(Sha256::digest(std::fs::read(&path)?));
                    versions.insert(rel, digest[..12].to_string());
                }
            }
        }
        Ok(StaticAssets {
            root: root.to_path_buf(),
            versions,
        })
    }

    /// `_canonical_static_asset_name` then the manifest lookup.
    pub fn version(&self, filename: &str) -> Option<&str> {
        if filename.is_empty()
            || filename.starts_with('/')
            || filename.contains('\\')
            || filename.contains('\0')
        {
            return None;
        }
        let mut segments: Vec<&str> = Vec::new();
        for seg in filename.split('/') {
            match seg {
                "" | "." => {}
                ".." => {
                    segments.pop()?;
                }
                s => segments.push(s),
            }
        }
        if segments.is_empty() {
            return None;
        }
        self.versions.get(&segments.join("/")).map(String::as_str)
    }
}

pub struct App {
    pub config: Config,
    pub root: PathBuf,
    pub db: sqlx::PgPool,
    pub redis: redis::aio::ConnectionManager,
    /// flask-limiter's storage (`LIMITER_STORAGE_URI`); the same connection when it is unset.
    pub limiter_redis: redis::aio::ConnectionManager,
    pub codec: Codec,
    pub templates: Templates,
    pub static_assets: Arc<StaticAssets>,
}

/// Where templates/ and static/ live: HOOKWISE_ROOT, else the working directory.
pub fn root_dir() -> PathBuf {
    std::env::var_os("HOOKWISE_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| ".".into()))
}

impl App {
    pub async fn start() -> Result<Arc<App>> {
        let config = Config::from_env()?;
        crate::proxyfix::warn_on_risky_trust();
        let root = root_dir();
        let static_assets = Arc::new(StaticAssets::build(&root.join("static"))?);
        let mut options = config.owner_options()?;
        if let Some(role) = &config.database_app_user {
            options = options.username(role).password(&config.app_role_password());
        }
        let db = sqlx::postgres::PgPoolOptions::new()
            .max_connections(30)
            .connect_lazy_with(options);
        // Bounded waits, so a stalled Redis fails a call instead of hanging it (nothing blocking
        // runs on this connection; the worker's BLMOVE has its own).
        let bounded = || {
            redis::aio::ConnectionManagerConfig::new()
                .set_connection_timeout(Some(std::time::Duration::from_secs(5)))
                .set_response_timeout(Some(std::time::Duration::from_secs(5)))
        };
        let redis = redis::aio::ConnectionManager::new_with_config(
            redis::Client::open(config.redis_url.as_str())?,
            bounded(),
        )
        .await
        .context("connecting to Redis")?;
        // shortcut: only redis:// and unix:// work as LIMITER_STORAGE_URI (no TLS feature);
        // flask-limiter's memory://, rediss:// or redis+sentinel:// stop the start here.
        let limiter_redis = if config.limiter_storage == config.redis_url {
            redis.clone()
        } else {
            let client = redis::Client::open(config.limiter_storage.as_str())
                .context("LIMITER_STORAGE_URI")?;
            redis::aio::ConnectionManager::new_with_config(client, bounded())
                .await
                .context("connecting to LIMITER_STORAGE_URI")?
        };
        let mut globals: BTreeMap<&'static str, Value> = BTreeMap::new();
        let assets = static_assets.clone();
        globals.insert(
            "static_asset",
            Value::from_function(
                move |filename: String| -> std::result::Result<String, minijinja::Error> {
                    let v = assets.version(&filename).ok_or_else(|| {
                        minijinja::Error::new(
                            minijinja::ErrorKind::InvalidOperation,
                            format!("Unknown static asset: {filename}"),
                        )
                    })?;
                    crate::routes::url_for(
                        "static",
                        &[
                            ("filename".into(), filename.clone()),
                            ("v".into(), v.to_string()),
                        ],
                    )
                    .map_err(|e| minijinja::Error::new(minijinja::ErrorKind::InvalidOperation, e))
                },
            ),
        );
        globals.insert(
            "connectwise_ticket_url",
            Value::from_function(|ticket: Value| crate::connectwise_urls::ticket_url(&ticket)),
        );
        globals.insert(
            "connectwise_ticket_url_template",
            Value::from_function(crate::connectwise_urls::ticket_url_template),
        );
        let templates = Templates::load(&root, globals);
        Ok(Arc::new(App {
            codec: Codec::new(&config.secret_key),
            config,
            root,
            db,
            redis,
            limiter_redis,
            templates,
            static_assets,
        }))
    }

    pub fn rbac_mode(&self) -> &str {
        &self.config.rbac_enforce
    }
}
