use async_trait::async_trait;
use serde::Deserialize;
use serde_json::Value;
use std::time::Duration;

use crate::{
    core::{
        config::Config,
        error::ApiError,
        request::{QueryParams, build_query_string},
    },
    domain::{
        models::{Chapter, Verse},
        scopes::OAuthScope,
    },
    infrastructure::cache::{RedisCache, TieredCache},
    providers::{
        QuranProvider,
        quran_foundation::client::{QuranFoundationClient, UpstreamTarget},
    },
};

#[derive(Deserialize)]
struct ChaptersEnvelope {
    chapters: Vec<Chapter>,
}

#[derive(Deserialize)]
struct VerseEnvelope {
    verse: Verse,
}

#[derive(Clone, Copy)]
pub enum CacheProfile {
    Default,
    Metadata,
    Audio,
    Search,
    None,
}

pub struct QuranFoundationProvider {
    client: QuranFoundationClient,
    cache: TieredCache,
    default_ttl: Duration,
    metadata_ttl: Duration,
    audio_ttl: Duration,
    search_ttl: Duration,
}

impl QuranFoundationProvider {
    pub fn new(config: Config) -> Result<Self, ApiError> {
        let client = QuranFoundationClient::new(&config)?;
        let cache = TieredCache::new(config.l1_cache_max_entries, None);
        Ok(Self {
            client,
            cache,
            default_ttl: Duration::from_secs(config.cache_ttl_seconds),
            metadata_ttl: Duration::from_secs(config.cache_metadata_ttl_seconds),
            audio_ttl: Duration::from_secs(config.cache_audio_ttl_seconds),
            search_ttl: Duration::from_secs(config.cache_search_ttl_seconds),
        })
    }

    pub async fn with_redis(config: Config) -> Result<Self, ApiError> {
        let client = QuranFoundationClient::new(&config)?;
        let redis = match config.redis_url.as_deref() {
            Some(url) if !url.is_empty() => {
                RedisCache::new(url, config.cache_ttl_seconds).await.ok()
            }
            _ => None,
        };
        let cache = TieredCache::new(config.l1_cache_max_entries, redis);
        Ok(Self {
            client,
            cache,
            default_ttl: Duration::from_secs(config.cache_ttl_seconds),
            metadata_ttl: Duration::from_secs(config.cache_metadata_ttl_seconds),
            audio_ttl: Duration::from_secs(config.cache_audio_ttl_seconds),
            search_ttl: Duration::from_secs(config.cache_search_ttl_seconds),
        })
    }

    fn ttl_for(&self, profile: CacheProfile) -> Duration {
        match profile {
            CacheProfile::Default => self.default_ttl,
            CacheProfile::Metadata => self.metadata_ttl,
            CacheProfile::Audio => self.audio_ttl,
            CacheProfile::Search => self.search_ttl,
            CacheProfile::None => Duration::ZERO,
        }
    }

    pub async fn get_content(
        &self,
        path: &str,
        query: &QueryParams,
        scope: OAuthScope,
        profile: CacheProfile,
    ) -> Result<Value, ApiError> {
        self.fetch_cached(
            UpstreamTarget::Content,
            "content",
            path,
            query,
            scope,
            profile,
        )
        .await
    }

    pub async fn get_search(&self, path: &str, query: &QueryParams) -> Result<Value, ApiError> {
        self.fetch_cached(
            UpstreamTarget::Search,
            "search",
            path,
            query,
            OAuthScope::Search,
            CacheProfile::Search,
        )
        .await
    }

    pub async fn get_reflect(&self, path: &str, query: &QueryParams) -> Result<Value, ApiError> {
        self.fetch_cached(
            UpstreamTarget::QuranReflect,
            "reflect",
            path,
            query,
            OAuthScope::QuranReflectRead,
            CacheProfile::Default,
        )
        .await
    }

    async fn fetch_cached(
        &self,
        target: UpstreamTarget,
        namespace: &str,
        path: &str,
        query: &QueryParams,
        scope: OAuthScope,
        profile: CacheProfile,
    ) -> Result<Value, ApiError> {
        let ttl = self.ttl_for(profile);
        if ttl.is_zero() {
            return self.client.get_value(target, path, query, scope).await;
        }
        let resource_key = format!(
            "{}{}",
            path.trim_start_matches('/'),
            build_query_string(query)
        );
        let cache_key = RedisCache::key(namespace, &resource_key);
        self.cache
            .get_or_load(&cache_key, ttl, || {
                self.client.get_value(target, path, query, scope)
            })
            .await
    }

    pub fn client(&self) -> &QuranFoundationClient {
        &self.client
    }

    pub fn cache(&self) -> &TieredCache {
        &self.cache
    }
}

#[async_trait]
impl QuranProvider for QuranFoundationProvider {
    async fn chapters(&self, language: Option<&str>) -> Result<Vec<Chapter>, ApiError> {
        let mut query = QueryParams::new();
        if let Some(language) = language {
            query.insert("language".to_owned(), language.to_owned());
        }
        let value = self
            .get_content(
                "chapters",
                &query,
                OAuthScope::ContentQuranRead,
                CacheProfile::Metadata,
            )
            .await?;
        let envelope: ChaptersEnvelope =
            serde_json::from_value(value).map_err(|_| ApiError::UpstreamDecode)?;
        Ok(envelope.chapters)
    }

    async fn verse(&self, verse_key: &str) -> Result<Verse, ApiError> {
        let path = format!("verses/by_key/{}", urlencoding::encode(verse_key));
        let query = QueryParams::new();
        let value = self
            .get_content(
                &path,
                &query,
                OAuthScope::ContentQuranRead,
                CacheProfile::Default,
            )
            .await?;
        let envelope: VerseEnvelope =
            serde_json::from_value(value).map_err(|_| ApiError::UpstreamDecode)?;
        Ok(envelope.verse)
    }
}
