use crate::core::error::ApiError;

#[derive(Clone, Debug)]
pub struct Config {
    pub quran_api_base_url: String,
    pub quran_oauth_base_url: String,
    pub quran_search_base_url: String,
    pub quran_reflect_base_url: String,
    pub quran_client_id: String,
    pub quran_client_secret: String,
    pub quran_oauth_legacy_scope: bool,
    pub redis_url: Option<String>,
    pub redis_connect_timeout_ms: u64,
    pub redis_operation_timeout_ms: u64,
    pub redis_cooldown_seconds: u64,
    pub rate_limit_max_requests: u64,
    pub rate_limit_window_seconds: u64,
    pub cache_ttl_seconds: u64,
    pub cache_metadata_ttl_seconds: u64,
    pub cache_audio_ttl_seconds: u64,
    pub cache_search_ttl_seconds: u64,
    pub l1_cache_max_entries: usize,
    pub oauth_timeout_seconds: u64,
    pub http_timeout_seconds: u64,
    pub http_connect_timeout_seconds: u64,
    pub http_total_budget_seconds: u64,
    pub http_max_retries: u32,
    pub port: u16,
}

impl Config {
    pub fn from_env() -> Result<Self, ApiError> {
        let _ = dotenvy::dotenv();

        let get = |key: &str| std::env::var(key).unwrap_or_default().trim().to_owned();
        let parse_u64 = |key: &str, default: u64| -> u64 {
            let value = get(key);
            if value.is_empty() {
                default
            } else {
                value.parse().unwrap_or(default)
            }
        };
        let parse_bool = |key: &str, default: bool| -> bool {
            match get(key).to_ascii_lowercase().as_str() {
                "1" | "true" | "yes" => true,
                "0" | "false" | "no" => false,
                _ => default,
            }
        };

        let api_base = {
            let value = get("QURAN_API_BASE_URL");
            if value.is_empty() {
                "https://apis.quran.foundation/content/api/v4".to_owned()
            } else {
                value.trim_end_matches('/').to_owned()
            }
        };

        let oauth_base = {
            let value = get("QURAN_OAUTH_BASE_URL");
            if value.is_empty() {
                "https://oauth2.quran.foundation".to_owned()
            } else {
                value.trim_end_matches('/').to_owned()
            }
        };

        let derived_origin = extract_origin(&api_base);

        let search_base = {
            let value = get("QURAN_SEARCH_BASE_URL");
            if value.is_empty() {
                format!("{derived_origin}/search/api/v1")
            } else {
                value.trim_end_matches('/').to_owned()
            }
        };

        let reflect_base = {
            let value = get("QURAN_REFLECT_BASE_URL");
            if value.is_empty() {
                format!("{derived_origin}/quran-reflect/v1")
            } else {
                value.trim_end_matches('/').to_owned()
            }
        };

        let redis_url = {
            let value = get("REDIS_URL");
            if value.is_empty() { None } else { Some(value) }
        };

        let config = Self {
            quran_api_base_url: api_base,
            quran_oauth_base_url: oauth_base,
            quran_search_base_url: search_base,
            quran_reflect_base_url: reflect_base,
            quran_client_id: get("QURAN_CLIENT_ID"),
            quran_client_secret: get("QURAN_CLIENT_SECRET"),
            quran_oauth_legacy_scope: parse_bool("QURAN_OAUTH_LEGACY_SCOPE", false),
            redis_url,
            redis_connect_timeout_ms: parse_u64("REDIS_CONNECT_TIMEOUT_MS", 1500).clamp(100, 10000),
            redis_operation_timeout_ms: parse_u64("REDIS_OPERATION_TIMEOUT_MS", 800)
                .clamp(50, 5000),
            redis_cooldown_seconds: parse_u64("REDIS_COOLDOWN_SECONDS", 30).clamp(5, 300),
            rate_limit_max_requests: parse_u64("RATE_LIMIT_MAX_REQUESTS", 120),
            rate_limit_window_seconds: parse_u64("RATE_LIMIT_WINDOW_SECONDS", 60),
            cache_ttl_seconds: parse_u64("CACHE_TTL_SECONDS", 300),
            cache_metadata_ttl_seconds: parse_u64("CACHE_METADATA_TTL_SECONDS", 3600),
            cache_audio_ttl_seconds: parse_u64("CACHE_AUDIO_TTL_SECONDS", 900),
            cache_search_ttl_seconds: parse_u64("CACHE_SEARCH_TTL_SECONDS", 60),
            l1_cache_max_entries: parse_u64("L1_CACHE_MAX_ENTRIES", 2048).max(64) as usize,
            oauth_timeout_seconds: parse_u64("OAUTH_TIMEOUT_SECONDS", 8).clamp(1, 30),
            http_timeout_seconds: parse_u64("HTTP_TIMEOUT_SECONDS", 12).clamp(1, 60),
            http_connect_timeout_seconds: parse_u64("HTTP_CONNECT_TIMEOUT_SECONDS", 4).clamp(1, 30),
            http_total_budget_seconds: parse_u64("HTTP_TOTAL_BUDGET_SECONDS", 25).clamp(2, 60),
            http_max_retries: parse_u64("HTTP_MAX_RETRIES", 2).min(5) as u32,
            port: parse_u64("PORT", 3000) as u16,
        };

        if config.quran_client_id.is_empty() || config.quran_client_secret.is_empty() {
            return Err(ApiError::Configuration(
                "QURAN_CLIENT_ID or QURAN_CLIENT_SECRET is missing".into(),
            ));
        }

        config.validate_environment_consistency()?;

        Ok(config)
    }

    pub fn validate_environment_consistency(&self) -> Result<(), ApiError> {
        let api_env = is_quran_foundation_prelive(&self.quran_api_base_url);
        let oauth_env = is_quran_foundation_prelive(&self.quran_oauth_base_url);
        if let (Some(api_prelive), Some(oauth_prelive)) = (api_env, oauth_env)
            && api_prelive != oauth_prelive
        {
            return Err(ApiError::Configuration(
                "QURAN_API_BASE_URL and QURAN_OAUTH_BASE_URL mix pre-live and production environments".into(),
            ));
        }
        if let (Some(api_prelive), Some(search_prelive)) = (
            api_env,
            is_quran_foundation_prelive(&self.quran_search_base_url),
        ) && api_prelive != search_prelive
        {
            return Err(ApiError::Configuration(
                "QURAN_API_BASE_URL and QURAN_SEARCH_BASE_URL mix pre-live and production environments".into(),
            ));
        }
        Ok(())
    }
}

fn is_quran_foundation_prelive(url: &str) -> Option<bool> {
    let lower = url.to_ascii_lowercase();
    if lower.contains("prelive") && lower.contains("quran.foundation") {
        Some(true)
    } else if lower.contains("quran.foundation") {
        Some(false)
    } else {
        None
    }
}

fn extract_origin(url: &str) -> String {
    if let Some(scheme_end) = url.find("://") {
        let rest = &url[scheme_end + 3..];
        if let Some(path_start) = rest.find('/') {
            return url[..scheme_end + 3 + path_start].to_owned();
        }
    }
    url.trim_end_matches('/').to_owned()
}
