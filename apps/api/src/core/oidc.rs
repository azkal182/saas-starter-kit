use crate::config::OidcConfig;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use ed25519_dalek::{Signature, VerifyingKey};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct OidcDiscovery {
    pub issuer: String,
    pub authorization_endpoint: String,
    pub token_endpoint: String,
    pub jwks_uri: String,
}

#[derive(Debug, Deserialize)]
pub struct JwkSet {
    pub keys: Vec<JwkKey>,
}

#[derive(Debug, Deserialize)]
pub struct JwkKey {
    pub kid: Option<String>,
    pub kty: String,
    pub crv: Option<String>,
    pub x: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct TokenResponse {
    pub access_token: Option<String>,
    pub refresh_token: Option<String>,
    pub id_token: Option<String>,
}

#[derive(Debug, Clone)]
pub struct VerifiedIdentity {
    pub issuer: String,
    pub subject: String,
    pub email: String,
    pub display_name: String,
}

#[derive(Debug, Deserialize)]
struct JwtHeader {
    alg: String,
    kid: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum AudienceClaim {
    Single(String),
    Multiple(Vec<String>),
}

#[derive(Debug, Deserialize)]
struct IdTokenClaims {
    iss: String,
    sub: String,
    aud: AudienceClaim,
    azp: Option<String>,
    nonce: Option<String>,
    exp: i64,
    iat: i64,
    email: Option<String>,
    email_verified: Option<bool>,
    name: Option<String>,
    preferred_username: Option<String>,
}

pub fn build_http_client(allow_insecure_localhost_tls: bool) -> Result<reqwest::Client, String> {
    let mut builder = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(std::time::Duration::from_secs(10));
    if allow_insecure_localhost_tls {
        builder = builder.danger_accept_invalid_certs(true);
    }
    builder
        .build()
        .map_err(|e| format!("failed to build HTTP client: {e}"))
}

pub async fn fetch_discovery(
    http: &reqwest::Client,
    config: &OidcConfig,
) -> Result<OidcDiscovery, String> {
    let url = format!(
        "{}/.well-known/openid-configuration",
        config.issuer.trim_end_matches('/')
    );
    let resp = http
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("OIDC discovery request failed: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("OIDC discovery returned HTTP {}", resp.status()));
    }
    let metadata: OidcDiscovery = resp
        .json()
        .await
        .map_err(|e| format!("invalid OIDC discovery JSON: {e}"))?;
    if metadata.issuer != config.issuer {
        return Err("OIDC discovery issuer mismatch".to_owned());
    }
    Ok(metadata)
}

pub async fn exchange_code(
    http: &reqwest::Client,
    config: &OidcConfig,
    token_endpoint: &str,
    code: &str,
    code_verifier: &str,
) -> Result<TokenResponse, String> {
    let mut form = vec![
        ("grant_type", "authorization_code"),
        ("code", code),
        ("redirect_uri", config.redirect_uri.as_str()),
        ("client_id", config.client_id.as_str()),
        ("code_verifier", code_verifier),
    ];
    if let Some(secret) = config.client_secret.as_deref() {
        form.push(("client_secret", secret));
    }
    let resp = http
        .post(token_endpoint)
        .form(&form)
        .send()
        .await
        .map_err(|e| format!("OIDC token exchange request failed: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!(
            "OIDC token exchange returned HTTP {}",
            resp.status()
        ));
    }
    resp.json::<TokenResponse>()
        .await
        .map_err(|e| format!("invalid OIDC token response: {e}"))
}

pub async fn fetch_jwks(http: &reqwest::Client, jwks_uri: &str) -> Result<JwkSet, String> {
    let resp = http
        .get(jwks_uri)
        .send()
        .await
        .map_err(|e| format!("JWKS request failed: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("JWKS returned HTTP {}", resp.status()));
    }
    resp.json::<JwkSet>()
        .await
        .map_err(|e| format!("invalid JWKS JSON: {e}"))
}

pub fn verify_id_token_with_jwks(
    id_token: &str,
    expected_issuer: &str,
    expected_client_id: &str,
    expected_nonce: &str,
    now_unix: i64,
    jwks: &JwkSet,
) -> Result<VerifiedIdentity, String> {
    let mut parts = id_token.split('.');
    let (Some(header_b64), Some(claims_b64), Some(sig_b64), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err("ID token must have 3 JWT segments".to_owned());
    };

    let header_bytes = URL_SAFE_NO_PAD
        .decode(header_b64)
        .map_err(|_| "invalid ID token header base64".to_owned())?;
    let header: JwtHeader = serde_json::from_slice(&header_bytes)
        .map_err(|_| "invalid ID token header JSON".to_owned())?;
    if header.alg != "EdDSA" {
        return Err("unsupported ID token algorithm".to_owned());
    }

    let matching_keys: Vec<&JwkKey> = jwks
        .keys
        .iter()
        .filter(|k| {
            k.kty == "OKP"
                && k.crv.as_deref() == Some("Ed25519")
                && match (&header.kid, &k.kid) {
                    (Some(h_kid), Some(k_kid)) => h_kid == k_kid,
                    (None, _) => true,
                    (Some(_), None) => false,
                }
        })
        .collect();
    if matching_keys.len() != 1 {
        return Err("no unique matching Ed25519 signing key".to_owned());
    }

    let public_b64 = matching_keys[0]
        .x
        .as_deref()
        .ok_or_else(|| "signing key missing x coordinate".to_owned())?;
    let public_bytes = URL_SAFE_NO_PAD
        .decode(public_b64)
        .map_err(|_| "invalid JWK public key base64".to_owned())?;
    let public_array: [u8; 32] = public_bytes
        .try_into()
        .map_err(|_| "invalid Ed25519 public key length".to_owned())?;
    let verifying_key = VerifyingKey::from_bytes(&public_array)
        .map_err(|_| "invalid Ed25519 public key".to_owned())?;

    let sig_bytes = URL_SAFE_NO_PAD
        .decode(sig_b64)
        .map_err(|_| "invalid ID token signature base64".to_owned())?;
    let sig_array: [u8; 64] = sig_bytes
        .try_into()
        .map_err(|_| "invalid Ed25519 signature length".to_owned())?;
    let signature = Signature::from_bytes(&sig_array);

    let signing_input = format!("{header_b64}.{claims_b64}");
    verifying_key
        .verify_strict(signing_input.as_bytes(), &signature)
        .map_err(|_| "ID token signature verification failed".to_owned())?;

    let claims_bytes = URL_SAFE_NO_PAD
        .decode(claims_b64)
        .map_err(|_| "invalid ID token claims base64".to_owned())?;
    let claims: IdTokenClaims = serde_json::from_slice(&claims_bytes)
        .map_err(|_| "invalid ID token claims JSON".to_owned())?;

    if claims.iss != expected_issuer {
        return Err("ID token issuer mismatch".to_owned());
    }
    let aud_ok = match &claims.aud {
        AudienceClaim::Single(aud) => aud == expected_client_id,
        AudienceClaim::Multiple(auds) => {
            auds.iter().any(|a| a == expected_client_id)
                && (auds.len() == 1 || claims.azp.as_deref() == Some(expected_client_id))
        }
    };
    if !aud_ok {
        return Err("ID token audience mismatch".to_owned());
    }
    if claims.nonce.as_deref() != Some(expected_nonce) {
        return Err("ID token nonce mismatch".to_owned());
    }
    if claims.exp <= now_unix || claims.iat <= 0 || claims.iat > now_unix + 60 {
        return Err("ID token expired or invalid timestamps".to_owned());
    }
    if claims.sub.trim().is_empty() {
        return Err("ID token missing subject".to_owned());
    }
    if claims.email_verified != Some(true) {
        return Err("email_verified must be true before activation".to_owned());
    }
    let email = claims
        .email
        .as_deref()
        .map(str::trim)
        .filter(|e| !e.is_empty() && e.contains('@'))
        .ok_or_else(|| "ID token missing valid email".to_owned())?
        .to_owned();
    let display_name = claims
        .name
        .as_deref()
        .or(claims.preferred_username.as_deref())
        .map(str::trim)
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| email.split('@').next().unwrap_or("User"))
        .chars()
        .take(255)
        .collect();

    Ok(VerifiedIdentity {
        issuer: claims.iss,
        subject: claims.sub,
        email,
        display_name,
    })
}

#[cfg(test)]
mod tests {
    use super::{JwkKey, JwkSet, verify_id_token_with_jwks};
    use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
    use ed25519_dalek::{Signer, SigningKey};

    fn sign_jwt(
        signing_key: &SigningKey,
        kid: &str,
        claims: &serde_json::Value,
    ) -> (String, JwkSet) {
        let header = serde_json::json!({ "alg": "EdDSA", "typ": "JWT", "kid": kid });
        let h_b64 = URL_SAFE_NO_PAD.encode(serde_json::to_vec(&header).unwrap());
        let c_b64 = URL_SAFE_NO_PAD.encode(serde_json::to_vec(claims).unwrap());
        let signing_input = format!("{h_b64}.{c_b64}");
        let sig = signing_key.sign(signing_input.as_bytes());
        let s_b64 = URL_SAFE_NO_PAD.encode(sig.to_bytes());
        let token = format!("{signing_input}.{s_b64}");
        let jwks = JwkSet {
            keys: vec![JwkKey {
                kid: Some(kid.to_owned()),
                kty: "OKP".to_owned(),
                crv: Some("Ed25519".to_owned()),
                x: Some(URL_SAFE_NO_PAD.encode(signing_key.verifying_key().to_bytes())),
            }],
        };
        (token, jwks)
    }

    #[test]
    fn verifies_valid_ed25519_id_token_and_rejects_bad_claims_or_signature() {
        let signing_key = SigningKey::from_bytes(&[7u8; 32]);
        let now = 1_700_000_000;
        let claims = serde_json::json!({
            "iss": "https://localhost:8443/auth/v1/",
            "sub": "user-123",
            "aud": "saas-web",
            "nonce": "nonce-abc",
            "exp": now + 300,
            "iat": now,
            "email": "alice@example.com",
            "email_verified": true,
            "name": "Alice"
        });
        let (token, jwks) = sign_jwt(&signing_key, "key-1", &claims);

        let verified = verify_id_token_with_jwks(
            &token,
            "https://localhost:8443/auth/v1/",
            "saas-web",
            "nonce-abc",
            now,
            &jwks,
        )
        .unwrap();
        assert_eq!(verified.subject, "user-123");
        assert_eq!(verified.email, "alice@example.com");
        assert_eq!(verified.display_name, "Alice");

        assert!(
            verify_id_token_with_jwks(
                &token,
                "https://localhost:8443/auth/v1/",
                "saas-web",
                "wrong-nonce",
                now,
                &jwks,
            )
            .is_err()
        );

        let unverified_claims = serde_json::json!({
            "iss": "https://localhost:8443/auth/v1/",
            "sub": "user-123",
            "aud": "saas-web",
            "nonce": "nonce-abc",
            "exp": now + 300,
            "iat": now,
            "email": "alice@example.com",
            "email_verified": false,
            "name": "Alice"
        });
        let (unverified_token, unverified_jwks) =
            sign_jwt(&signing_key, "key-1", &unverified_claims);
        assert!(
            verify_id_token_with_jwks(
                &unverified_token,
                "https://localhost:8443/auth/v1/",
                "saas-web",
                "nonce-abc",
                now,
                &unverified_jwks,
            )
            .is_err()
        );
    }
}
