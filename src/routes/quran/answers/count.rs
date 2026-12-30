use crate::{
    core::{
        http_response::{ ApiResult, err_response },
        request::{ QueryParams, filter_query, required, validate_language, validate_verse_key },
    },
    domain::scopes::OAuthScope,
    infrastructure::observability::new_request_id,
    providers::quran_foundation::adapter::CacheProfile,
    routes::common::{ AppState, proxy_content },
};
use axum::extract::{ Query, State };
use serde_json::Value;

const ALLOWED: &[&str] = &["from", "to", "language"];

pub async fn handler(
    State(state): State<AppState>,
    Query(params): Query<QueryParams>
) -> ApiResult<Value> {
    let filtered = filter_query(&params, ALLOWED);
    let validation = required(&filtered, "from")
        .and_then(validate_verse_key)
        .and_then(|_| required(&filtered, "to"))
        .and_then(validate_verse_key)
        .and_then(|_| validate_language(&filtered));
    if let Err(error) = validation {
        return Err(err_response(error, new_request_id()));
    }
    proxy_content(
        &state,
        "answers/count",
        &filtered,
        OAuthScope::ContentAnswersRead,
        CacheProfile::Default
    ).await
}
