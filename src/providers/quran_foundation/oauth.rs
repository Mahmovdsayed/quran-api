use crate::{
    core::{config::Config, error::ApiError},
    domain::scopes::OAuthScope,
    infrastructure::singleflight::{FlightRole, SingleFlight},
};
use http::StatusCode;
use reqwest::Client;
use serde::Deserialize;
use std::{
    collections::HashMap,
    time::{Duration, Instant},
};
use tokio::sync::RwLock;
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

#[derive(Deserialize)]
struct OAuthErrorResponse {
    error: Option<String>,
    error_description: Option<String>,
}

pub struct TokenManager {
    client: Client,
    oauth_base_url: String,
    client_id: String,
    client_secret: String,
    legacy_content_scope: bool,
    token_timeout: Duration,
    tokens: RwLock<HashMap<String, CachedToken>>,
    in_flight: SingleFlight,
}

impl TokenManager {
    pub fn new(client: Client, config: &Config) -> Self {
        Self {
            client,
            oauth_base_url: config.quran_oauth_base_url.trim_end_matches('/').to_owned(),
            client_id: config.quran_client_id.clone(),
            client_secret: config.quran_client_secret.clone(),
            legacy_content_scope: config.quran_oauth_legacy_scope,
            token_timeout: Duration::from_secs(config.oauth_timeout_seconds.max(1)),
            tokens: RwLock::new(HashMap::new()),
            in_flight: SingleFlight::new(),
        }
    }

    pub fn scope_name(&self, scope: OAuthScope) -> &'static str {
        scope.as_str(self.legacy_content_scope)
    }

    async fn cached_token(&self, scope_key: &str) -> Option<String> {
        let guard = self.tokens.read().await;
        let cached = guard.get(scope_key)?;
        if Instant::now() < cached.expires_at {
            Some(cached.access_token.clone())
        } else {
            None
        }
    }

    pub async fn access_token(&self, scope: OAuthScope) -> Result<String, ApiError> {
        let scope_key = self.scope_name(scope);
        if let Some(token) = self.cached_token(scope_key).await {
            return Ok(token);
        }

        match self.in_flight.enter(scope_key).await {
            FlightRole::Follower(notify) => {
                let wait_limit = self.token_timeout.saturating_add(Duration::from_secs(2));
                let _ = tokio::time::timeout(wait_limit, notify.notified()).await;
                if let Some(token) = self.cached_token(scope_key).await {
                    return Ok(token);
                }
                self.fetch_and_cache(scope_key).await
            }
            FlightRole::Leader(_guard) => {
                if let Some(token) = self.cached_token(scope_key).await {
                    return Ok(token);
                }
                self.fetch_and_cache(scope_key).await
            }
        }
    }

    async fn fetch_and_cache(&self, scope_key: &str) -> Result<String, ApiError> {
        let started = Instant::now();
        let token_url = format!("{}/oauth2/token", self.oauth_base_url);
        let request = self
            .client
            .post(token_url)
            .basic_auth(&self.client_id, Some(&self.client_secret))
            .timeout(self.token_timeout)
            .form(&[("grant_type", "client_credentials"), ("scope", scope_key)])
            .send();

        let response = match tokio::time::timeout(self.token_timeout, request).await {
            Ok(Ok(resp)) => resp,
            Ok(Err(error)) => {
                warn!(
                    upstream = "quran_foundation_oauth",
                    scope = scope_key,
                    latency_ms = started.elapsed().as_millis() as u64,
                    error = %error,
                    "OAuth token request failed"
                );
                if error.is_timeout() {
                    return Err(ApiError::Unavailable);
                }
                return Err(ApiError::Upstream);
            }
            Err(_) => {
                warn!(
                    upstream = "quran_foundation_oauth",
                    scope = scope_key,
                    timeout_ms = self.token_timeout.as_millis() as u64,
                    "OAuth token request timed out"
                );
                return Err(ApiError::Unavailable);
            }
        };

        let status = response.status();
        if !status.is_success() {
            let oauth_error =
                tokio::time::timeout(self.token_timeout, response.json::<OAuthErrorResponse>())
                    .await
                    .ok()
                    .and_then(Result::ok);

            let error_code = oauth_error
                .as_ref()
                .and_then(|e| e.error.as_deref())
                .unwrap_or("");
            let error_desc = oauth_error
                .as_ref()
                .and_then(|e| e.error_description.as_deref())
                .unwrap_or("");

            if status == StatusCode::FORBIDDEN
                || error_code == "invalid_scope"
                || error_code == "access_denied"
            {
                warn!(
                    upstream = "quran_foundation_oauth",
                    scope = scope_key,
                    status = status.as_u16(),
                    oauth_error = error_code,
                    latency_ms = started.elapsed().as_millis() as u64,
                    "OAuth scope rejected"
                );
                return Err(ApiError::Forbidden(format!(
                    "Client credentials are not authorized for scope '{scope_key}'"
                )));
            }

            if status == StatusCode::UNAUTHORIZED
                || error_code == "invalid_client"
                || error_code == "unauthorized_client"
            {
                warn!(
                    upstream = "quran_foundation_oauth",
                    scope = scope_key,
                    status = status.as_u16(),
                    oauth_error = error_code,
                    latency_ms = started.elapsed().as_millis() as u64,
                    "OAuth client authentication failed"
                );
                let message = if error_code == "invalid_client" {
                    "OAuth client authentication failed: invalid or environment-mismatched client credentials."
                } else if !error_desc.is_empty() {
                    "OAuth client authentication failed."
                } else {
                    "Upstream authentication failed."
                };
                return Err(ApiError::Unauthorized(message.into()));
            }

            if status == StatusCode::TOO_MANY_REQUESTS {
                return Err(ApiError::RateLimited);
            }

            warn!(
                upstream = "quran_foundation_oauth",
                scope = scope_key,
                status = status.as_u16(),
                oauth_error = error_code,
                latency_ms = started.elapsed().as_millis() as u64,
                "OAuth token endpoint returned error"
            );
            return Err(ApiError::Upstream);
        }

        let payload =
            match tokio::time::timeout(self.token_timeout, response.json::<OAuthTokenResponse>())
                .await
            {
                Ok(Ok(data)) => data,
                Ok(Err(error)) => {
                    warn!(
                        upstream = "quran_foundation_oauth",
                        scope = scope_key,
                        error = %error,
                        "OAuth token response decoding failed"
                    );
                    return Err(ApiError::UpstreamDecode);
                }
                Err(_) => {
                    warn!(
                        upstream = "quran_foundation_oauth",
                        scope = scope_key,
                        "OAuth token response body timed out"
                    );
                    return Err(ApiError::Unavailable);
                }
            };

        let safe_lifetime = payload.expires_in.saturating_sub(60).max(1);
        let expires_at = Instant::now() + Duration::from_secs(safe_lifetime);
        let access_token = payload.access_token;

        {
            let mut cache = self.tokens.write().await;
            cache.insert(
                scope_key.to_owned(),
                CachedToken {
                    access_token: access_token.clone(),
                    expires_at,
                },
            );
        }

        info!(
            upstream = "quran_foundation_oauth",
            scope = scope_key,
            expires_in = payload.expires_in,
            latency_ms = started.elapsed().as_millis() as u64,
            "OAuth access token acquired"
        );

        Ok(access_token)
    }

    pub async fn invalidate(&self, scope: OAuthScope, rejected_token: &str) {
        let scope_key = self.scope_name(scope);
        let mut cache = self.tokens.write().await;
        if let Some(cached) = cache.get(scope_key)
            && cached.access_token == rejected_token
        {
            cache.remove(scope_key);
        }
    }

    pub async fn cached_scope_count(&self) -> usize {
        self.tokens.read().await.len()
    }
}
