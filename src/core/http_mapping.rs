use crate::core::{
    error::ApiError,
    response::{ErrorBody, ErrorResponse},
};

pub fn error_payload(error: &ApiError, request_id: impl Into<String>) -> ErrorResponse {
    ErrorResponse {
        error: ErrorBody {
            code: error.public_code(),
            message: error.public_message(),
        },
        request_id: request_id.into(),
    }
}
