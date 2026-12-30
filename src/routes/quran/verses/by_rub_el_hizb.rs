use crate::{
    core::{
        http_response::{ ApiResult, err_response },
        request::{
            QueryParams,
            filter_query,
            validate_language,
            validate_pagination,
            validate_rub_el_hizb_number,
        },
    },
    domain::scopes::OAuthScope,
    infrastructure::observability::new_request_id,
    providers::quran_foundation::adapter::CacheProfile,
    routes::common::{ AppState, VERSE_QUERY_PARAMS, proxy_content },
};
use axum::extract::{ Path, Query, State };
use serde_json::Value;

pub async fn handler(
    State(state): State<AppState>,
    Path(rub_el_hizb_number): Path<u32>,
    Query(params): Query<QueryParams>
) -> ApiResult<Value> {
    if let Err(error) = validate_rub_el_hizb_number(rub_el_hizb_number) {
        return Err(err_response(error, new_request_id()));
    }
    let filtered = filter_query(&params, VERSE_QUERY_PARAMS);
    if
        let Err(error) = validate_pagination(&filtered, 50).and_then(|_|
            validate_language(&filtered)
        )
    {
        return Err(err_response(error, new_request_id()));
    }
    let path = format!("verses/by_rub/{rub_el_hizb_number}");
    proxy_content(
        &state,
        &path,
        &filtered,
        OAuthScope::ContentQuranRead,
        CacheProfile::Default
    ).await
}
