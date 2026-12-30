use crate::{
    core::error::ApiError,
    infrastructure::{
        memory_cache::MemoryCache,
        singleflight::{FlightRole, SingleFlight},
    },
};
use redis::{AsyncCommands, aio::ConnectionManager};
use serde::{Serialize, de::DeserializeOwned};
use std::{future::Future, sync::Arc, time::Duration};
use tracing::warn;

#[derive(Clone)]
pub struct RedisCache {
    connection: ConnectionManager,
    ttl: Duration,
}

impl RedisCache {
    pub async fn new(redis_url: &str, ttl_seconds: u64) -> Result<Self, ApiError> {
        let client = redis::Client::open(redis_url).map_err(|_| ApiError::Unavailable)?;
        let connection = ConnectionManager::new(client)
            .await
            .map_err(|_| ApiError::Unavailable)?;
        Ok(Self {
            connection,
            ttl: Duration::from_secs(ttl_seconds.max(1)),
        })
    }

    pub async fn get_raw(&self, key: &str) -> Result<Option<String>, ApiError> {
        let mut connection = self.connection.clone();
        connection.get(key).await.map_err(|error| {
            warn!(error = %error, "redis cache read failed");
            ApiError::Unavailable
        })
    }

    pub async fn set_raw(&self, key: &str, value: &str, ttl: Duration) -> Result<(), ApiError> {
        let mut connection = self.connection.clone();
        let secs = ttl.as_secs().max(1);
        connection
            .set_ex::<_, _, ()>(key, value, secs)
            .await
            .map_err(|error| {
                warn!(error = %error, "redis cache write failed");
                ApiError::Unavailable
            })
    }

    pub async fn delete(&self, key: &str) -> Result<(), ApiError> {
        let mut connection = self.connection.clone();
        connection.del::<_, ()>(key).await.map_err(|error| {
            warn!(error = %error, "redis cache delete failed");
            ApiError::Unavailable
        })
    }

    pub async fn get<T: DeserializeOwned>(&self, key: &str) -> Result<Option<T>, ApiError> {
        let value = self.get_raw(key).await?;
        value
            .map(|json| serde_json::from_str(&json).map_err(|_| ApiError::Internal))
            .transpose()
    }

    pub async fn set<T: Serialize>(&self, key: &str, value: &T) -> Result<(), ApiError> {
        let json = serde_json::to_string(value).map_err(|_| ApiError::Internal)?;
        self.set_raw(key, &json, self.ttl).await
    }

    pub fn key(namespace: &str, resource: &str) -> String {
        format!("quran-api:v1:{namespace}:{resource}")
    }
}

#[derive(Clone)]
pub struct TieredCache {
    l1: Arc<MemoryCache>,
    l2: Option<RedisCache>,
    singleflight: Arc<SingleFlight>,
}

impl TieredCache {
    pub fn new(max_entries: usize, redis: Option<RedisCache>) -> Self {
        Self {
            l1: Arc::new(MemoryCache::new(max_entries)),
            l2: redis,
            singleflight: Arc::new(SingleFlight::new()),
        }
    }

    pub async fn get_raw(&self, key: &str) -> Option<String> {
        if let Some(value) = self.l1.get(key).await {
            return Some(value);
        }
        if let Some(redis) = &self.l2
            && let Ok(Some(value)) = redis.get_raw(key).await
        {
            self.l1
                .set(key.to_owned(), value.clone(), Duration::from_secs(60))
                .await;
            return Some(value);
        }
        None
    }

    pub async fn set_raw(&self, key: &str, value: &str, ttl: Duration) {
        if ttl.is_zero() {
            return;
        }
        self.l1.set(key.to_owned(), value.to_owned(), ttl).await;
        if let Some(redis) = &self.l2 {
            let _ = redis.set_raw(key, value, ttl).await;
        }
    }

    pub async fn invalidate(&self, key: &str) {
        self.l1.remove(key).await;
        if let Some(redis) = &self.l2 {
            let _ = redis.delete(key).await;
        }
    }

    pub async fn get_or_load<T, F, Fut>(
        &self,
        key: &str,
        ttl: Duration,
        loader: F,
    ) -> Result<T, ApiError>
    where
        T: Serialize + DeserializeOwned,
        F: FnOnce() -> Fut,
        Fut: Future<Output = Result<T, ApiError>>,
    {
        if let Some(raw) = self.get_raw(key).await
            && let Ok(value) = serde_json::from_str::<T>(&raw)
        {
            return Ok(value);
        }

        let role = self.singleflight.enter(key).await;
        match role {
            FlightRole::Follower(notify) => {
                notify.notified().await;
                if let Some(raw) = self.get_raw(key).await
                    && let Ok(value) = serde_json::from_str::<T>(&raw)
                {
                    return Ok(value);
                }
                let value = loader().await?;
                if let Ok(raw) = serde_json::to_string(&value) {
                    self.set_raw(key, &raw, ttl).await;
                }
                Ok(value)
            }
            FlightRole::Leader(_guard) => {
                if let Some(raw) = self.get_raw(key).await
                    && let Ok(value) = serde_json::from_str::<T>(&raw)
                {
                    return Ok(value);
                }
                let value = loader().await?;
                if let Ok(raw) = serde_json::to_string(&value) {
                    self.set_raw(key, &raw, ttl).await;
                }
                Ok(value)
            }
        }
    }
}
