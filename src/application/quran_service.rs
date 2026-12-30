use crate::{ core::error::ApiError, domain::models::{ Chapter, Verse }, providers::QuranProvider };

pub struct QuranService<P: QuranProvider> {
    provider: P,
}

impl<P: QuranProvider> QuranService<P> {
    pub fn new(provider: P) -> Self {
        Self { provider }
    }

    pub async fn chapters(&self, language: Option<&str>) -> Result<Vec<Chapter>, ApiError> {
        self.provider.chapters(language).await
    }

    pub async fn verse(&self, verse_key: &str) -> Result<Verse, ApiError> {
        validate_verse_key(verse_key)?;
        self.provider.verse(verse_key).await
    }
}

pub fn validate_verse_key(key: &str) -> Result<(), ApiError> {
    let mut parts = key.split(':');
    let chapter = parts.next().and_then(|v| v.parse::<u32>().ok());
    let verse = parts.next().and_then(|v| v.parse::<u32>().ok());
    if parts.next().is_some() || chapter.unwrap_or(0) == 0 || verse.unwrap_or(0) == 0 {
        return Err(
            ApiError::BadRequest(
                "verse_key must use the format chapter:verse (for example 1:1)".into()
            )
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validates_verse_keys() {
        assert!(validate_verse_key("1:1").is_ok());
        assert!(validate_verse_key("114:6").is_ok());
        assert!(validate_verse_key("0:1").is_err());
        assert!(validate_verse_key("1:x").is_err());
        assert!(validate_verse_key("1:1:2").is_err());
    }
}
