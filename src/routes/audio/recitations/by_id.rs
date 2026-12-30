use crate::{
    core::{
        http_response::{ApiResult, err_response},
        request::{QueryParams, filter_query, validate_pagination, validate_positive},
    },
    domain::scopes::OAuthScope,
    infrastructure::observability::new_request_id,
    providers::quran_foundation::adapter::CacheProfile,
    routes::common::{AUDIO_RECITATION_QUERY_PARAMS, AppState, proxy_content},
};
use axum::extract::{Path, Query, State};
use serde_json::Value;

pub async fn handler(
    State(state): State<AppState>,
    Path(recitation_id): Path<u32>,
    Query(params): Query<QueryParams>,
) -> ApiResult<Value> {
    if let Err(error) = validate_positive("recitation_id", recitation_id) {
        return Err(err_response(error, new_request_id()));
    }
    let filtered = filter_query(&params, AUDIO_RECITATION_QUERY_PARAMS);
    if let Err(error) = validate_pagination(&filtered, 50) {
        return Err(err_response(error, new_request_id()));
    }
    let path = format!("recitations/{recitation_id}");
    proxy_content(
        &state,
        &path,
        &filtered,
        OAuthScope::ContentAudioRead,
        CacheProfile::Audio,
    )
    .await
}
