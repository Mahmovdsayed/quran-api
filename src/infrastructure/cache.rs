use crate::{
    core::error::ApiError,
    infrastructure::{
        memory_cache::MemoryCache,
        redis_client::{RedisStatus, SharedRedis},
        singleflight::{FlightRole, SingleFlight},
    },
};
use redis::AsyncCommands;
use serde::{Serialize, de::DeserializeOwned};
use std::{future::Future, sync::Arc, time::Duration};
use tracing::warn;

#[derive(Clone)]
pub struct RedisCache {
    redis: SharedRedis,
    ttl: Duration,
}

impl RedisCache {
    pub fn from_shared(redis: SharedRedis, ttl_seconds: u64) -> Self {
        Self {
            redis,
            ttl: Duration::from_secs(ttl_seconds.max(1)),
        }
    }

    pub async fn new(redis_url: &str, ttl_seconds: u64) -> Result<Self, ApiError> {
        let shared = SharedRedis::connect_optional(
            Some(redis_url),
            Duration::from_millis(1500),
            Duration::from_millis(800),
            30,
        )
        .await;
        if shared.status() == RedisStatus::Disabled {
            return Err(ApiError::Unavailable);
        }
        Ok(Self::from_shared(shared, ttl_seconds))
    }

    pub fn status(&self) -> RedisStatus {
        self.redis.status()
    }

    pub async fn get_raw(&self, key: &str) -> Result<Option<String>, ApiError> {
        let Some(mut connection) = self.redis.connection_if_healthy() else {
            return Ok(None);
        };
        let timeout = self.redis.operation_timeout();
        match tokio::time::timeout(timeout, connection.get::<_, Option<String>>(key)).await {
            Ok(Ok(value)) => {
                self.redis.record_success();
                Ok(value)
            }
            Ok(Err(error)) => {
                warn!(error = %error, "redis cache read failed");
                self.redis.record_failure("get");
                Ok(None)
            }
            Err(_) => {
                warn!(
                    timeout_ms = timeout.as_millis() as u64,
                    "redis cache read timed out"
                );
                self.redis.record_failure("get_timeout");
                Ok(None)
            }
        }
    }

    pub async fn set_raw(&self, key: &str, value: &str, ttl: Duration) -> Result<(), ApiError> {
        let Some(mut connection) = self.redis.connection_if_healthy() else {
            return Ok(());
        };
        let timeout = self.redis.operation_timeout();
        let secs = ttl.as_secs().max(1);
        match tokio::time::timeout(timeout, connection.set_ex::<_, _, ()>(key, value, secs)).await {
            Ok(Ok(())) => {
                self.redis.record_success();
                Ok(())
            }
            Ok(Err(error)) => {
                warn!(error = %error, "redis cache write failed");
                self.redis.record_failure("set");
                Ok(())
            }
            Err(_) => {
                warn!(
                    timeout_ms = timeout.as_millis() as u64,
                    "redis cache write timed out"
                );
                self.redis.record_failure("set_timeout");
                Ok(())
            }
        }
    }

    pub async fn delete(&self, key: &str) -> Result<(), ApiError> {
        let Some(mut connection) = self.redis.connection_if_healthy() else {
            return Ok(());
        };
        let timeout = self.redis.operation_timeout();
        match tokio::time::timeout(timeout, connection.del::<_, ()>(key)).await {
            Ok(Ok(())) => {
                self.redis.record_success();
                Ok(())
            }
            Ok(Err(error)) => {
                warn!(error = %error, "redis cache delete failed");
                self.redis.record_failure("del");
                Ok(())
            }
            Err(_) => {
                warn!(
                    timeout_ms = timeout.as_millis() as u64,
                    "redis cache delete timed out"
                );
                self.redis.record_failure("del_timeout");
                Ok(())
            }
        }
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

    pub fn redis_status(&self) -> RedisStatus {
        match &self.l2 {
            Some(cache) => cache.status(),
            None => RedisStatus::Disabled,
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
                let _ = tokio::time::timeout(Duration::from_secs(20), notify.notified()).await;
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
