use crate::{
    core::{
        http_response::{ ApiResult, err_response },
        request::{
            QueryParams,
            filter_query,
            required,
            validate_language,
            validate_pagination,
            validate_verse_key,
        },
    },
    domain::scopes::OAuthScope,
    infrastructure::observability::new_request_id,
    providers::quran_foundation::adapter::CacheProfile,
    routes::common::{ AppState, VERSE_QUERY_PARAMS, proxy_content },
};
use axum::extract::{ Query, State };
use serde_json::Value;

pub async fn handler(
    State(state): State<AppState>,
    Query(params): Query<QueryParams>
) -> ApiResult<Value> {
    let filtered = filter_query(&params, VERSE_QUERY_PARAMS);
    let validation = required(&filtered, "from")
        .and_then(validate_verse_key)
        .and_then(|_| required(&filtered, "to"))
        .and_then(validate_verse_key)
        .and_then(|_| validate_pagination(&filtered, 50))
        .and_then(|_| validate_language(&filtered));
    if let Err(error) = validation {
        return Err(err_response(error, new_request_id()));
    }
    proxy_content(
        &state,
        "verses/by_range",
        &filtered,
        OAuthScope::ContentQuranRead,
        CacheProfile::Default
    ).await
}
