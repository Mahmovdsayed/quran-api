use crate::{
    core::{
        http_response::{ApiResult, err_response},
        request::{QueryParams, filter_query, validate_positive, validate_verse_key},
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
    Path((recitation_id, verse_key)): Path<(u32, String)>,
    Query(params): Query<QueryParams>,
) -> ApiResult<Value> {
    let validation = validate_positive("recitation_id", recitation_id)
        .and_then(|_| validate_verse_key(&verse_key).map(|_| 0));
    if let Err(error) = validation {
        return Err(err_response(error, new_request_id()));
    }
    let filtered = filter_query(&params, AUDIO_RECITATION_QUERY_PARAMS);
    let path = format!(
        "recitations/{recitation_id}/by_ayah/{}",
        urlencoding::encode(&verse_key)
    );
    proxy_content(
        &state,
        &path,
        &filtered,
        OAuthScope::ContentAudioRead,
        CacheProfile::Audio,
    )
    .await
}
