use crate::{
    core::http_response::{ ApiResult, ok_response },
    infrastructure::observability::new_request_id,
};
use serde_json::{ Value, json };

pub async fn handler() -> ApiResult<Value> {
    let request_id = new_request_id();
    ok_response(
        json!({
            "service": "quran-api",
            "version": env!("CARGO_PKG_VERSION"),
            "status": "ok",
            "endpoints": {
                "health": "/api/health",
                "chapters": "/api/quran/chapters",
                "verses": "/api/quran/verses/{verse_key}",
                "resources": "/api/quran/resources/translations",
                "audio": "/api/audio/recitations",
                "quranic_audio": "/api/audio/quranic_audio/qaris",
                "search": "/api/search"
            }
        }),
        request_id
    )
}
