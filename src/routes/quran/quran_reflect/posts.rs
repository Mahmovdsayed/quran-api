use crate::{
    core::{
        http_response::ApiResult,
        request::{QueryParams, filter_query},
    },
    routes::common::{AppState, proxy_reflect},
};
use axum::extract::{Query, State};
use serde_json::Value;

const ALLOWED: &[&str] = &[
    "page",
    "per_page",
    "limit",
    "language",
    "languages",
    "filter[postTypeIds]",
    "filter[verseKeys]",
    "filter[chapterIds]",
    "filter[tags]",
    "include",
    "sort",
];

pub async fn handler(
    State(state): State<AppState>,
    Query(params): Query<QueryParams>,
) -> ApiResult<Value> {
    let filtered = filter_query(&params, ALLOWED);
    proxy_reflect(&state, "posts", &filtered).await
}
