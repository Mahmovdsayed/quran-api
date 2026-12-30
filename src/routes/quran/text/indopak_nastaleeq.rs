use crate::{
    core::{
        http_response::ApiResult,
        request::{QueryParams, filter_query},
    },
    domain::scopes::OAuthScope,
    providers::quran_foundation::adapter::CacheProfile,
    routes::common::{AppState, SCRIPT_QUERY_PARAMS, proxy_content},
};
use axum::extract::{Query, State};
use serde_json::Value;

pub async fn handler(
    State(state): State<AppState>,
    Query(params): Query<QueryParams>,
) -> ApiResult<Value> {
    let filtered = filter_query(&params, SCRIPT_QUERY_PARAMS);
    proxy_content(
        &state,
        "quran/verses/indopak_nastaleeq",
        &filtered,
        OAuthScope::ContentQuranRead,
        CacheProfile::Metadata,
    )
    .await
}
