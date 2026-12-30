use crate::{
    core::{
        http_response::{ ApiResult, err_response },
        request::{
            QueryParams,
            filter_query,
            parse_u32,
            validate_chapter_number,
            validate_positive,
            validate_timestamp_ms,
        },
    },
    domain::scopes::OAuthScope,
    infrastructure::observability::new_request_id,
    providers::quran_foundation::adapter::CacheProfile,
    routes::common::{ AppState, proxy_content },
};
use axum::extract::{ Path, Query, State };
use serde_json::Value;

const ALLOWED: &[&str] = &["chapter_number", "timestamp", "segments"];

pub async fn handler(
    State(state): State<AppState>,
    Path(reciter_id): Path<u32>,
    Query(params): Query<QueryParams>
) -> ApiResult<Value> {
    let filtered = filter_query(&params, ALLOWED);
    let validation = validate_positive("reciter_id", reciter_id)
        .and_then(|_| parse_u32(&filtered, "chapter_number"))
        .and_then(validate_chapter_number)
        .and_then(|_| validate_timestamp_ms(&filtered, "timestamp").map(|_| 0));
    if let Err(error) = validation {
        return Err(err_response(error, new_request_id()));
    }
    let path = format!("audio/reciters/{reciter_id}/lookup");
    proxy_content(&state, &path, &filtered, OAuthScope::ContentAudioRead, CacheProfile::Audio).await
}
