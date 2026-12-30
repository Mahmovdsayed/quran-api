use crate::{
    core::http_response::{ApiResult, ok_response},
    infrastructure::{observability::new_request_id, redis_client::RedisStatus},
    routes::common::AppState,
};
use axum::extract::State;
use serde_json::{Value, json};

pub async fn handler(State(state): State<AppState>) -> ApiResult<Value> {
    let request_id = new_request_id();
    let redis_status = state.provider.redis_status();
    let cache_mode = match redis_status {
        RedisStatus::Disabled => "l1_only",
        RedisStatus::Connected => "l1_l2_redis",
        RedisStatus::Degraded => "l1_fallback_redis_degraded",
    };
    ok_response(
        json!({
            "status": "ready",
            "service": "quran-api",
            "cache_mode": cache_mode,
            "dependencies": {
                "redis": redis_status.as_str()
            }
        }),
        request_id,
    )
}
