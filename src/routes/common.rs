use crate::{
    core::{
        http_response::{ApiResult, err_response, ok_response},
        request::QueryParams,
    },
    domain::scopes::OAuthScope,
    infrastructure::{observability::new_request_id, rate_limit::RateLimiter},
    providers::quran_foundation::adapter::{CacheProfile, QuranFoundationProvider},
};
use serde_json::Value;
use std::sync::Arc;
use tracing::info;

#[derive(Clone)]
pub struct AppState {
    pub provider: Arc<QuranFoundationProvider>,
    pub rate_limiter: Option<RateLimiter>,
}

impl AppState {
    pub fn new(provider: Arc<QuranFoundationProvider>, rate_limiter: Option<RateLimiter>) -> Self {
        Self {
            provider,
            rate_limiter,
        }
    }
}

pub const VERSE_QUERY_PARAMS: &[&str] = &[
    "language",
    "words",
    "translations",
    "audio",
    "tafsirs",
    "word_fields",
    "translation_fields",
    "fields",
    "page",
    "per_page",
    "mushaf",
    "filter_page_words",
    "filter_juz_words",
    "filter_hizb_words",
    "from",
    "to",
];

pub const SCRIPT_QUERY_PARAMS: &[&str] = &[
    "chapter_number",
    "juz_number",
    "page_number",
    "hizb_number",
    "rub_el_hizb_number",
    "ruku_number",
    "manzil_number",
    "verse_key",
    "fields",
];

pub const TRANSLATION_QUERY_PARAMS: &[&str] = &[
    "chapter_number",
    "juz_number",
    "page_number",
    "hizb_number",
    "rub_el_hizb_number",
    "ruku_number",
    "manzil_number",
    "verse_key",
    "fields",
    "foot_notes",
];

pub const TAFSIR_QUERY_PARAMS: &[&str] = &[
    "chapter_number",
    "juz_number",
    "page_number",
    "hizb_number",
    "rub_el_hizb_number",
    "ruku_number",
    "manzil_number",
    "verse_key",
    "fields",
    "mushaf",
    "words",
    "page",
    "per_page",
];

pub const AUDIO_RECITATION_QUERY_PARAMS: &[&str] = &[
    "chapter_number",
    "juz_number",
    "page_number",
    "hizb_number",
    "rub_el_hizb_number",
    "ruku_number",
    "manzil_number",
    "verse_key",
    "fields",
    "page",
    "per_page",
];

pub const LANGUAGE_QUERY_PARAMS: &[&str] = &["language"];

pub const SEARCH_QUERY_PARAMS: &[&str] = &[
    "q",
    "query",
    "size",
    "per_page",
    "page",
    "language",
    "translations",
    "filter_chapter",
    "filter_juz",
    "filter_page",
    "filter_hizb",
    "mode",
];

pub async fn proxy_content(
    state: &AppState,
    path: &str,
    query: &QueryParams,
    scope: OAuthScope,
    profile: CacheProfile,
) -> ApiResult<Value> {
    let request_id = new_request_id();
    match state
        .provider
        .get_content(path, query, scope, profile)
        .await
    {
        Ok(data) => {
            info!(request_id = %request_id, path = %path, "content request completed");
            ok_response(data, request_id)
        }
        Err(error) => Err(err_response(error, request_id)),
    }
}

pub async fn proxy_search(state: &AppState, path: &str, query: &QueryParams) -> ApiResult<Value> {
    let request_id = new_request_id();
    match state.provider.get_search(path, query).await {
        Ok(data) => {
            info!(request_id = %request_id, path = %path, "search request completed");
            ok_response(data, request_id)
        }
        Err(error) => Err(err_response(error, request_id)),
    }
}

pub async fn proxy_reflect(state: &AppState, path: &str, query: &QueryParams) -> ApiResult<Value> {
    let request_id = new_request_id();
    match state.provider.get_reflect(path, query).await {
        Ok(data) => {
            info!(request_id = %request_id, path = %path, "quran reflect request completed");
            ok_response(data, request_id)
        }
        Err(error) => Err(err_response(error, request_id)),
    }
}
