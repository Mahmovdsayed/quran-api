use crate::{
    core::{
        http_response::{ ApiResult, err_response },
        request::{
            QueryParams,
            filter_query,
            validate_language,
            validate_pagination,
            validate_verse_key,
        },
    },
    domain::scopes::OAuthScope,
    infrastructure::observability::new_request_id,
    providers::quran_foundation::adapter::CacheProfile,
    routes::common::{ AppState, proxy_content },
};
use axum::extract::{ Path, Query, State };
use serde_json::Value;

const ALLOWED: &[&str] = &["language", "page", "page_size", "per_page"];

pub async fn handler(
    State(state): State<AppState>,
    Path(verse_key): Path<String>,
    Query(params): Query<QueryParams>
) -> ApiResult<Value> {
    if let Err(error) = validate_verse_key(&verse_key) {
        return Err(err_response(error, new_request_id()));
    }
    let filtered = filter_query(&params, ALLOWED);
    if
        let Err(error) = validate_pagination(&filtered, 50).and_then(|_|
            validate_language(&filtered)
        )
    {
        return Err(err_response(error, new_request_id()));
    }
    let path = format!("answers/by_ayah/{}", urlencoding::encode(&verse_key));
    proxy_content(
        &state,
        &path,
        &filtered,
        OAuthScope::ContentAnswersRead,
        CacheProfile::Default
    ).await
}
