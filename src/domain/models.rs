use serde::{ Deserialize, Serialize };
use serde_json::{ Map, Value };

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Chapter {
    pub id: u32,
    pub revelation_place: Option<String>,
    pub revelation_order: Option<u32>,
    pub bismillah_pre: Option<bool>,
    pub name_simple: String,
    pub name_complex: Option<String>,
    pub name_arabic: String,
    pub verses_count: u32,
    pub pages: Option<Vec<u32>>,
    pub translated_name: Option<TranslatedName>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ChapterInfo {
    pub id: Option<u32>,
    pub chapter_id: Option<u32>,
    pub text: Option<String>,
    pub short_text: Option<String>,
    pub language_name: Option<String>,
    pub source: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TranslatedName {
    pub language_name: Option<String>,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Verse {
    pub id: u32,
    pub verse_key: String,
    #[serde(default)]
    pub chapter_id: Option<u32>,
    pub verse_number: u32,
    pub juz_number: Option<u32>,
    pub hizb_number: Option<u32>,
    pub rub_el_hizb_number: Option<u32>,
    pub ruku_number: Option<u32>,
    pub manzil_number: Option<u32>,
    pub sajdah_number: Option<u32>,
    pub page_number: Option<u32>,
    pub text_uthmani: Option<String>,
    pub text_uthmani_simple: Option<String>,
    pub text_uthmani_tajweed: Option<String>,
    pub text_imlaei: Option<String>,
    pub text_imlaei_simple: Option<String>,
    pub text_indopak: Option<String>,
    pub text_indopak_nastaleeq: Option<String>,
    pub text_qpc_hafs: Option<String>,
    pub code_v1: Option<String>,
    pub code_v2: Option<String>,
    #[serde(default)]
    pub words: Option<Vec<Word>>,
    #[serde(default)]
    pub translations: Option<Vec<Translation>>,
    #[serde(default)]
    pub tafsirs: Option<Vec<Tafsir>>,
    pub audio: Option<Value>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Word {
    pub id: Option<u32>,
    pub position: Option<u32>,
    pub audio_url: Option<String>,
    pub char_type_name: Option<String>,
    pub code_v1: Option<String>,
    pub code_v2: Option<String>,
    pub page_number: Option<u32>,
    pub line_number: Option<u32>,
    pub text: Option<String>,
    pub text_uthmani: Option<String>,
    pub text_imlaei: Option<String>,
    pub text_indopak: Option<String>,
    pub translation: Option<WordText>,
    pub transliteration: Option<WordText>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WordText {
    pub text: Option<String>,
    pub language_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Translation {
    pub id: Option<u32>,
    pub resource_id: Option<u32>,
    pub text: String,
    pub language_name: Option<String>,
    pub name: Option<String>,
    pub resource_name: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Tafsir {
    pub id: Option<u32>,
    pub resource_id: Option<u32>,
    pub text: Option<String>,
    pub language_name: Option<String>,
    pub resource_name: Option<String>,
    pub verse_id: Option<u32>,
    pub verse_key: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Juz {
    pub id: u32,
    pub juz_number: u32,
    pub verse_mapping: Option<Map<String, Value>>,
    pub first_verse_id: Option<u32>,
    pub last_verse_id: Option<u32>,
    pub verses_count: Option<u32>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Language {
    pub id: u32,
    pub name: String,
    pub iso_code: String,
    pub native_name: Option<String>,
    pub direction: Option<String>,
    pub translations_count: Option<u32>,
    pub translated_name: Option<TranslatedName>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Footnote {
    pub id: Option<u32>,
    pub text: Option<String>,
    pub language_name: Option<String>,
    pub language_id: Option<u32>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Page<T> {
    pub data: Vec<T>,
    pub pagination: Option<Pagination>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Pagination {
    pub per_page: Option<u32>,
    pub current_page: Option<u32>,
    pub next_page: Option<u32>,
    pub total_pages: Option<u32>,
    pub total_records: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginatedVerses {
    pub verses: Vec<Verse>,
    pub pagination: Option<Pagination>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}
