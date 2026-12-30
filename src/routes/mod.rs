pub mod audio;
pub mod common;
pub mod health;
pub mod index;
pub mod quran;
pub mod search;

use axum::{ Router, routing::get };
use common::AppState;

pub fn build_router(state: AppState) -> Router {
    Router::new()
        .route("/", get(index::handler))
        .route("/api", get(index::handler))
        .route("/health", get(health::handler))
        .route("/api/health", get(health::handler))
        .route("/api/quran/chapters", get(quran::chapters::index::handler))
        .route("/api/quran/chapters/{id}", get(quran::chapters::by_id::handler))
        .route("/api/quran/chapters/{id}/info", get(quran::chapters::info::handler))
        .route(
            "/api/quran/verses/by_chapter/{chapter_number}",
            get(quran::verses::by_chapter::handler)
        )
        .route("/api/quran/verses/by_key/{verse_key}", get(quran::verses::by_key::handler))
        .route("/api/quran/verses/by_page/{page_number}", get(quran::verses::by_page::handler))
        .route("/api/quran/verses/by_juz/{juz_number}", get(quran::verses::by_juz::handler))
        .route("/api/quran/verses/by_hizb/{hizb_number}", get(quran::verses::by_hizb::handler))
        .route(
            "/api/quran/verses/by_rub_el_hizb/{rub_el_hizb_number}",
            get(quran::verses::by_rub_el_hizb::handler)
        )
        .route("/api/quran/verses/by_ruku/{ruku_number}", get(quran::verses::by_ruku::handler))
        .route(
            "/api/quran/verses/by_manzil/{manzil_number}",
            get(quran::verses::by_manzil::handler)
        )
        .route("/api/quran/verses/by_range", get(quran::verses::by_range::handler))
        .route("/api/quran/verses/random", get(quran::verses::random::handler))
        .route("/api/quran/verses/uthmani", get(quran::text::uthmani::handler))
        .route("/api/quran/verses/uthmani_simple", get(quran::text::uthmani_simple::handler))
        .route("/api/quran/verses/uthmani_tajweed", get(quran::text::uthmani_tajweed::handler))
        .route("/api/quran/verses/imlaei", get(quran::text::imlaei::handler))
        .route("/api/quran/verses/imlaei_simple", get(quran::text::imlaei_simple::handler))
        .route("/api/quran/verses/indopak", get(quran::text::indopak::handler))
        .route("/api/quran/verses/indopak_nastaleeq", get(quran::text::indopak_nastaleeq::handler))
        .route("/api/quran/verses/qpc_hafs", get(quran::text::qpc_hafs::handler))
        .route("/api/quran/verses/code_v1", get(quran::text::code_v1::handler))
        .route("/api/quran/verses/code_v2", get(quran::text::code_v2::handler))
        .route("/api/quran/verses/{verse_key}", get(quran::verses::by_key::handler))
        .route("/api/quran/juzs", get(quran::juzs::index::handler))
        .route("/api/quran/translations/{translation_id}", get(quran::translations::by_id::handler))
        .route("/api/quran/tafsirs/{tafsir_id}", get(quran::tafsirs::by_id::handler))
        .route("/api/quran/resources/translations", get(quran::resources::translations::handler))
        .route(
            "/api/quran/resources/translations/{translation_id}/info",
            get(quran::resources::translation_info::handler)
        )
        .route("/api/quran/resources/tafsirs", get(quran::resources::tafsirs::handler))
        .route(
            "/api/quran/resources/tafsirs/{tafsir_id}/info",
            get(quran::resources::tafsir_info::handler)
        )
        .route("/api/quran/resources/recitations", get(quran::resources::recitations::handler))
        .route(
            "/api/quran/resources/recitations/{recitation_id}/info",
            get(quran::resources::recitation_info::handler)
        )
        .route(
            "/api/quran/resources/recitation_styles",
            get(quran::resources::recitation_styles::handler)
        )
        .route(
            "/api/quran/resources/chapter_reciters",
            get(quran::resources::chapter_reciters::handler)
        )
        .route("/api/quran/resources/languages", get(quran::resources::languages::handler))
        .route("/api/quran/resources/chapter_infos", get(quran::resources::chapter_infos::handler))
        .route("/api/quran/resources/verse_media", get(quran::resources::verse_media::handler))
        .route(
            "/api/quran/related_verses/{verse_key}",
            get(quran::related_verses::by_ayah::handler)
        )
        .route("/api/quran/footnotes/{footnote_id}", get(quran::footnotes::by_id::handler))
        .route(
            "/api/quran/hadith/references/{verse_key}",
            get(quran::hadith::references_by_ayah::handler)
        )
        .route("/api/quran/hadith/by_ayah/{verse_key}", get(quran::hadith::by_ayah::handler))
        .route("/api/quran/hadith/count", get(quran::hadith::count::handler))
        .route("/api/quran/answers/by_ayah/{verse_key}", get(quran::answers::by_ayah::handler))
        .route("/api/quran/answers/count", get(quran::answers::count::handler))
        .route("/api/quran/answers/{question_id}", get(quran::answers::by_id::handler))
        .route("/api/quran/qiraat/readers", get(quran::qiraat::readers::handler))
        .route("/api/quran/qiraat/verses/{verse_key}", get(quran::qiraat::by_verse::handler))
        .route(
            "/api/quran/qiraat/chapters/{chapter_number}",
            get(quran::qiraat::by_chapter::handler)
        )
        .route("/api/quran/qiraat/junctures/{juncture_id}", get(quran::qiraat::juncture::handler))
        .route("/api/quran/quran_reflect/posts", get(quran::quran_reflect::posts::handler))
        .route(
            "/api/quran/quran_reflect/posts/{post_id}",
            get(quran::quran_reflect::post_by_id::handler)
        )
        .route("/api/audio/recitations", get(audio::recitations::index::handler))
        .route("/api/audio/recitations/{recitation_id}", get(audio::recitations::by_id::handler))
        .route(
            "/api/audio/recitations/{recitation_id}/info",
            get(audio::recitations::info::handler)
        )
        .route(
            "/api/audio/recitations/{recitation_id}/by_chapter/{chapter_number}",
            get(audio::recitations::by_chapter::handler)
        )
        .route(
            "/api/audio/recitations/{recitation_id}/by_ayah/{verse_key}",
            get(audio::recitations::by_ayah::handler)
        )
        .route(
            "/api/audio/recitations/{recitation_id}/by_juz/{juz_number}",
            get(audio::recitations::by_juz::handler)
        )
        .route(
            "/api/audio/recitations/{recitation_id}/by_page/{page_number}",
            get(audio::recitations::by_page::handler)
        )
        .route(
            "/api/audio/recitations/{recitation_id}/by_hizb/{hizb_number}",
            get(audio::recitations::by_hizb::handler)
        )
        .route(
            "/api/audio/recitations/{recitation_id}/by_rub_el_hizb/{rub_el_hizb_number}",
            get(audio::recitations::by_rub_el_hizb::handler)
        )
        .route(
            "/api/audio/recitations/{recitation_id}/by_ruku/{ruku_number}",
            get(audio::recitations::by_ruku::handler)
        )
        .route(
            "/api/audio/recitations/{recitation_id}/by_manzil/{manzil_number}",
            get(audio::recitations::by_manzil::handler)
        )
        .route("/api/audio/chapter_reciters", get(audio::chapter_reciters::index::handler))
        .route(
            "/api/audio/chapter_recitations/{reciter_id}",
            get(audio::chapter_reciters::audio_files::handler)
        )
        .route(
            "/api/audio/chapter_recitations/{reciter_id}/{chapter_number}",
            get(audio::chapter_reciters::chapter_audio::handler)
        )
        .route("/api/audio/reciters/{reciter_id}/lookup", get(audio::timestamps::lookup::handler))
        .route("/api/audio/reciters/{reciter_id}/timestamp", get(audio::timestamps::range::handler))
        .route("/api/audio/quranic_audio/qaris", get(audio::quranic_audio::qaris::handler))
        .route(
            "/api/audio/quranic_audio/qaris/{id}",
            get(audio::quranic_audio::qari_by_id::handler)
        )
        .route(
            "/api/audio/quranic_audio/qaris/{id}/audio_files",
            get(audio::quranic_audio::qari_audio_files::handler)
        )
        .route(
            "/api/audio/quranic_audio/qaris/{id}/related",
            get(audio::quranic_audio::related_qaris::handler)
        )
        .route("/api/audio/quranic_audio/sections", get(audio::quranic_audio::sections::handler))
        .route("/api/audio/quranic_audio/surahs", get(audio::quranic_audio::surahs::handler))
        .route(
            "/api/audio/quranic_audio/surahs/{id}",
            get(audio::quranic_audio::surah_by_id::handler)
        )
        .route("/api/search", get(search::index::handler))
        .with_state(state)
}
