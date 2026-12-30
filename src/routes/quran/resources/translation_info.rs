use crate::{
    core::{
        http_response::{ ApiResult, err_response },
        request::{ QueryParams, filter_query, validate_language, validate_positive },
    },
    domain::scopes::OAuthScope,
    infrastructure::observability::new_request_id,
    providers::quran_foundation::adapter::CacheProfile,
    routes::common::{ AppState, LANGUAGE_QUERY_PARAMS, proxy_content },
};
use axum::extract::{ Path, Query, State };
use serde_json::Value;

pub async fn handler(
    State(state): State<AppState>,
    Path(translation_id): Path<u32>,
    Query(params): Query<QueryParams>
) -> ApiResult<Value> {
    if let Err(error) = validate_positive("translation_id", translation_id) {
        return Err(err_response(error, new_request_id()));
    }
    let filtered = filter_query(&params, LANGUAGE_QUERY_PARAMS);
    if let Err(error) = validate_language(&filtered) {
        return Err(err_response(error, new_request_id()));
    }
    let path = format!("resources/translations/{translation_id}/info");
    proxy_content(
        &state,
        &path,
        &filtered,
        OAuthScope::ContentTranslationsRead,
        CacheProfile::Metadata
    ).await
}
