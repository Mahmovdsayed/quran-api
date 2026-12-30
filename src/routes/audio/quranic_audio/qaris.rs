use crate::{
    core::{
        http_response::{ApiResult, err_response},
        request::{QueryParams, filter_query, validate_language, validate_pagination},
    },
    domain::scopes::OAuthScope,
    infrastructure::observability::new_request_id,
    providers::quran_foundation::adapter::CacheProfile,
    routes::common::{AppState, proxy_content_collection},
};
use axum::extract::{Query, State};
use serde_json::Value;

const ALLOWED: &[&str] = &["section_id", "home", "language", "page", "per_page"];

pub async fn handler(
    State(state): State<AppState>,
    Query(params): Query<QueryParams>,
) -> ApiResult<Value> {
    let filtered = filter_query(&params, ALLOWED);
    if let Err(error) =
        validate_pagination(&filtered, 100).and_then(|_| validate_language(&filtered))
    {
        return Err(err_response(error, new_request_id()));
    }
    proxy_content_collection(
        &state,
        "audio/qaris",
        &filtered,
        OAuthScope::ContentAudioRead,
        CacheProfile::Metadata,
        "qaris",
    )
    .await
}
