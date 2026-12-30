use quran_api::{ Chapter, Verse };
use serde_json::Map;

#[test]
fn domain_models_are_typed_and_serializable() {
    let chapter = Chapter {
        id: 1,
        revelation_place: Some("makkah".into()),
        revelation_order: Some(5),
        bismillah_pre: Some(false),
        name_simple: "Al-Fatihah".into(),
        name_complex: None,
        name_arabic: "الفاتحة".into(),
        verses_count: 7,
        pages: Some(vec![1]),
        translated_name: None,
        extra: Map::new(),
    };
    assert_eq!(serde_json::to_value(chapter).unwrap()["id"], 1);

    let verse = Verse {
        id: 1,
        verse_key: "1:1".into(),
        chapter_id: Some(1),
        verse_number: 1,
        juz_number: Some(1),
        hizb_number: Some(1),
        rub_el_hizb_number: Some(1),
        ruku_number: Some(1),
        manzil_number: Some(1),
        sajdah_number: None,
        page_number: Some(1),
        text_uthmani: Some("بِسْمِ اللَّهِ".into()),
        text_uthmani_simple: None,
        text_uthmani_tajweed: None,
        text_imlaei: None,
        text_imlaei_simple: None,
        text_indopak: None,
        text_indopak_nastaleeq: None,
        text_qpc_hafs: None,
        code_v1: None,
        code_v2: None,
        words: None,
        translations: Some(vec![]),
        tafsirs: None,
        audio: None,
        extra: Map::new(),
    };
    assert_eq!(verse.verse_key, "1:1");
}
