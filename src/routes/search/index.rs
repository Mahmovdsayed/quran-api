use crate::{
    core::{
        error::ApiError,
        http_response::{ ApiResult, err_response },
        request::{ QueryParams, filter_query, validate_language, validate_pagination },
    },
    infrastructure::observability::new_request_id,
    routes::common::{ AppState, SEARCH_QUERY_PARAMS, proxy_search },
};
use axum::extract::{ Query, State };
use serde_json::Value;

pub async fn handler(
    State(state): State<AppState>,
    Query(params): Query<QueryParams>
) -> ApiResult<Value> {
    let mut filtered = filter_query(&params, SEARCH_QUERY_PARAMS);
    if !filtered.contains_key("q") && let Some(query_alias) = filtered.remove("query") {
        filtered.insert("q".to_owned(), query_alias);
    }
    let query_text = filtered.get("q").map(String::as_str).unwrap_or("");
    if query_text.trim().is_empty() {
        return Err(
            err_response(
                ApiError::BadRequest("Missing required query parameter: q".into()),
                new_request_id()
            )
        );
    }
    if
        let Err(error) = validate_pagination(&filtered, 50).and_then(|_|
            validate_language(&filtered)
        )
    {
        return Err(err_response(error, new_request_id()));
    }
    proxy_search(&state, "search", &filtered).await
}
