use crate::{
    core::{http_response::ApiResult, request::QueryParams},
    domain::scopes::OAuthScope,
    providers::quran_foundation::adapter::CacheProfile,
    routes::common::{AppState, proxy_content_collection},
};
use axum::extract::State;
use serde_json::Value;

pub async fn handler(State(state): State<AppState>) -> ApiResult<Value> {
    proxy_content_collection(
        &state,
        "audio/sections",
        &QueryParams::new(),
        OAuthScope::ContentAudioRead,
        CacheProfile::Metadata,
        "sections",
    )
    .await
}
