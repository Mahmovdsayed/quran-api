use crate::{
    core::{
        http_response::{ApiResult, err_response},
        request::{QueryParams, filter_query, validate_language},
    },
    domain::scopes::OAuthScope,
    infrastructure::observability::new_request_id,
    providers::quran_foundation::adapter::CacheProfile,
    routes::common::{AppState, LANGUAGE_QUERY_PARAMS, proxy_content_collection},
};
use axum::extract::{Query, State};
use serde_json::Value;

pub async fn handler(
    State(state): State<AppState>,
    Query(params): Query<QueryParams>,
) -> ApiResult<Value> {
    let filtered = filter_query(&params, LANGUAGE_QUERY_PARAMS);
    if let Err(error) = validate_language(&filtered) {
        return Err(err_response(error, new_request_id()));
    }
    proxy_content_collection(
        &state,
        "resources/translations",
        &filtered,
        OAuthScope::ContentTranslationsRead,
        CacheProfile::Metadata,
        "translations",
    )
    .await
}
