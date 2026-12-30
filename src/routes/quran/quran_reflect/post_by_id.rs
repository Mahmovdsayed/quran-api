use crate::{
    core::{
        http_response::{ ApiResult, err_response },
        request::{ QueryParams, filter_query, validate_id_string },
    },
    infrastructure::observability::new_request_id,
    routes::common::{ AppState, proxy_reflect },
};
use axum::extract::{ Path, Query, State };
use serde_json::Value;

const ALLOWED: &[&str] = &["include", "language"];

pub async fn handler(
    State(state): State<AppState>,
    Path(post_id): Path<String>,
    Query(params): Query<QueryParams>
) -> ApiResult<Value> {
    if let Err(error) = validate_id_string("post_id", &post_id) {
        return Err(err_response(error, new_request_id()));
    }
    let filtered = filter_query(&params, ALLOWED);
    let path = format!("posts/{}", urlencoding::encode(&post_id));
    proxy_reflect(&state, &path, &filtered).await
}
