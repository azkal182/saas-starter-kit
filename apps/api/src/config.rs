use base64::{Engine, engine::general_purpose::STANDARD};
use rand::RngCore;
use std::env;

#[derive(Clone, Debug)]
pub struct OidcConfig {
    pub issuer: String,
    pub client_id: String,
    pub client_secret: Option<String>,
    pub redirect_uri: String,
    pub allow_insecure_localhost_tls: bool,
}

#[derive(Clone, Debug)]
pub struct AppConfig {
    pub session_encryption_key: [u8; 32],
    pub session_idle_seconds: i64,
    pub session_absolute_seconds: i64,
    pub signup_enabled: bool,
    pub oidc: Option<OidcConfig>,
}

impl AppConfig {
    pub fn from_env() -> Result<Self, String> {
        let session_encryption_key = match env::var("SESSION_ENCRYPTION_KEY") {
            Ok(raw) if !raw.trim().is_empty() => {
                let decoded = STANDARD
                    .decode(raw.trim())
                    .map_err(|_| "SESSION_ENCRYPTION_KEY must be valid base64".to_owned())?;
                if decoded.len() != 32 {
                    return Err("SESSION_ENCRYPTION_KEY must decode to exactly 32 bytes".to_owned());
                }
                let mut key = [0u8; 32];
                key.copy_from_slice(&decoded);
                key
            }
            _ => {
                let mut key = [0u8; 32];
                rand::rng().fill_bytes(&mut key);
                key
            }
        };

        let session_idle_seconds = parse_positive_i64("SESSION_IDLE_SECONDS", 1800)?;
        let session_absolute_seconds = parse_positive_i64("SESSION_ABSOLUTE_SECONDS", 604_800)?;
        let signup_enabled = env::var("SIGNUP_ENABLED")
            .map(|v| !matches!(v.trim().to_ascii_lowercase().as_str(), "false" | "0" | "no"))
            .unwrap_or(true);

        let oidc = match (env::var("OIDC_ISSUER"), env::var("OIDC_CLIENT_ID")) {
            (Ok(issuer), Ok(client_id))
                if !issuer.trim().is_empty() && !client_id.trim().is_empty() =>
            {
                let client_secret = env::var("OIDC_CLIENT_SECRET")
                    .ok()
                    .map(|s| s.trim().to_owned())
                    .filter(|s| !s.is_empty());
                let redirect_uri = env::var("OIDC_REDIRECT_URI")
                    .ok()
                    .map(|s| s.trim().to_owned())
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| "http://127.0.0.1:5173/api/v1/auth/callback".to_owned());
                let allow_insecure_localhost_tls = env::var("OIDC_ALLOW_INSECURE_LOCALHOST_TLS")
                    .map(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "true" | "1"))
                    .unwrap_or(false);
                Some(OidcConfig {
                    issuer: issuer.trim().to_owned(),
                    client_id: client_id.trim().to_owned(),
                    client_secret,
                    redirect_uri,
                    allow_insecure_localhost_tls,
                })
            }
            _ => None,
        };

        Ok(Self {
            session_encryption_key,
            session_idle_seconds,
            session_absolute_seconds,
            signup_enabled,
            oidc,
        })
    }

    pub fn for_test() -> Self {
        let mut key = [0u8; 32];
        rand::rng().fill_bytes(&mut key);
        Self {
            session_encryption_key: key,
            session_idle_seconds: 1800,
            session_absolute_seconds: 604_800,
            signup_enabled: true,
            oidc: None,
        }
    }
}

fn parse_positive_i64(name: &str, default: i64) -> Result<i64, String> {
    match env::var(name) {
        Ok(raw) if !raw.trim().is_empty() => {
            let value = raw
                .trim()
                .parse::<i64>()
                .map_err(|_| format!("{name} must be a positive integer"))?;
            if value <= 0 {
                return Err(format!("{name} must be a positive integer"));
            }
            Ok(value)
        }
        _ => Ok(default),
    }
}
