use axum::{
    Json, Router,
    body::Body,
    http::{Request, StatusCode},
    routing::{get, post},
};
use http_body_util::BodyExt;
use quran_api::{
    AppState, build_router,
    core::config::Config,
    infrastructure::{
        cache::RedisCache,
        rate_limit::RateLimiter,
        redis_client::{RedisStatus, SharedRedis},
    },
    providers::quran_foundation::adapter::QuranFoundationProvider,
};
use serde_json::{Value, json};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::net::TcpListener;
use tower::ServiceExt;

fn test_config(base: &str) -> Config {
    Config {
        quran_api_base_url: format!("{base}/content/api/v4"),
        quran_oauth_base_url: base.to_owned(),
        quran_search_base_url: format!("{base}/search/api/v1"),
        quran_reflect_base_url: format!("{base}/quran-reflect/v1"),
        quran_client_id: "test-client".into(),
        quran_client_secret: "test-secret".into(),
        quran_oauth_legacy_scope: false,
        redis_url: None,
        redis_connect_timeout_ms: 300,
        redis_operation_timeout_ms: 200,
        redis_cooldown_seconds: 5,
        rate_limit_max_requests: 10,
        rate_limit_window_seconds: 60,
        cache_ttl_seconds: 60,
        cache_metadata_ttl_seconds: 60,
        cache_audio_ttl_seconds: 60,
        cache_search_ttl_seconds: 60,
        l1_cache_max_entries: 128,
        oauth_timeout_seconds: 1,
        http_timeout_seconds: 1,
        http_connect_timeout_seconds: 1,
        http_total_budget_seconds: 2,
        http_max_retries: 2,
        port: 0,
    }
}

async fn body_json(resp: axum::response::Response) -> Value {
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap()
}

#[tokio::test]
async fn optional_redis_missing_and_unreachable_fall_back_fast() {
    let disabled = SharedRedis::connect_optional(
        None,
        Duration::from_millis(300),
        Duration::from_millis(200),
        5,
    )
    .await;
    assert_eq!(disabled.status(), RedisStatus::Disabled);

    let cache = RedisCache::from_shared(disabled.clone(), 60);
    assert_eq!(cache.get_raw("k").await.unwrap(), None);
    assert!(
        cache
            .set_raw("k", "v", Duration::from_secs(60))
            .await
            .is_ok()
    );

    let limiter = RateLimiter::from_shared(disabled, 1, 60);
    assert!(limiter.check("client-1").await.is_ok());
    assert!(limiter.check("client-1").await.is_ok());

    let started = Instant::now();
    let unreachable = SharedRedis::connect_optional(
        Some("redis://127.0.0.1:1"),
        Duration::from_millis(300),
        Duration::from_millis(200),
        5,
    )
    .await;
    assert_eq!(unreachable.status(), RedisStatus::Disabled);
    assert!(started.elapsed() < Duration::from_secs(2));
}

#[tokio::test]
async fn health_and_ready_work_without_redis() {
    let provider =
        Arc::new(QuranFoundationProvider::new(test_config("http://127.0.0.1:1")).unwrap());
    let app = build_router(AppState::new(provider, None));

    let health = app
        .clone()
        .oneshot(Request::get("/api/health").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(health.status(), StatusCode::OK);
    let hj = body_json(health).await;
    assert_eq!(hj["data"]["status"], "ok");
    assert_eq!(hj["data"]["service"], "quran-api");

    let ready = app
        .oneshot(Request::get("/api/ready").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(ready.status(), StatusCode::OK);
    let rj = body_json(ready).await;
    assert_eq!(rj["data"]["status"], "ready");
    assert_eq!(rj["data"]["cache_mode"], "l1_only");
    assert_eq!(rj["data"]["dependencies"]["redis"], "disabled");
}

#[tokio::test]
async fn slow_oauth_times_out_within_budget() {
    async fn slow_oauth() -> Json<Value> {
        tokio::time::sleep(Duration::from_secs(5)).await;
        Json(json!({ "access_token": "late", "expires_in": 3600 }))
    }

    let app = Router::new().route("/oauth2/token", post(slow_oauth));
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });

    let provider =
        Arc::new(QuranFoundationProvider::new(test_config(&format!("http://{addr}"))).unwrap());
    let router = build_router(AppState::new(provider, None));

    let started = Instant::now();
    let res = router
        .oneshot(
            Request::get("/api/quran/chapters")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert!(started.elapsed() < Duration::from_secs(3));
}

#[tokio::test]
async fn slow_upstream_respects_total_budget() {
    async fn fast_oauth() -> Json<Value> {
        Json(json!({ "access_token": "ok-token", "expires_in": 3600 }))
    }
    async fn slow_chapters() -> Json<Value> {
        tokio::time::sleep(Duration::from_secs(5)).await;
        Json(json!({ "chapters": [] }))
    }

    let app = Router::new()
        .route("/oauth2/token", post(fast_oauth))
        .route("/content/api/v4/chapters", get(slow_chapters));
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });

    let provider =
        Arc::new(QuranFoundationProvider::new(test_config(&format!("http://{addr}"))).unwrap());
    let router = build_router(AppState::new(provider, None));

    let started = Instant::now();
    let res = router
        .oneshot(
            Request::get("/api/quran/chapters")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert!(started.elapsed() < Duration::from_secs(4));
}
