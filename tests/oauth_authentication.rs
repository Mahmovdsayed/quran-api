use axum::{
    Json, Router,
    body::Body,
    extract::State,
    http::{HeaderMap, Request, StatusCode},
    routing::{get, post},
};
use http_body_util::BodyExt;
use quran_api::{
    AppState, build_router, core::config::Config,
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
struct OAuthMockState {
    token_calls: Arc<AtomicUsize>,
    api_calls: Arc<AtomicUsize>,
    mode: MockMode,
    expires_in: u64,
    expected_scope: &'static str,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum MockMode {
    Success,
    InvalidClient,
    InvalidScope,
    Always401OnApi,
}

async fn mock_oauth_token(
    State(state): State<OAuthMockState>,
    headers: HeaderMap,
    body: String,
) -> (StatusCode, Json<Value>) {
    state.token_calls.fetch_add(1, Ordering::SeqCst);

    let auth = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    assert!(auth.starts_with("Basic "), "expected HTTP Basic auth");
    assert!(
        headers.get("user-agent").is_some(),
        "expected User-Agent header"
    );
    assert!(
        body.contains("grant_type=client_credentials"),
        "expected grant_type=client_credentials"
    );
    assert!(
        body.contains(&format!(
            "scope={}",
            urlencoding::encode(state.expected_scope)
        )),
        "expected scope={}",
        state.expected_scope
    );

    match state.mode {
        MockMode::InvalidClient => (
            StatusCode::UNAUTHORIZED,
            Json(json!({
                "error": "invalid_client",
                "error_description": "Client authentication failed"
            })),
        ),
        MockMode::InvalidScope => (
            StatusCode::BAD_REQUEST,
            Json(json!({
                "error": "invalid_scope",
                "error_description": "The requested scope is not allowed"
            })),
        ),
        MockMode::Success | MockMode::Always401OnApi => {
            let n = state.token_calls.load(Ordering::SeqCst);
            (
                StatusCode::OK,
                Json(json!({
                    "access_token": format!("tok-{n}"),
                    "token_type": "bearer",
                    "expires_in": state.expires_in
                })),
            )
        }
    }
}

async fn mock_chapters(
    State(state): State<OAuthMockState>,
    headers: HeaderMap,
) -> (StatusCode, Json<Value>) {
    state.api_calls.fetch_add(1, Ordering::SeqCst);
    assert_eq!(
        headers.get("x-client-id").and_then(|v| v.to_str().ok()),
        Some("test-client-id")
    );
    assert!(
        headers.get("x-auth-token").is_some(),
        "expected x-auth-token header"
    );

    if state.mode == MockMode::Always401OnApi {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "message": "token rejected" })),
        );
    }

    (
        StatusCode::OK,
        Json(json!({
            "chapters": [{ "id": 1, "name_simple": "Al-Fatihah", "name_arabic": "الفاتحة", "verses_count": 7 }]
        })),
    )
}

async fn spawn_mock(
    mode: MockMode,
    expires_in: u64,
    expected_scope: &'static str,
) -> (String, OAuthMockState) {
    let state = OAuthMockState {
        token_calls: Arc::new(AtomicUsize::new(0)),
        api_calls: Arc::new(AtomicUsize::new(0)),
        mode,
        expires_in,
        expected_scope,
    };

    let app = Router::new()
        .route("/oauth2/token", post(mock_oauth_token))
        .route("/content/api/v4/chapters", get(mock_chapters))
        .with_state(state.clone());

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });

    (format!("http://{addr}"), state)
}

fn config_for(base: &str, legacy_scope: bool) -> Config {
    Config {
        quran_api_base_url: format!("{base}/content/api/v4"),
        quran_oauth_base_url: base.to_owned(),
        quran_search_base_url: format!("{base}/search/api/v1"),
        quran_reflect_base_url: format!("{base}/quran-reflect/v1"),
        quran_client_id: "test-client-id".into(),
        quran_client_secret: "test-client-secret".into(),
        quran_oauth_legacy_scope: legacy_scope,
        redis_url: None,
        redis_connect_timeout_ms: 300,
        redis_operation_timeout_ms: 200,
        redis_cooldown_seconds: 5,
        rate_limit_max_requests: 120,
        rate_limit_window_seconds: 60,
        cache_ttl_seconds: 0,
        cache_metadata_ttl_seconds: 0,
        cache_audio_ttl_seconds: 0,
        cache_search_ttl_seconds: 0,
        l1_cache_max_entries: 64,
        oauth_timeout_seconds: 2,
        http_timeout_seconds: 2,
        http_connect_timeout_seconds: 1,
        http_total_budget_seconds: 5,
        http_max_retries: 0,
        port: 0,
    }
}

async fn json_body(resp: axum::response::Response) -> Value {
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap()
}

#[tokio::test]
async fn acquires_caches_and_refreshes_expired_token_and_supports_legacy_scope() {
    let (base, state) = spawn_mock(MockMode::Success, 61, "content").await;
    let provider = Arc::new(QuranFoundationProvider::new(config_for(&base, true)).unwrap());
    let app = build_router(AppState::new(provider, None));

    let r1 = app
        .clone()
        .oneshot(
            Request::get("/api/quran/chapters")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(r1.status(), StatusCode::OK);
    assert_eq!(state.token_calls.load(Ordering::SeqCst), 1);

    let r2 = app
        .clone()
        .oneshot(
            Request::get("/api/quran/chapters")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(r2.status(), StatusCode::OK);
    assert_eq!(state.token_calls.load(Ordering::SeqCst), 1);

    tokio::time::sleep(Duration::from_millis(1100)).await;

    let r3 = app
        .oneshot(
            Request::get("/api/quran/chapters")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(r3.status(), StatusCode::OK);
    assert_eq!(state.token_calls.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn classifies_invalid_client_and_invalid_scope_without_exposing_secrets() {
    let (bad_client_base, bad_client_state) =
        spawn_mock(MockMode::InvalidClient, 3600, "content.quran.read").await;
    let p1 = Arc::new(QuranFoundationProvider::new(config_for(&bad_client_base, false)).unwrap());
    let app1 = build_router(AppState::new(p1, None));

    let res1 = app1
        .oneshot(
            Request::get("/api/quran/chapters")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res1.status(), StatusCode::UNAUTHORIZED);
    let body1 = json_body(res1).await;
    assert_eq!(body1["error"]["code"], "UNAUTHORIZED");
    assert!(!body1.to_string().contains("test-client-secret"));
    assert_eq!(bad_client_state.token_calls.load(Ordering::SeqCst), 1);
    assert_eq!(bad_client_state.api_calls.load(Ordering::SeqCst), 0);

    let (bad_scope_base, _) = spawn_mock(MockMode::InvalidScope, 3600, "content.quran.read").await;
    let p2 = Arc::new(QuranFoundationProvider::new(config_for(&bad_scope_base, false)).unwrap());
    let app2 = build_router(AppState::new(p2, None));

    let res2 = app2
        .oneshot(
            Request::get("/api/quran/chapters")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res2.status(), StatusCode::FORBIDDEN);
    let body2 = json_body(res2).await;
    assert_eq!(body2["error"]["code"], "INSUFFICIENT_SCOPE");
}

#[tokio::test]
async fn retries_only_once_after_api_401() {
    let (base, state) = spawn_mock(MockMode::Always401OnApi, 3600, "content.quran.read").await;
    let provider = Arc::new(QuranFoundationProvider::new(config_for(&base, false)).unwrap());
    let app = build_router(AppState::new(provider, None));

    let res = app
        .oneshot(
            Request::get("/api/quran/chapters")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(state.token_calls.load(Ordering::SeqCst), 2);
    assert_eq!(state.api_calls.load(Ordering::SeqCst), 2);
}

#[test]
fn rejects_mixed_prelive_and_production_urls() {
    let mut cfg = config_for("https://apis.quran.foundation", false);
    cfg.quran_api_base_url = "https://apis.quran.foundation/content/api/v4".into();
    cfg.quran_oauth_base_url = "https://prelive-oauth2.quran.foundation".into();
    assert!(cfg.validate_environment_consistency().is_err());

    cfg.quran_oauth_base_url = "https://oauth2.quran.foundation".into();
    assert!(cfg.validate_environment_consistency().is_ok());

    cfg.quran_api_base_url = "https://apis-prelive.quran.foundation/content/api/v4".into();
    cfg.quran_oauth_base_url = "https://prelive-oauth2.quran.foundation".into();
    cfg.quran_search_base_url = "https://apis-prelive.quran.foundation/search/api/v1".into();
    assert!(cfg.validate_environment_consistency().is_ok());
}
