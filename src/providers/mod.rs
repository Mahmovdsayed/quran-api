pub mod quran_foundation;

use crate::{
    core::error::ApiError,
    domain::models::{Chapter, Verse},
};
use async_trait::async_trait;

#[async_trait]
pub trait QuranProvider: Send + Sync {
    async fn chapters(&self, language: Option<&str>) -> Result<Vec<Chapter>, ApiError>;
    async fn verse(&self, verse_key: &str) -> Result<Verse, ApiError>;
}
