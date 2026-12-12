use axum::{
    extract::FromRequestParts,
    http::{header::AUTHORIZATION, request::Parts, StatusCode},
};
use jsonwebtoken::{decode, decode_header, Algorithm, DecodingKey, Validation};
use reqwest::Client;
use serde::Deserialize;
use std::{
    collections::HashMap,
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::sync::RwLock;

use crate::state::AppState;

const JWKS_CACHE_TTL: Duration = Duration::from_secs(3600);

#[derive(Debug, Clone)]
pub struct AuthUser {
    pub user_id: String,
}

#[derive(Debug, Deserialize)]
struct JwksResponse {
    keys: Vec<JwkKey>,
}

#[derive(Debug, Clone, Deserialize)]
struct JwkKey {
    kid: Option<String>,
    kty: String,
    n: Option<String>,
    e: Option<String>,
}

#[derive(Debug, Deserialize)]
struct EntraClaims {
    sub: String,
    oid: Option<String>,
    preferred_username: Option<String>,
    email: Option<String>,
    upn: Option<String>,
    iss: String,
}

struct CachedJwks {
    keys: HashMap<String, (String, String)>, // kid -> (n, e)
    fetched_at: Instant,
}

#[derive(Clone)]
pub struct EntraAuth {
    tenant_id: String,
    client_id: String,
    jwks_url: String,
    allowed_issuers: Vec<String>,
    allowed_audiences: Vec<String>,
    client: Client,
    cache: Arc<RwLock<Option<CachedJwks>>>,
}

impl EntraAuth {
    pub fn new(tenant_id: String, client_id: String) -> Self {
        let tenant = tenant_id.trim().to_string();
        let client = client_id.trim().to_string();

        let jwks_url = format!(
            "https://login.microsoftonline.com/{}/discovery/v2.0/keys",
            tenant
        );

        let allowed_issuers = vec![
            format!("https://login.microsoftonline.com/{}/v2.0", tenant),
            format!("https://sts.windows.net/{}/", tenant),
        ];

        let allowed_audiences = vec![client.clone(), format!("api://{}", client)];

        Self {
            tenant_id: tenant,
            client_id: client,
            jwks_url,
            allowed_issuers,
            allowed_audiences,
            client: Client::new(),
            cache: Arc::new(RwLock::new(None)),
        }
    }

    async fn fetch_jwks(&self) -> Result<HashMap<String, (String, String)>, String> {
        let resp = self
            .client
            .get(&self.jwks_url)
            .send()
            .await
            .map_err(|e| format!("Entra JWKS alınamadı: {}", e))?;

        if !resp.status().is_success() {
            return Err(format!("Entra JWKS HTTP hatası: {}", resp.status()));
        }

        let jwks: JwksResponse = resp
            .json()
            .await
            .map_err(|e| format!("Entra JWKS parse hatası: {}", e))?;

        let mut map = HashMap::new();
        for key in jwks.keys {
            if key.kty == "RSA" {
                if let (Some(kid), Some(n), Some(e)) = (key.kid, key.n, key.e) {
                    map.insert(kid, (n, e));
                }
            }
        }

        let mut guard = self.cache.write().await;
        *guard = Some(CachedJwks {
            keys: map.clone(),
            fetched_at: Instant::now(),
        });

        Ok(map)
    }

    async fn get_rsa_components(&self, kid: &str) -> Result<(String, String), String> {
        {
            let guard = self.cache.read().await;
            if let Some(cached) = guard.as_ref() {
                if cached.fetched_at.elapsed() < JWKS_CACHE_TTL {
                    if let Some(pair) = cached.keys.get(kid) {
                        return Ok(pair.clone());
                    }
                }
            }
        }

        let fresh = self.fetch_jwks().await?;
        fresh
            .get(kid)
            .cloned()
            .ok_or_else(|| format!("JWKS içinde eşleşen anahtar bulunamadı (kid={})", kid))
    }

    pub async fn validate_token(&self, token: &str) -> Result<AuthUser, (StatusCode, String)> {
        if self.tenant_id.is_empty() || self.client_id.is_empty() {
            return Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                "Sunucuda ENTRA_TENANT_ID veya ENTRA_CLIENT_ID yapılandırılmamış.".to_string(),
            ));
        }

        let header = decode_header(token).map_err(|_| {
            (
                StatusCode::UNAUTHORIZED,
                "Geçersiz JWT başlığı.".to_string(),
            )
        })?;

        if header.alg != Algorithm::RS256 {
            return Err((
                StatusCode::UNAUTHORIZED,
                "Desteklenmeyen JWT algoritması (RS256 bekleniyor).".to_string(),
            ));
        }

        let kid = header.kid.ok_or((
            StatusCode::UNAUTHORIZED,
            "JWT başlığında 'kid' alanı eksik.".to_string(),
        ))?;

        let (n, e) = self
            .get_rsa_components(&kid)
            .await
            .map_err(|err| (StatusCode::UNAUTHORIZED, err))?;

        let decoding_key = DecodingKey::from_rsa_components(&n, &e).map_err(|_| {
            (
                StatusCode::UNAUTHORIZED,
                "RSA doğrulama anahtarı oluşturulamadı.".to_string(),
            )
        })?;

        let mut validation = Validation::new(Algorithm::RS256);
        validation.set_audience(&self.allowed_audiences);
        validation.set_issuer(&self.allowed_issuers);
        validation.validate_exp = true;

        let token_data = decode::<EntraClaims>(token, &decoding_key, &validation).map_err(|err| {
            tracing::warn!("Entra ID token doğrulama hatası: {}", err);
            (
                StatusCode::UNAUTHORIZED,
                "Geçersiz veya süresi dolmuş Entra ID token'ı.".to_string(),
            )
        })?;

        let claims = token_data.claims;
        if !self.allowed_issuers.iter().any(|iss| iss == &claims.iss) {
            return Err((
                StatusCode::UNAUTHORIZED,
                "Geçersiz token issuer.".to_string(),
            ));
        }

        let user_id = claims
            .preferred_username
            .or(claims.email)
            .or(claims.upn)
            .or(claims.oid)
            .unwrap_or(claims.sub);

        Ok(AuthUser { user_id })
    }
}

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = (StatusCode, String);

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let auth_header = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .ok_or((
                StatusCode::UNAUTHORIZED,
                "Authorization: Bearer <token> başlığı gerekli.".to_string(),
            ))?;

        let token = auth_header
            .strip_prefix("Bearer ")
            .or_else(|| auth_header.strip_prefix("bearer "))
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .ok_or((
                StatusCode::UNAUTHORIZED,
                "Geçersiz Authorization başlık formatı.".to_string(),
            ))?;

        state.auth.validate_token(token).await
    }
}
