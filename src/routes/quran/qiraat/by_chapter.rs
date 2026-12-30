use crate::{
    core::{
        http_response::{ApiResult, err_response},
        request::{
            QueryParams, filter_query, validate_chapter_number, validate_language,
            validate_pagination,
        },
    },
    domain::scopes::OAuthScope,
    infrastructure::observability::new_request_id,
    providers::quran_foundation::adapter::CacheProfile,
    routes::common::{AppState, proxy_content},
};
use axum::extract::{Path, Query, State};
use serde_json::Value;

const ALLOWED: &[&str] = &[
    "language",
    "page",
    "per_page",
    "readers",
    "include",
    "text_field",
];

pub async fn handler(
    State(state): State<AppState>,
    Path(chapter_number): Path<u32>,
    Query(params): Query<QueryParams>,
) -> ApiResult<Value> {
    if let Err(error) = validate_chapter_number(chapter_number) {
        return Err(err_response(error, new_request_id()));
    }
    let filtered = filter_query(&params, ALLOWED);
    if let Err(error) =
        validate_pagination(&filtered, 100).and_then(|_| validate_language(&filtered))
    {
        return Err(err_response(error, new_request_id()));
    }
    let path = format!("qiraat/chapters/{chapter_number}");
    proxy_content(
        &state,
        &path,
        &filtered,
        OAuthScope::QiraatRead,
        CacheProfile::Default,
    )
    .await
}
