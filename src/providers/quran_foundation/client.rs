use crate::{
    core::{
        config::Config,
        error::ApiError,
        request::{QueryParams, build_query_string},
    },
    domain::scopes::OAuthScope,
    providers::quran_foundation::oauth::TokenManager,
};
use http::StatusCode;
use reqwest::{Client, Response};
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tracing::{info, warn};

pub enum UpstreamTarget {
    Content,
    Search,
    QuranReflect,
}

pub struct QuranFoundationClient {
    client: Client,
    content_base_url: String,
    search_base_url: String,
    reflect_base_url: String,
    client_id: String,
    request_timeout: Duration,
    total_budget: Duration,
    max_retries: u32,
    tokens: TokenManager,
}

impl QuranFoundationClient {
    pub fn new(config: &Config) -> Result<Self, ApiError> {
        let request_timeout = Duration::from_secs(config.http_timeout_seconds.max(1));
        let client = Client::builder()
            .user_agent(concat!(
                env!("CARGO_PKG_NAME"),
                "/",
                env!("CARGO_PKG_VERSION")
            ))
            .connect_timeout(Duration::from_secs(
                config.http_connect_timeout_seconds.max(1),
            ))
            .timeout(request_timeout)
            .pool_max_idle_per_host(32)
            .build()
            .map_err(|_| ApiError::Unavailable)?;

        let tokens = TokenManager::new(client.clone(), config);

        Ok(Self {
            client,
            content_base_url: config.quran_api_base_url.trim_end_matches('/').to_owned(),
            search_base_url: config
                .quran_search_base_url
                .trim_end_matches('/')
                .to_owned(),
            reflect_base_url: config
                .quran_reflect_base_url
                .trim_end_matches('/')
                .to_owned(),
            client_id: config.quran_client_id.clone(),
            request_timeout,
            total_budget: Duration::from_secs(config.http_total_budget_seconds.max(2)),
            max_retries: config.http_max_retries,
            tokens,
        })
    }

    pub fn build_url(&self, target: UpstreamTarget, path: &str, query: &QueryParams) -> String {
        let base = match target {
            UpstreamTarget::Content => &self.content_base_url,
            UpstreamTarget::Search => &self.search_base_url,
            UpstreamTarget::QuranReflect => &self.reflect_base_url,
        };
        let normalized_path = path.trim_start_matches('/');
        let qs = build_query_string(query);
        if normalized_path.is_empty() {
            format!("{base}{qs}")
        } else {
            format!("{base}/{normalized_path}{qs}")
        }
    }

    fn remaining_budget(&self, started: Instant) -> Option<Duration> {
        self.total_budget
            .checked_sub(started.elapsed())
            .filter(|d| !d.is_zero())
    }

    async fn send_once(
        &self,
        url: &str,
        access_token: &str,
        timeout: Duration,
    ) -> Result<Response, reqwest::Error> {
        self.client
            .get(url)
            .timeout(timeout)
            .header("x-auth-token", access_token)
            .header("x-client-id", &self.client_id)
            .header("accept", "application/json")
            .send()
            .await
    }

    pub async fn get_json<T: DeserializeOwned>(
        &self,
        target: UpstreamTarget,
        path: &str,
        query: &QueryParams,
        scope: OAuthScope,
    ) -> Result<T, ApiError> {
        let url = self.build_url(target, path, query);
        let started = Instant::now();
        let mut refreshed_after_401 = false;
        let mut attempt: u32 = 0;

        loop {
            let Some(remaining) = self.remaining_budget(started) else {
                warn!(
                    upstream = "quran_foundation",
                    latency_ms = started.elapsed().as_millis() as u64,
                    "Upstream request budget exhausted"
                );
                return Err(ApiError::Unavailable);
            };
            let effective_timeout = remaining.min(self.request_timeout);

            let token = self.tokens.access_token(scope).await?;
            let send_result = tokio::time::timeout(
                effective_timeout,
                self.send_once(&url, &token, effective_timeout),
            )
            .await;

            let response = match send_result {
                Ok(Ok(resp)) => resp,
                Ok(Err(error)) => {
                    if attempt < self.max_retries && (error.is_timeout() || error.is_connect()) {
                        attempt += 1;
                        if let Some(delay) =
                            capped_backoff(attempt, None, started, self.total_budget)
                        {
                            tokio::time::sleep(delay).await;
                            continue;
                        }
                    }
                    warn!(
                        upstream = "quran_foundation",
                        latency_ms = started.elapsed().as_millis() as u64,
                        error = %error,
                        "Upstream request failed"
                    );
                    if error.is_timeout() {
                        return Err(ApiError::Unavailable);
                    }
                    return Err(ApiError::Upstream);
                }
                Err(_) => {
                    if attempt < self.max_retries {
                        attempt += 1;
                        if let Some(delay) =
                            capped_backoff(attempt, None, started, self.total_budget)
                        {
                            tokio::time::sleep(delay).await;
                            continue;
                        }
                    }
                    warn!(
                        upstream = "quran_foundation",
                        latency_ms = started.elapsed().as_millis() as u64,
                        "Upstream request timed out"
                    );
                    return Err(ApiError::Unavailable);
                }
            };

            let status = response.status();

            if status == StatusCode::UNAUTHORIZED && !refreshed_after_401 {
                refreshed_after_401 = true;
                warn!(
                    upstream = "quran_foundation",
                    scope = self.tokens.scope_name(scope),
                    "Access token rejected; refreshing once"
                );
                self.tokens.invalidate(scope, &token).await;
                continue;
            }

            if (status == StatusCode::TOO_MANY_REQUESTS || status.is_server_error())
                && attempt < self.max_retries
            {
                let retry_after = parse_retry_after(&response);
                attempt += 1;
                if let Some(delay) =
                    capped_backoff(attempt, retry_after, started, self.total_budget)
                {
                    tokio::time::sleep(delay).await;
                    continue;
                }
            }

            let elapsed_ms = started.elapsed().as_millis() as u64;
            info!(
                upstream = "quran_foundation",
                latency_ms = elapsed_ms,
                status = status.as_u16(),
                "Upstream request completed"
            );

            if !status.is_success() {
                return Err(map_upstream_status(status, response).await);
            }

            let decode_timeout = self
                .remaining_budget(started)
                .unwrap_or(Duration::from_secs(1))
                .min(self.request_timeout);
            return match tokio::time::timeout(decode_timeout, response.json::<T>()).await {
                Ok(Ok(data)) => Ok(data),
                Ok(Err(error)) => {
                    warn!(
                        upstream = "quran_foundation",
                        error = %error,
                        "Upstream response decoding failed"
                    );
                    Err(ApiError::UpstreamDecode)
                }
                Err(_) => {
                    warn!(
                        upstream = "quran_foundation",
                        latency_ms = started.elapsed().as_millis() as u64,
                        "Upstream response body timed out"
                    );
                    Err(ApiError::Unavailable)
                }
            };
        }
    }

    pub async fn get_value(
        &self,
        target: UpstreamTarget,
        path: &str,
        query: &QueryParams,
        scope: OAuthScope,
    ) -> Result<Value, ApiError> {
        self.get_json(target, path, query, scope).await
    }

    pub fn token_manager(&self) -> &TokenManager {
        &self.tokens
    }
}

fn parse_retry_after(response: &Response) -> Option<Duration> {
    let header_value = response.headers().get("retry-after")?.to_str().ok()?;
    let secs = header_value.trim().parse::<u64>().ok()?;
    Some(Duration::from_secs(secs.min(10)))
}

fn capped_backoff(
    attempt: u32,
    retry_after: Option<Duration>,
    started: Instant,
    total_budget: Duration,
) -> Option<Duration> {
    let remaining = total_budget.checked_sub(started.elapsed())?;
    if remaining <= Duration::from_millis(200) {
        return None;
    }
    let desired = backoff_delay(attempt, retry_after);
    let max_sleep = remaining.saturating_sub(Duration::from_millis(200));
    Some(desired.min(max_sleep))
}

fn backoff_delay(attempt: u32, retry_after: Option<Duration>) -> Duration {
    if let Some(delay) = retry_after {
        return delay;
    }
    let base_ms = (120u64).saturating_mul(1u64 << attempt.min(5));
    let jitter_ms = (SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .subsec_nanos() as u64)
        % 80;
    Duration::from_millis((base_ms + jitter_ms).min(4000))
}

async fn map_upstream_status(status: StatusCode, response: Response) -> ApiError {
    let body_message = extract_error_message(response).await;
    match status {
        StatusCode::BAD_REQUEST => {
            ApiError::BadRequest(body_message.unwrap_or_else(|| "Invalid upstream request".into()))
        }
        StatusCode::UNAUTHORIZED => ApiError::Unauthorized(
            body_message.unwrap_or_else(|| "Upstream rejected access token or client ID.".into()),
        ),
        StatusCode::FORBIDDEN => ApiError::Forbidden(
            body_message.unwrap_or_else(|| "Insufficient permissions or OAuth scope".into()),
        ),
        StatusCode::NOT_FOUND => ApiError::NotFound(
            body_message.unwrap_or_else(|| "Requested resource was not found".into()),
        ),
        StatusCode::TOO_MANY_REQUESTS => ApiError::RateLimited,
        s if s.is_server_error() => ApiError::Unavailable,
        s => ApiError::UpstreamStatus {
            status: s.as_u16(),
            message: body_message
                .unwrap_or_else(|| format!("Upstream provider returned HTTP {}", s.as_u16())),
        },
    }
}

async fn extract_error_message(response: Response) -> Option<String> {
    let text = response.text().await.ok()?;
    if text.trim().is_empty() {
        return None;
    }
    if let Ok(json) = serde_json::from_str::<Value>(&text) {
        for key in ["message", "error", "error_description", "detail"] {
            if let Some(value) = json.get(key).and_then(Value::as_str)
                && !value.trim().is_empty()
            {
                return Some(value.to_owned());
            }
        }
    }
    None
}
