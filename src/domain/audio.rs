use serde::{ Deserialize, Serialize };
use serde_json::{ Map, Value };

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ChapterTimingSegment {
    pub word_index: Option<u32>,
    pub start_ms: Option<u64>,
    pub end_ms: Option<u64>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ChapterVerseTimestamp {
    pub verse_key: String,
    pub timestamp_from: Option<u64>,
    pub timestamp_to: Option<u64>,
    pub duration: Option<u64>,
    #[serde(default)]
    pub segments: Option<Vec<Value>>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ChapterAudioFile {
    pub id: Option<u32>,
    pub chapter_id: Option<u32>,
    pub file_size: Option<f64>,
    pub format: Option<String>,
    pub audio_url: Option<String>,
    #[serde(default)]
    pub timestamps: Option<Vec<ChapterVerseTimestamp>>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AyahTimingSegment {
    pub position: Option<u32>,
    pub start_ms: Option<u64>,
    pub end_ms: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AyahAudioFile {
    pub verse_key: Option<String>,
    pub url: Option<String>,
    pub format: Option<String>,
    pub duration: Option<u64>,
    #[serde(default)]
    pub segments: Option<Vec<Vec<Value>>>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ChapterReciter {
    pub id: u32,
    pub name: String,
    pub arabic_name: Option<String>,
    pub relative_path: Option<String>,
    pub files_size: Option<f64>,
    pub format: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Recitation {
    pub id: u32,
    pub reciter_name: Option<String>,
    pub style: Option<String>,
    pub translated_name: Option<Value>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QuranicAudioQari {
    pub id: u32,
    pub name: Option<String>,
    pub arabic_name: Option<String>,
    pub relative_path: Option<String>,
    pub file_formats: Option<String>,
    pub section_id: Option<u32>,
    pub home: Option<bool>,
    pub description: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}
