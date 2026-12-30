use quran_api::{
    core::config::Config,
    providers::{QuranProvider, quran_foundation::adapter::QuranFoundationProvider},
};

#[tokio::test]
#[ignore]
async fn live_chapters_and_verse_check() {
    let config = Config::from_env().expect("live credentials must be set");
    let provider = QuranFoundationProvider::new(config).expect("provider init");
    let chapters = provider
        .chapters(Some("en"))
        .await
        .expect("chapters response");
    assert!(!chapters.is_empty());
    let verse = provider.verse("1:1").await.expect("verse response");
    assert_eq!(verse.verse_key, "1:1");
}
