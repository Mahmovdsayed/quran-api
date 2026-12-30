use axum::{
    Json, Router,
    body::Body,
    extract::{Query, State},
    http::{Request, StatusCode, Uri},
    routing::{get, post},
};
use http_body_util::BodyExt;
use quran_api::{
    AppState, build_router, core::config::Config,
    providers::quran_foundation::adapter::QuranFoundationProvider,
};
use serde_json::{Value, json};
use std::{
    collections::{BTreeSet, HashMap},
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};
use tokio::net::TcpListener;
use tower::ServiceExt;

#[derive(Clone)]
struct AuditUpstreamState {
    chapter_calls: Arc<AtomicUsize>,
    fail_page_two: bool,
    loop_pagination: bool,
}

async fn oauth_handler() -> Json<Value> {
    Json(json!({ "access_token": "audit-token", "expires_in": 3600 }))
}

async fn chapters_handler(
    State(state): State<AuditUpstreamState>,
    Query(params): Query<HashMap<String, String>>,
) -> (StatusCode, Json<Value>) {
    state.chapter_calls.fetch_add(1, Ordering::SeqCst);
    let lang = params.get("language").map(String::as_str).unwrap_or("en");
    let page = params
        .get("page")
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(1);

    if state.fail_page_two && page == 2 {
        return (
            StatusCode::BAD_GATEWAY,
            Json(json!({ "message": "upstream page 2 failure" })),
        );
    }

    if state.loop_pagination {
        return (
            StatusCode::OK,
            Json(json!({
                "chapters": [{
                    "id": 1,
                    "name_simple": "Al-Fatihah",
                    "name_arabic": "الفاتحة",
                    "verses_count": 7,
                    "translated_name": { "language_name": lang, "name": "The Opener" }
                }],
                "pagination": {
                    "per_page": 1,
                    "current_page": page,
                    "next_page": 1,
                    "total_pages": 2,
                    "total_records": 2
                }
            })),
        );
    }

    let (start, end, next_page) = match page {
        1 => (1u32, 50u32, Some(2u32)),
        2 => (50u32, 100u32, Some(3u32)),
        3 => (101u32, 114u32, None),
        _ => (0u32, 0u32, None),
    };

    let chapters: Vec<Value> = if start == 0 {
        vec![]
    } else {
        (start..=end)
            .map(|id| {
                json!({
                    "id": id,
                    "name_simple": format!("Surah {id}"),
                    "name_arabic": format!("سورة {id}"),
                    "verses_count": 7,
                    "translated_name": { "language_name": lang, "name": format!("Translated {id} ({lang})") }
                })
            })
            .collect()
    };

    (
        StatusCode::OK,
        Json(json!({
            "chapters": chapters,
            "pagination": {
                "per_page": 50,
                "current_page": page,
                "next_page": next_page,
                "total_pages": 3,
                "total_records": 114
            }
        })),
    )
}

async fn echo_content_handler(uri: Uri) -> Json<Value> {
    let path = uri.path().to_owned();
    let query = uri.query().unwrap_or("").to_owned();
    if path.ends_with("/resources/mushafs") {
        return Json(json!({
            "mushafs": [],
            "echo": { "path": path, "query": query }
        }));
    }
    Json(json!({
        "echo": {
            "path": path,
            "query": query
        }
    }))
}

async fn spawn_audit_upstream(
    fail_page_two: bool,
    loop_pagination: bool,
) -> (String, AuditUpstreamState) {
    let state = AuditUpstreamState {
        chapter_calls: Arc::new(AtomicUsize::new(0)),
        fail_page_two,
        loop_pagination,
    };
    let app = Router::new()
        .route("/oauth2/token", post(oauth_handler))
        .route("/content/api/v4/chapters", get(chapters_handler))
        .fallback(get(echo_content_handler))
        .with_state(state.clone());

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });

    (format!("http://{addr}"), state)
}

fn audit_config(base: &str) -> Config {
    Config {
        quran_api_base_url: format!("{base}/content/api/v4"),
        quran_oauth_base_url: base.to_owned(),
        quran_search_base_url: format!("{base}/search/api/v1"),
        quran_reflect_base_url: format!("{base}/quran-reflect/v1"),
        quran_client_id: "audit-client".into(),
        quran_client_secret: "audit-secret".into(),
        quran_oauth_legacy_scope: false,
        redis_url: None,
        redis_connect_timeout_ms: 300,
        redis_operation_timeout_ms: 200,
        redis_cooldown_seconds: 5,
        rate_limit_max_requests: 120,
        rate_limit_window_seconds: 60,
        cache_ttl_seconds: 60,
        cache_metadata_ttl_seconds: 60,
        cache_audio_ttl_seconds: 60,
        cache_search_ttl_seconds: 60,
        l1_cache_max_entries: 512,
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
async fn chapters_aggregates_all_114_unique_ids_and_respects_explicit_page() {
    let (base, state) = spawn_audit_upstream(false, false).await;
    let provider = Arc::new(QuranFoundationProvider::new(audit_config(&base)).unwrap());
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
    let body = json_body(res).await;
    let chapters = body["data"]["chapters"].as_array().unwrap();
    assert_eq!(chapters.len(), 114);

    let ids: BTreeSet<u64> = chapters.iter().map(|c| c["id"].as_u64().unwrap()).collect();
    let expected: BTreeSet<u64> = (1..=114).collect();
    assert_eq!(ids, expected);
    assert_eq!(chapters[0]["translated_name"]["language_name"], "en");
    assert_eq!(body["data"]["pagination"]["next_page"], Value::Null);
    assert_eq!(state.chapter_calls.load(Ordering::SeqCst), 3);

    let res_ar = app
        .clone()
        .oneshot(
            Request::get("/api/quran/chapters?language=ar")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_ar.status(), StatusCode::OK);
    let body_ar = json_body(res_ar).await;
    assert_eq!(
        body_ar["data"]["chapters"][0]["translated_name"]["language_name"],
        "ar"
    );
    assert_eq!(state.chapter_calls.load(Ordering::SeqCst), 6);

    let res_page1 = app
        .oneshot(
            Request::get("/api/quran/chapters?language=en&page=1")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_page1.status(), StatusCode::OK);
    let body_p1 = json_body(res_page1).await;
    assert_eq!(body_p1["data"]["chapters"].as_array().unwrap().len(), 50);
    assert_eq!(body_p1["data"]["pagination"]["next_page"], 2);
}

#[tokio::test]
async fn pagination_loop_guard_and_partial_error_safety() {
    let (loop_base, _) = spawn_audit_upstream(false, true).await;
    let loop_provider = Arc::new(QuranFoundationProvider::new(audit_config(&loop_base)).unwrap());
    let loop_app = build_router(AppState::new(loop_provider, None));

    let res_loop = loop_app
        .oneshot(
            Request::get("/api/quran/chapters")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_loop.status(), StatusCode::OK);
    let loop_body = json_body(res_loop).await;
    assert_eq!(loop_body["data"]["chapters"].as_array().unwrap().len(), 1);

    let (fail_base, _) = spawn_audit_upstream(true, false).await;
    let fail_provider = Arc::new(QuranFoundationProvider::new(audit_config(&fail_base)).unwrap());
    let fail_app = build_router(AppState::new(fail_provider, None));

    let res_fail = fail_app
        .oneshot(
            Request::get("/api/quran/chapters")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_fail.status(), StatusCode::SERVICE_UNAVAILABLE);
}

#[tokio::test]
async fn every_registered_route_resolves_and_forwards_parameters() {
    let (base, _) = spawn_audit_upstream(false, false).await;
    let provider = Arc::new(QuranFoundationProvider::new(audit_config(&base)).unwrap());
    let app = build_router(AppState::new(provider, None));

    let routes: &[(&str, &str)] = &[
        ("/", ""),
        ("/api", ""),
        ("/health", ""),
        ("/api/health", ""),
        ("/ready", ""),
        ("/api/ready", ""),
        ("/api/quran/chapters", "chapters"),
        (
            "/api/quran/chapters/1?language=en",
            "/content/api/v4/chapters/1",
        ),
        (
            "/api/quran/chapters/1/info?language=en",
            "/content/api/v4/chapters/1/info",
        ),
        (
            "/api/quran/verses/by_chapter/1?tafsir_fields=resource_name&words=true",
            "/content/api/v4/verses/by_chapter/1",
        ),
        (
            "/api/quran/verses/by_key/1:1?fields=text_uthmani",
            "/content/api/v4/verses/by_key/1%3A1",
        ),
        (
            "/api/quran/verses/1:1",
            "/content/api/v4/verses/by_key/1%3A1",
        ),
        (
            "/api/quran/verses/by_page/1?mushaf=1",
            "/content/api/v4/verses/by_page/1",
        ),
        (
            "/api/quran/verses/by_juz/1",
            "/content/api/v4/verses/by_juz/1",
        ),
        (
            "/api/quran/verses/by_hizb/1",
            "/content/api/v4/verses/by_hizb/1",
        ),
        (
            "/api/quran/verses/by_rub_el_hizb/1",
            "/content/api/v4/verses/by_rub/1",
        ),
        (
            "/api/quran/verses/by_ruku/1",
            "/content/api/v4/verses/by_ruku/1",
        ),
        (
            "/api/quran/verses/by_manzil/1",
            "/content/api/v4/verses/by_manzil/1",
        ),
        (
            "/api/quran/verses/by_range?from=1:1&to=1:7",
            "/content/api/v4/verses/by_range",
        ),
        ("/api/quran/verses/random", "/content/api/v4/verses/random"),
        (
            "/api/quran/verses/uthmani?chapter_number=1",
            "/content/api/v4/quran/verses/uthmani",
        ),
        (
            "/api/quran/verses/uthmani_simple?chapter_number=1",
            "/content/api/v4/quran/verses/uthmani_simple",
        ),
        (
            "/api/quran/verses/uthmani_tajweed?chapter_number=1",
            "/content/api/v4/quran/verses/uthmani_tajweed",
        ),
        (
            "/api/quran/verses/imlaei?chapter_number=1",
            "/content/api/v4/quran/verses/imlaei",
        ),
        (
            "/api/quran/verses/imlaei_simple?chapter_number=1",
            "/content/api/v4/quran/verses/imlaei_simple",
        ),
        (
            "/api/quran/verses/indopak?chapter_number=1",
            "/content/api/v4/quran/verses/indopak",
        ),
        (
            "/api/quran/verses/indopak_nastaleeq?chapter_number=1",
            "/content/api/v4/quran/verses/indopak_nastaleeq",
        ),
        (
            "/api/quran/verses/qpc_hafs?chapter_number=1",
            "/content/api/v4/quran/verses/qpc_hafs",
        ),
        (
            "/api/quran/verses/code_v1?mushaf=1",
            "/content/api/v4/quran/verses/code_v1",
        ),
        (
            "/api/quran/verses/code_v2?mushaf=1",
            "/content/api/v4/quran/verses/code_v2",
        ),
        ("/api/quran/juzs?mushaf=1", "/content/api/v4/juzs"),
        (
            "/api/quran/translations/131?page=1&per_page=10",
            "/content/api/v4/quran/translations/131",
        ),
        (
            "/api/quran/tafsirs/169?page=1&per_page=10",
            "/content/api/v4/quran/tafsirs/169",
        ),
        (
            "/api/quran/resources/translations?language=en",
            "/content/api/v4/resources/translations",
        ),
        (
            "/api/quran/resources/translations/131/info?language=en",
            "/content/api/v4/resources/translations/131/info",
        ),
        (
            "/api/quran/resources/tafsirs?language=en",
            "/content/api/v4/resources/tafsirs",
        ),
        (
            "/api/quran/resources/tafsirs/169/info?language=en",
            "/content/api/v4/resources/tafsirs/169/info",
        ),
        (
            "/api/quran/resources/recitations?language=en",
            "/content/api/v4/resources/recitations",
        ),
        (
            "/api/quran/resources/recitations/7/info?language=en",
            "/content/api/v4/resources/recitations/7/info",
        ),
        (
            "/api/quran/resources/recitation_styles",
            "/content/api/v4/resources/recitation_styles",
        ),
        (
            "/api/quran/resources/chapter_reciters?language=en",
            "/content/api/v4/resources/chapter_reciters",
        ),
        (
            "/api/quran/resources/languages?language=en",
            "/content/api/v4/resources/languages",
        ),
        (
            "/api/quran/resources/mushafs?language=en",
            "/content/api/v4/resources/mushafs",
        ),
        (
            "/api/quran/resources/chapter_infos?language=en",
            "/content/api/v4/resources/chapter_infos",
        ),
        (
            "/api/quran/resources/verse_media",
            "/content/api/v4/resources/verse_media",
        ),
        (
            "/api/quran/related_verses/1:1?language=en",
            "/content/api/v4/verses/1%3A1/related_verses",
        ),
        ("/api/quran/footnotes/1", "/content/api/v4/foot_notes/1"),
        (
            "/api/quran/hadith/references/1:1?language=en",
            "/content/api/v4/hadith/references/by_ayah/1%3A1",
        ),
        (
            "/api/quran/hadith/by_ayah/1:1?limit=5",
            "/content/api/v4/hadith/by_ayah/1%3A1",
        ),
        (
            "/api/quran/hadith/count?from=1:1&to=1:7",
            "/content/api/v4/hadith/count",
        ),
        (
            "/api/quran/answers/by_ayah/1:1",
            "/content/api/v4/answers/by_ayah/1%3A1",
        ),
        (
            "/api/quran/answers/count?from=1:1&to=1:7",
            "/content/api/v4/answers/count",
        ),
        ("/api/quran/answers/q-1", "/content/api/v4/answers/q-1"),
        (
            "/api/quran/qiraat/readers?include=transmitters",
            "/content/api/v4/qiraat/readers",
        ),
        (
            "/api/quran/qiraat/verses/1:1?text_field=text_uthmani",
            "/content/api/v4/qiraat/verses/1%3A1",
        ),
        (
            "/api/quran/qiraat/chapters/1?per_page=100&text_field=uthmani",
            "/content/api/v4/qiraat/chapters/1",
        ),
        (
            "/api/quran/qiraat/junctures/1?text_field=imlaei",
            "/content/api/v4/qiraat/junctures/1",
        ),
        (
            "/api/quran/quran_reflect/posts?tab=qdc&filter[postTypeIds]=1&filter[strictLanguages]=true",
            "/quran-reflect/v1/posts/feed",
        ),
        (
            "/api/quran/quran_reflect/posts/10",
            "/quran-reflect/v1/posts/10",
        ),
        (
            "/api/audio/recitations?language=en",
            "/content/api/v4/resources/recitations",
        ),
        (
            "/api/audio/recitations/7?chapter_number=1",
            "/content/api/v4/recitations/7",
        ),
        (
            "/api/audio/recitations/7/info?language=en",
            "/content/api/v4/resources/recitations/7/info",
        ),
        (
            "/api/audio/recitations/7/by_chapter/1",
            "/content/api/v4/recitations/7/by_chapter/1",
        ),
        (
            "/api/audio/recitations/7/by_ayah/1:1",
            "/content/api/v4/recitations/7/by_ayah/1%3A1",
        ),
        (
            "/api/audio/recitations/7/by_juz/1",
            "/content/api/v4/recitations/7/by_juz/1",
        ),
        (
            "/api/audio/recitations/7/by_page/1",
            "/content/api/v4/recitations/7/by_page/1",
        ),
        (
            "/api/audio/recitations/7/by_hizb/1",
            "/content/api/v4/recitations/7/by_hizb/1",
        ),
        (
            "/api/audio/recitations/7/by_rub_el_hizb/1",
            "/content/api/v4/recitations/7/by_rub_el_hizb/1",
        ),
        (
            "/api/audio/recitations/7/by_ruku/1",
            "/content/api/v4/recitations/7/by_ruku/1",
        ),
        (
            "/api/audio/recitations/7/by_manzil/1",
            "/content/api/v4/recitations/7/by_manzil/1",
        ),
        (
            "/api/audio/chapter_reciters?language=en",
            "/content/api/v4/resources/chapter_reciters",
        ),
        (
            "/api/audio/chapter_recitations/7?language=en",
            "/content/api/v4/chapter_recitations/7",
        ),
        (
            "/api/audio/chapter_recitations/7/1?segments=true",
            "/content/api/v4/chapter_recitations/7/1",
        ),
        (
            "/api/audio/reciters/7/lookup?chapter_number=1&timestamp=1000",
            "/content/api/v4/audio/reciters/7/lookup",
        ),
        (
            "/api/audio/reciters/7/timestamp?chapter_number=1&verse_key=1:1",
            "/content/api/v4/audio/reciters/7/timestamp",
        ),
        (
            "/api/audio/quranic_audio/qaris?page=1&per_page=20",
            "/content/api/v4/audio/qaris",
        ),
        (
            "/api/audio/quranic_audio/qaris/7",
            "/content/api/v4/audio/qaris/7",
        ),
        (
            "/api/audio/quranic_audio/qaris/7/audio_files",
            "/content/api/v4/audio/qaris/7/audio_files",
        ),
        (
            "/api/audio/quranic_audio/qaris/7/related",
            "/content/api/v4/audio/qaris/7/related",
        ),
        (
            "/api/audio/quranic_audio/sections",
            "/content/api/v4/audio/sections",
        ),
        (
            "/api/audio/quranic_audio/surahs",
            "/content/api/v4/audio/surahs",
        ),
        (
            "/api/audio/quranic_audio/surahs/1",
            "/content/api/v4/audio/surahs/1",
        ),
        (
            "/api/search?q=mercy&size=10&page=1",
            "/search/api/v1/search",
        ),
    ];

    for (route, expected_upstream) in routes {
        let res = app
            .clone()
            .oneshot(Request::get(*route).body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK, "failed route: {route}");
        let body = json_body(res).await;
        assert!(
            body.get("request_id").is_some(),
            "missing request_id on {route}"
        );
        if !expected_upstream.is_empty() && *expected_upstream != "chapters" {
            assert_eq!(
                body["data"]["echo"]["path"], *expected_upstream,
                "upstream path mismatch on {route}"
            );
        }
    }

    let bad_hadith_limit = app
        .clone()
        .oneshot(
            Request::get("/api/quran/hadith/by_ayah/1:1?limit=10")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(bad_hadith_limit.status(), StatusCode::BAD_REQUEST);

    let bad_search_size = app
        .oneshot(
            Request::get("/api/search?q=mercy&size=100")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(bad_search_size.status(), StatusCode::BAD_REQUEST);
}
