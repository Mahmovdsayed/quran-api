use crate::{
    core::{
        http_response::{ ApiResult, err_response },
        request::{ QueryParams, validate_positive },
    },
    domain::scopes::OAuthScope,
    infrastructure::observability::new_request_id,
    providers::quran_foundation::adapter::CacheProfile,
    routes::common::{ AppState, proxy_content },
};
use axum::extract::{ Path, State };
use serde_json::Value;

pub async fn handler(
    State(state): State<AppState>,
    Path(footnote_id): Path<u32>
) -> ApiResult<Value> {
    if let Err(error) = validate_positive("footnote_id", footnote_id) {
        return Err(err_response(error, new_request_id()));
    }
    let path = format!("foot_notes/{footnote_id}");
    proxy_content(
        &state,
        &path,
        &QueryParams::new(),
        OAuthScope::ContentTranslationsRead,
        CacheProfile::Metadata
    ).await
}
