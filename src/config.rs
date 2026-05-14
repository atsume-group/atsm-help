//! Process configuration, read once from the environment at startup.
//!
//! This is a system boundary: every value is validated here so the rest of the
//! code can assume a well-formed `Config`. Secrets are read from the environment
//! (injected via `fly secrets` in production); they are never logged.

use std::{env, fmt};

use anyhow::{anyhow, Context, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppEnv {
    Development,
    Staging,
    Production,
}

impl AppEnv {
    pub fn is_production(self) -> bool {
        matches!(self, AppEnv::Production)
    }
}

impl fmt::Display for AppEnv {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            AppEnv::Development => "development",
            AppEnv::Staging => "staging",
            AppEnv::Production => "production",
        };
        f.write_str(s)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ManualSourceKind {
    /// Read manuals from a local directory (dev / tests).
    Local,
    /// Clone + pull manuals from a git remote (production).
    Git,
}

/// Fully-validated process configuration.
#[derive(Clone)]
pub struct Config {
    pub app_host: String,
    pub app_port: u16,
    pub app_env: AppEnv,

    pub database_url: String,

    /// Phase 0 tenant-wide shared PIN (plaintext compare target; short-lived gate).
    pub initial_tenant_pin: String,

    /// 64-byte key for private (encrypted) cookies.
    pub cookie_key: Vec<u8>,
    /// Optional Argon2id pepper mixed into worker PIN hashing (Phase 1).
    pub pin_pepper: Option<Vec<u8>>,

    pub manual_source: ManualSourceKind,
    pub manual_local_path: String,
    pub manual_git_url: String,
    pub manual_data_dir: String,

    /// GitHub webhook HMAC-SHA256 secret for `POST /webhook/manual-reload`.
    pub webhook_secret: String,

    pub photo_store_dir: String,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        // `.env` is a dev convenience; absence is fine (prod uses real env vars).
        let _ = dotenv_load();

        let app_env = match opt("APP_ENV").as_deref() {
            Some("production") => AppEnv::Production,
            Some("staging") => AppEnv::Staging,
            _ => AppEnv::Development,
        };

        let cookie_key = match opt("COOKIE_KEY") {
            Some(hexed) if !hexed.is_empty() => {
                let bytes = hex::decode(hexed.trim()).context("COOKIE_KEY must be hex-encoded")?;
                if bytes.len() < 64 {
                    return Err(anyhow!(
                        "COOKIE_KEY must decode to >= 64 bytes (got {})",
                        bytes.len()
                    ));
                }
                bytes
            }
            _ if app_env.is_production() => {
                return Err(anyhow!("COOKIE_KEY is required in production"));
            }
            _ => {
                // Dev fallback: ephemeral key. Sessions reset on restart — fine for dev.
                tracing::warn!("COOKIE_KEY unset — generating an ephemeral dev key");
                random_bytes(64)
            }
        };

        let pin_pepper = match opt("PIN_PEPPER") {
            Some(hexed) if !hexed.is_empty() => {
                Some(hex::decode(hexed.trim()).context("PIN_PEPPER must be hex-encoded")?)
            }
            _ => None,
        };

        let webhook_secret = match opt("WEBHOOK_SECRET") {
            Some(s) if !s.is_empty() => s,
            _ if app_env.is_production() => {
                return Err(anyhow!("WEBHOOK_SECRET is required in production"));
            }
            _ => {
                tracing::warn!("WEBHOOK_SECRET unset — webhook endpoint will reject all calls");
                String::new()
            }
        };

        let manual_source = match opt("MANUAL_SOURCE").as_deref() {
            Some("git") => ManualSourceKind::Git,
            _ => ManualSourceKind::Local,
        };

        Ok(Config {
            app_host: opt("APP_HOST").unwrap_or_else(|| "0.0.0.0".into()),
            app_port: opt("APP_PORT")
                .map(|p| p.parse())
                .transpose()
                .context("APP_PORT must be a number")?
                .unwrap_or(8080),
            app_env,
            database_url: req("DATABASE_URL")?,
            initial_tenant_pin: opt("INITIAL_TENANT_PIN").unwrap_or_else(|| "000000".into()),
            cookie_key,
            pin_pepper,
            manual_source,
            manual_local_path: opt("MANUAL_LOCAL_PATH")
                .unwrap_or_else(|| "../../kitting-manuals".into()),
            manual_git_url: opt("MANUAL_GIT_URL").unwrap_or_default(),
            manual_data_dir: opt("MANUAL_DATA_DIR").unwrap_or_else(|| "/data/manuals".into()),
            webhook_secret,
            photo_store_dir: opt("PHOTO_STORE_DIR").unwrap_or_else(|| "/data/photos".into()),
        })
    }

    /// Bind address as `host:port`.
    pub fn bind_addr(&self) -> String {
        format!("{}:{}", self.app_host, self.app_port)
    }
}

fn opt(key: &str) -> Option<String> {
    env::var(key).ok().filter(|v| !v.is_empty())
}

fn req(key: &str) -> Result<String> {
    opt(key).ok_or_else(|| anyhow!("{key} is required"))
}

fn random_bytes(n: usize) -> Vec<u8> {
    use rand::RngCore;
    let mut buf = vec![0u8; n];
    rand::thread_rng().fill_bytes(&mut buf);
    buf
}

/// Minimal `.env` loader — `KEY=VALUE` lines, `#` comments. Avoids a dependency
/// for what is a two-line dev convenience. Existing env vars always win.
fn dotenv_load() -> Result<()> {
    let content = match std::fs::read_to_string(".env") {
        Ok(c) => c,
        Err(_) => return Ok(()),
    };
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            let k = k.trim();
            let v = v.trim().trim_matches('"');
            if env::var(k).is_err() {
                env::set_var(k, v);
            }
        }
    }
    Ok(())
}
