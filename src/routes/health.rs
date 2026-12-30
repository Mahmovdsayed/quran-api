use crate::{
    core::http_response::{ ApiResult, ok_response },
    infrastructure::observability::new_request_id,
};
use serde_json::{ Value, json };

pub async fn handler() -> ApiResult<Value> {
    let request_id = new_request_id();
    ok_response(
        json!({
            "status": "ok",
            "service": "quran-api"
        }),
        request_id
    )
}
