use crate::{
    core::{
        http_response::ApiResult,
        request::{QueryParams, filter_query},
    },
    domain::scopes::OAuthScope,
    providers::quran_foundation::adapter::CacheProfile,
    routes::common::{AppState, proxy_content},
};
use axum::extract::{Query, State};
use serde_json::Value;

const ALLOWED: &[&str] = &["section_id", "home", "language"];

pub async fn handler(
    State(state): State<AppState>,
    Query(params): Query<QueryParams>,
) -> ApiResult<Value> {
    let filtered = filter_query(&params, ALLOWED);
    proxy_content(
        &state,
        "audio/qaris",
        &filtered,
        OAuthScope::ContentAudioRead,
        CacheProfile::Metadata,
    )
    .await
}
