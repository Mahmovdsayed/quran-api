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
use std::{collections::HashSet, sync::Arc};
use tracing::info;

const MAX_COLLECTION_PAGES: usize = 100;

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
    "tafsir_fields",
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
    "mushaf",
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
    "mushaf",
    "page",
    "per_page",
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

pub async fn proxy_content_collection(
    state: &AppState,
    path: &str,
    query: &QueryParams,
    scope: OAuthScope,
    profile: CacheProfile,
    collection_key: &str,
) -> ApiResult<Value> {
    if query.contains_key("page") {
        return proxy_content(state, path, query, scope, profile).await;
    }

    let request_id = new_request_id();
    let mut data = match state
        .provider
        .get_content(path, query, scope, profile)
        .await
    {
        Ok(value) => value,
        Err(error) => return Err(err_response(error, request_id)),
    };

    let Some(mut next_page) = next_page_number(&data) else {
        info!(request_id = %request_id, path = %path, "collection request completed");
        return ok_response(data, request_id);
    };

    let initial_page = data
        .get("pagination")
        .and_then(|p| p.get("current_page"))
        .and_then(Value::as_u64)
        .unwrap_or(1);

    let mut seen_pages = HashSet::new();
    seen_pages.insert(initial_page);

    let mut merged = data
        .get(collection_key)
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();

    let mut seen_ids = HashSet::new();
    for item in &merged {
        if let Some(id) = item.get("id").filter(|v| !v.is_null()) {
            seen_ids.insert(id.clone());
        }
    }

    while seen_pages.len() < MAX_COLLECTION_PAGES {
        if !seen_pages.insert(next_page) {
            break;
        }
        let mut page_query = query.clone();
        page_query.insert("page".to_owned(), next_page.to_string());

        let page_data = match state
            .provider
            .get_content(path, &page_query, scope, profile)
            .await
        {
            Ok(value) => value,
            Err(error) => return Err(err_response(error, request_id)),
        };

        let Some(items) = page_data.get(collection_key).and_then(Value::as_array) else {
            break;
        };
        if items.is_empty() {
            break;
        }

        for item in items {
            if let Some(id) = item.get("id").filter(|v| !v.is_null())
                && !seen_ids.insert(id.clone())
            {
                continue;
            }
            merged.push(item.clone());
        }

        match next_page_number(&page_data) {
            Some(n) => next_page = n,
            None => break,
        }
    }

    let total_records = merged.len() as u64;
    if let Some(obj) = data.as_object_mut() {
        obj.insert(collection_key.to_owned(), Value::Array(merged));
        if let Some(pagination) = obj.get_mut("pagination").and_then(Value::as_object_mut) {
            pagination.insert("per_page".to_owned(), Value::from(total_records));
            pagination.insert("current_page".to_owned(), Value::from(1));
            pagination.insert("next_page".to_owned(), Value::Null);
            pagination.insert("total_pages".to_owned(), Value::from(1));
            pagination.insert("total_records".to_owned(), Value::from(total_records));
        }
    }

    info!(
        request_id = %request_id,
        path = %path,
        pages = seen_pages.len(),
        records = total_records,
        "paginated collection request completed"
    );
    ok_response(data, request_id)
}

fn next_page_number(data: &Value) -> Option<u64> {
    data.get("pagination")
        .and_then(|p| p.get("next_page"))
        .and_then(Value::as_u64)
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
