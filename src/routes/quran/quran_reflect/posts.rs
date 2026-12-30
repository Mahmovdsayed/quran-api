use crate::{
    core::{
        http_response::{ApiResult, err_response},
        request::{
            QueryParams, filter_query_with_prefixes, validate_language, validate_pagination,
        },
    },
    infrastructure::observability::new_request_id,
    routes::common::{AppState, proxy_reflect},
};
use axum::extract::{Query, State};
use serde_json::Value;

const ALLOWED: &[&str] = &[
    "page",
    "per_page",
    "limit",
    "tab",
    "language",
    "languages",
    "include",
    "sort",
];

const ALLOWED_PREFIXES: &[&str] = &["filter["];

pub async fn handler(
    State(state): State<AppState>,
    Query(params): Query<QueryParams>,
) -> ApiResult<Value> {
    let filtered = filter_query_with_prefixes(&params, ALLOWED, ALLOWED_PREFIXES);
    if let Err(error) =
        validate_pagination(&filtered, 50).and_then(|_| validate_language(&filtered))
    {
        return Err(err_response(error, new_request_id()));
    }
    proxy_reflect(&state, "posts/feed", &filtered).await
}
