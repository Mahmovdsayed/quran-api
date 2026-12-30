use crate::core::{
    error::ApiError,
    http_mapping::error_payload,
    response::{ ApiResponse, ErrorResponse },
};
use axum::Json;
use http::StatusCode;
use serde::Serialize;

pub type ApiResult<T> = Result<Json<ApiResponse<T>>, (StatusCode, Json<ErrorResponse>)>;

pub fn ok_response<T: Serialize>(data: T, request_id: String) -> ApiResult<T> {
    Ok(Json(ApiResponse { data, request_id }))
}

pub fn err_response(error: ApiError, request_id: String) -> (StatusCode, Json<ErrorResponse>) {
    let status = error.status_code();
    let payload = error_payload(&error, request_id);
    (status, Json(payload))
}
