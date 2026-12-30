use axum::{
    Json, Router,
    body::Body,
    extract::State,
    http::{Request, StatusCode},
    routing::{get, post},
};
use http_body_util::BodyExt;
use quran_api::{
    AppState, build_router,
    core::config::Config,
    infrastructure::{cache::TieredCache, memory_cache::MemoryCache},
    providers::quran_foundation::adapter::QuranFoundationProvider,
};
use serde_json::{Value, json};
use std::{
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};
use tokio::net::TcpListener;
use tower::ServiceExt;

#[derive(Clone)]
struct MockState {
    token_calls: Arc<AtomicUsize>,
    content_calls: Arc<AtomicUsize>,
    reject_first_token: Arc<AtomicUsize>,
}

async fn mock_oauth(State(state): State<MockState>) -> Json<Value> {
    let n = state.token_calls.fetch_add(1, Ordering::SeqCst) + 1;
    Json(json!({
        "access_token": format!("mock-token-{n}"),
        "expires_in": 3600
    }))
}

async fn mock_chapters(
    State(state): State<MockState>,
    req: Request<Body>,
) -> (StatusCode, Json<Value>) {
    let count = state.content_calls.fetch_add(1, Ordering::SeqCst);
    if state.reject_first_token.load(Ordering::SeqCst) > 0 && count == 0 {
        let auth = req
            .headers()
            .get("x-auth-token")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        if auth == "mock-token-1" {
            return (
                StatusCode::UNAUTHORIZED,
                Json(json!({ "message": "token expired" })),
            );
        }
    }
    (
        StatusCode::OK,
        Json(json!({
            "chapters": [{
                "id": 1,
                "name_simple": "Al-Fatihah",
                "name_arabic": "الفاتحة",
                "verses_count": 7,
                "translated_name": { "language_name": "english", "name": "The Opener" }
            }]
        })),
    )
}

async fn mock_verses_by_chapter() -> Json<Value> {
    Json(json!({
        "verses": [{ "id": 1, "verse_key": "1:1", "verse_number": 1, "text_uthmani": "بِسْمِ اللَّهِ" }],
        "pagination": { "per_page": 1, "current_page": 1, "next_page": 2, "total_pages": 7, "total_records": 7 }
    }))
}

async fn mock_translations() -> Json<Value> {
    Json(json!({
        "translations": [{ "resource_id": 131, "text": "In the name of Allah" }]
    }))
}

async fn mock_tafsirs() -> Json<Value> {
    Json(json!({
        "tafsirs": [{ "resource_id": 169, "text": "Tafsir content" }]
    }))
}

async fn mock_audio_chapter() -> Json<Value> {
    Json(json!({
        "audio_file": {
            "id": 1,
            "chapter_id": 1,
            "audio_url": "https://download.quranicaudio.com/qdc/mishari_al_afasy/murattal/1.mp3",
            "timestamps": [{ "verse_key": "1:1", "timestamp_from": 0, "timestamp_to": 5000 }]
        }
    }))
}

async fn mock_qiraat_forbidden() -> (StatusCode, Json<Value>) {
    (
        StatusCode::FORBIDDEN,
        Json(json!({ "message": "insufficient scope for qiraat" })),
    )
}

async fn mock_search() -> Json<Value> {
    Json(json!({
        "search": {
            "query": "mercy",
            "total_results": 1,
            "results": [{ "verse_key": "1:1" }]
        }
    }))
}

async fn spawn_mock_upstream(reject_first_token: bool) -> (String, MockState) {
    let state = MockState {
        token_calls: Arc::new(AtomicUsize::new(0)),
        content_calls: Arc::new(AtomicUsize::new(0)),
        reject_first_token: Arc::new(AtomicUsize::new(if reject_first_token { 1 } else { 0 })),
    };

    let app = Router::new()
        .route("/oauth2/token", post(mock_oauth))
        .route("/content/api/v4/chapters", get(mock_chapters))
        .route(
            "/content/api/v4/verses/by_chapter/{id}",
            get(mock_verses_by_chapter),
        )
        .route(
            "/content/api/v4/quran/translations/{id}",
            get(mock_translations),
        )
        .route("/content/api/v4/quran/tafsirs/{id}", get(mock_tafsirs))
        .route(
            "/content/api/v4/chapter_recitations/{reciter}/{chapter}",
            get(mock_audio_chapter),
        )
        .route("/content/api/v4/qiraat/readers", get(mock_qiraat_forbidden))
        .route("/search/api/v1/search", get(mock_search))
        .with_state(state.clone());

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });

    (format!("http://{addr}"), state)
}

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
        redis_connect_timeout_ms: 500,
        redis_operation_timeout_ms: 300,
        redis_cooldown_seconds: 10,
        rate_limit_max_requests: 120,
        rate_limit_window_seconds: 60,
        cache_ttl_seconds: 60,
        cache_metadata_ttl_seconds: 60,
        cache_audio_ttl_seconds: 60,
        cache_search_ttl_seconds: 60,
        l1_cache_max_entries: 128,
        oauth_timeout_seconds: 2,
        http_timeout_seconds: 5,
        http_connect_timeout_seconds: 2,
        http_total_budget_seconds: 6,
        http_max_retries: 1,
        port: 0,
    }
}

async fn body_json(resp: axum::response::Response) -> Value {
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap()
}

#[tokio::test]
async fn memory_cache_and_expiry_work() {
    let cache = MemoryCache::new(64);
    cache
        .set("k1".into(), "v1".into(), Duration::from_millis(80))
        .await;
    assert_eq!(cache.get("k1").await.as_deref(), Some("v1"));
    tokio::time::sleep(Duration::from_millis(120)).await;
    assert!(cache.get("k1").await.is_none());
}

#[tokio::test]
async fn tiered_cache_does_not_cache_errors() {
    let cache = TieredCache::new(64, None);
    let err: Result<Value, quran_api::ApiError> = cache
        .get_or_load("err-key", Duration::from_secs(60), || async {
            Err(quran_api::ApiError::Upstream)
        })
        .await;
    assert!(err.is_err());
    assert!(cache.get_raw("err-key").await.is_none());
}

#[tokio::test]
async fn routes_proxy_cache_and_refresh_on_401() {
    let (base, mock_state) = spawn_mock_upstream(true).await;
    let provider = Arc::new(QuranFoundationProvider::new(test_config(&base)).unwrap());
    let app = build_router(AppState::new(provider, None));

    let res = app
        .clone()
        .oneshot(
            Request::get("/api/quran/chapters?language=en")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let json = body_json(res).await;
    assert_eq!(json["data"]["chapters"][0]["id"], 1);
    assert_eq!(mock_state.token_calls.load(Ordering::SeqCst), 2);
    assert_eq!(mock_state.content_calls.load(Ordering::SeqCst), 2);

    let res_cached = app
        .clone()
        .oneshot(
            Request::get("/api/quran/chapters?language=en")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_cached.status(), StatusCode::OK);
    assert_eq!(mock_state.content_calls.load(Ordering::SeqCst), 2);

    let res_verses = app
        .clone()
        .oneshot(
            Request::get("/api/quran/verses/by_chapter/1?page=1&per_page=1")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_verses.status(), StatusCode::OK);
    let vj = body_json(res_verses).await;
    assert_eq!(vj["data"]["pagination"]["total_records"], 7);

    let res_tr = app
        .clone()
        .oneshot(
            Request::get("/api/quran/translations/131?chapter_number=1")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_tr.status(), StatusCode::OK);

    let res_taf = app
        .clone()
        .oneshot(
            Request::get("/api/quran/tafsirs/169?chapter_number=1")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_taf.status(), StatusCode::OK);

    let res_audio = app
        .clone()
        .oneshot(
            Request::get("/api/audio/chapter_recitations/7/1?segments=true")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_audio.status(), StatusCode::OK);
    let aj = body_json(res_audio).await;
    assert_eq!(
        aj["data"]["audio_file"]["audio_url"],
        "https://download.quranicaudio.com/qdc/mishari_al_afasy/murattal/1.mp3"
    );

    let res_qiraat = app
        .clone()
        .oneshot(
            Request::get("/api/quran/qiraat/readers")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_qiraat.status(), StatusCode::FORBIDDEN);
    let qj = body_json(res_qiraat).await;
    assert_eq!(qj["error"]["code"], "INSUFFICIENT_SCOPE");

    let res_search = app
        .clone()
        .oneshot(
            Request::get("/api/search?q=mercy")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_search.status(), StatusCode::OK);
    let sj = body_json(res_search).await;
    assert_eq!(sj["data"]["search"]["total_results"], 1);

    let res_bad = app
        .clone()
        .oneshot(
            Request::get("/api/quran/chapters/999")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_bad.status(), StatusCode::BAD_REQUEST);

    let res_bad_search = app
        .oneshot(Request::get("/api/search").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res_bad_search.status(), StatusCode::BAD_REQUEST);
}
