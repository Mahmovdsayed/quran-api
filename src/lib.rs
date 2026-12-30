pub mod application;
pub mod core;
pub mod domain;
pub mod infrastructure;
pub mod providers;
pub mod routes;

pub use application::quran_service::QuranService;
pub use core::{ config::Config, error::ApiError };
pub use domain::{
    audio::{
        AyahAudioFile,
        AyahTimingSegment,
        ChapterAudioFile,
        ChapterReciter,
        ChapterTimingSegment,
        ChapterVerseTimestamp,
        QuranicAudioQari,
        Recitation,
    },
    models::{
        Chapter,
        ChapterInfo,
        Footnote,
        Juz,
        Language,
        PaginatedVerses,
        Tafsir,
        Translation,
        Verse,
        Word,
    },
    scopes::OAuthScope,
};
pub use routes::{ build_router, common::AppState };
