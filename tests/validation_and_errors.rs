use http::StatusCode;
use quran_api::{
    core::{
        error::ApiError,
        request::{
            QueryParams, build_query_string, filter_query, validate_chapter_number,
            validate_hizb_number, validate_juz_number, validate_language, validate_manzil_number,
            validate_page_number, validate_pagination, validate_rub_el_hizb_number,
            validate_ruku_number, validate_verse_key,
        },
    },
    domain::scopes::OAuthScope,
};

#[test]
fn validates_division_bounds() {
    assert!(validate_chapter_number(1).is_ok());
    assert!(validate_chapter_number(114).is_ok());
    assert!(validate_chapter_number(0).is_err());
    assert!(validate_chapter_number(115).is_err());

    assert!(validate_page_number(1).is_ok());
    assert!(validate_page_number(604).is_ok());
    assert!(validate_page_number(605).is_err());

    assert!(validate_juz_number(1).is_ok());
    assert!(validate_juz_number(30).is_ok());
    assert!(validate_juz_number(31).is_err());

    assert!(validate_hizb_number(1).is_ok());
    assert!(validate_hizb_number(60).is_ok());
    assert!(validate_hizb_number(61).is_err());

    assert!(validate_rub_el_hizb_number(240).is_ok());
    assert!(validate_rub_el_hizb_number(241).is_err());

    assert!(validate_ruku_number(558).is_ok());
    assert!(validate_ruku_number(559).is_err());

    assert!(validate_manzil_number(7).is_ok());
    assert!(validate_manzil_number(8).is_err());
}

#[test]
fn validates_verse_keys() {
    assert!(validate_verse_key("1:1").is_ok());
    assert!(validate_verse_key("114:6").is_ok());
    assert!(validate_verse_key("0:1").is_err());
    assert!(validate_verse_key("115:1").is_err());
    assert!(validate_verse_key("1:0").is_err());
    assert!(validate_verse_key("1:1:2").is_err());
}

#[test]
fn builds_and_filters_query_strings() {
    let mut params = QueryParams::new();
    params.insert("language".into(), "en".into());
    params.insert("words".into(), "true".into());
    params.insert("ignored".into(), "secret".into());

    let filtered = filter_query(&params, &["language", "words"]);
    assert_eq!(filtered.len(), 2);
    assert!(!filtered.contains_key("ignored"));
    assert_eq!(build_query_string(&filtered), "?language=en&words=true");
}

#[test]
fn validates_pagination_and_language() {
    let mut params = QueryParams::new();
    params.insert("page".into(), "2".into());
    params.insert("per_page".into(), "50".into());
    params.insert("language".into(), "en".into());
    assert!(validate_pagination(&params, 50).is_ok());
    assert!(validate_language(&params).is_ok());

    params.insert("per_page".into(), "51".into());
    assert!(validate_pagination(&params, 50).is_err());

    params.insert("language".into(), "en;drop".into());
    assert!(validate_language(&params).is_err());
}

#[test]
fn maps_errors_to_http_statuses_and_codes() {
    assert_eq!(
        ApiError::BadRequest("x".into()).status_code(),
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        ApiError::NotFound("x".into()).status_code(),
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        ApiError::Unauthorized.status_code(),
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        ApiError::Forbidden("x".into()).status_code(),
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        ApiError::Forbidden("x".into()).public_code(),
        "INSUFFICIENT_SCOPE"
    );
    assert_eq!(
        ApiError::RateLimited.status_code(),
        StatusCode::TOO_MANY_REQUESTS
    );
    assert_eq!(
        ApiError::Unavailable.status_code(),
        StatusCode::SERVICE_UNAVAILABLE
    );
    assert_eq!(ApiError::Upstream.status_code(), StatusCode::BAD_GATEWAY);
    assert_eq!(
        ApiError::UpstreamDecode.status_code(),
        StatusCode::BAD_GATEWAY
    );
}

#[test]
fn resolves_granular_and_legacy_oauth_scopes() {
    assert_eq!(
        OAuthScope::ContentQuranRead.as_str(false),
        "content.quran.read"
    );
    assert_eq!(
        OAuthScope::ContentAudioRead.as_str(false),
        "content.audio.read"
    );
    assert_eq!(
        OAuthScope::ContentTranslationsRead.as_str(false),
        "content.translations.read"
    );
    assert_eq!(
        OAuthScope::ContentTafsirsRead.as_str(false),
        "content.tafsirs.read"
    );
    assert_eq!(OAuthScope::ContentQuranRead.as_str(true), "content");
    assert_eq!(OAuthScope::QiraatRead.as_str(true), "qiraat.read");
    assert_eq!(OAuthScope::QiraatRead.as_str(false), "qiraat.read");
    assert_eq!(
        OAuthScope::QuranReflectRead.as_str(false),
        "quran_reflect.read"
    );
    assert_eq!(OAuthScope::Search.as_str(false), "search");
}
