use crate::{
    core::{http_response::ApiResult, request::QueryParams},
    domain::scopes::OAuthScope,
    providers::quran_foundation::adapter::CacheProfile,
    routes::common::{AppState, proxy_content},
};
use axum::extract::State;
use serde_json::Value;

pub async fn handler(State(state): State<AppState>) -> ApiResult<Value> {
    proxy_content(
        &state,
        "resources/recitation_styles",
        &QueryParams::new(),
        OAuthScope::ContentAudioRead,
        CacheProfile::Metadata,
    )
    .await
}
