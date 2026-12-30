use crate::{
    core::{config::Config, error::ApiError},
    domain::scopes::OAuthScope,
};
use http::StatusCode;
use reqwest::Client;
use serde::Deserialize;
use std::{
    collections::HashMap,
    time::{Duration, Instant},
};
use tokio::sync::Mutex;
use tracing::{info, warn};

#[derive(Clone)]
struct CachedToken {
    access_token: String,
    expires_at: Instant,
}

#[derive(Deserialize)]
struct OAuthTokenResponse {
    access_token: String,
    expires_in: u64,
}

pub struct TokenManager {
    client: Client,
    oauth_base_url: String,
    client_id: String,
    client_secret: String,
    legacy_content_scope: bool,
    tokens: Mutex<HashMap<String, CachedToken>>,
}

impl TokenManager {
    pub fn new(client: Client, config: &Config) -> Self {
        Self {
            client,
            oauth_base_url: config.quran_oauth_base_url.trim_end_matches('/').to_owned(),
            client_id: config.quran_client_id.clone(),
            client_secret: config.quran_client_secret.clone(),
            legacy_content_scope: config.quran_oauth_legacy_scope,
            tokens: Mutex::new(HashMap::new()),
        }
    }

    pub fn scope_name(&self, scope: OAuthScope) -> &'static str {
        scope.as_str(self.legacy_content_scope)
    }

    pub async fn access_token(&self, scope: OAuthScope) -> Result<String, ApiError> {
        let scope_key = self.scope_name(scope);
        let mut cache = self.tokens.lock().await;

        if let Some(cached) = cache.get(scope_key)
            && Instant::now() < cached.expires_at
        {
            return Ok(cached.access_token.clone());
        }

        let token_url = format!("{}/oauth2/token", self.oauth_base_url);
        let response = self
            .client
            .post(token_url)
            .basic_auth(&self.client_id, Some(&self.client_secret))
            .form(&[("grant_type", "client_credentials"), ("scope", scope_key)])
            .send()
            .await
            .map_err(|error| {
                warn!(
                    upstream = "quran_foundation_oauth",
                    scope = scope_key,
                    error = %error,
                    "OAuth token request failed"
                );
                ApiError::Upstream
            })?;

        let status = response.status();
        if status == StatusCode::FORBIDDEN {
            warn!(
                upstream = "quran_foundation_oauth",
                scope = scope_key,
                status = status.as_u16(),
                "OAuth scope denied"
            );
            return Err(ApiError::Forbidden(format!(
                "Client credentials are not authorized for scope '{scope_key}'"
            )));
        }
        if status == StatusCode::UNAUTHORIZED {
            warn!(
                upstream = "quran_foundation_oauth",
                scope = scope_key,
                status = status.as_u16(),
                "OAuth client authentication failed"
            );
            return Err(ApiError::Unauthorized);
        }
        if status == StatusCode::TOO_MANY_REQUESTS {
            return Err(ApiError::RateLimited);
        }
        if !status.is_success() {
            warn!(
                upstream = "quran_foundation_oauth",
                scope = scope_key,
                status = status.as_u16(),
                "OAuth token endpoint returned error"
            );
            return Err(ApiError::Upstream);
        }

        let payload = response
            .json::<OAuthTokenResponse>()
            .await
            .map_err(|error| {
                warn!(
                    upstream = "quran_foundation_oauth",
                    scope = scope_key,
                    error = %error,
                    "OAuth token response decoding failed"
                );
                ApiError::UpstreamDecode
            })?;

        let safe_lifetime = payload.expires_in.saturating_sub(60).max(1);
        let expires_at = Instant::now() + Duration::from_secs(safe_lifetime);
        let access_token = payload.access_token;

        cache.insert(
            scope_key.to_owned(),
            CachedToken {
                access_token: access_token.clone(),
                expires_at,
            },
        );

        info!(
            upstream = "quran_foundation_oauth",
            scope = scope_key,
            expires_in = payload.expires_in,
            "OAuth access token acquired"
        );

        Ok(access_token)
    }

    pub async fn invalidate(&self, scope: OAuthScope, rejected_token: &str) {
        let scope_key = self.scope_name(scope);
        let mut cache = self.tokens.lock().await;
        if let Some(cached) = cache.get(scope_key)
            && cached.access_token == rejected_token
        {
            cache.remove(scope_key);
        }
    }

    pub async fn cached_scope_count(&self) -> usize {
        self.tokens.lock().await.len()
    }
}
