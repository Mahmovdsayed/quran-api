use crate::{
    core::{
        http_response::ApiResult,
        request::{QueryParams, filter_query},
    },
    domain::scopes::OAuthScope,
    providers::quran_foundation::adapter::CacheProfile,
    routes::common::{AppState, proxy_content_collection},
};
use axum::extract::{Query, State};
use serde_json::Value;

const ALLOWED: &[&str] = &["mushaf", "mushaf_id"];

pub async fn handler(
    State(state): State<AppState>,
    Query(params): Query<QueryParams>,
) -> ApiResult<Value> {
    let filtered = filter_query(&params, ALLOWED);
    proxy_content_collection(
        &state,
        "juzs",
        &filtered,
        OAuthScope::ContentQuranRead,
        CacheProfile::Metadata,
        "juzs",
    )
    .await
}
