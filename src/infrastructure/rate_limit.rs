use crate::{
    core::error::ApiError,
    infrastructure::redis_client::{RedisStatus, SharedRedis},
};
use redis::Script;
use std::time::Duration;
use tracing::warn;

#[derive(Clone)]
pub struct RateLimiter {
    redis: SharedRedis,
    max_requests: u64,
    window_seconds: u64,
}

impl RateLimiter {
    pub fn from_shared(redis: SharedRedis, max_requests: u64, window_seconds: u64) -> Self {
        Self {
            redis,
            max_requests: max_requests.max(1),
            window_seconds: window_seconds.max(1),
        }
    }

    pub async fn new(
        redis_url: &str,
        max_requests: u64,
        window_seconds: u64,
    ) -> Result<Self, ApiError> {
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
        Ok(Self::from_shared(shared, max_requests, window_seconds))
    }

    pub async fn check(&self, identity: &str) -> Result<(), ApiError> {
        const SCRIPT: &str = r#"
            local count = redis.call('INCR', KEYS[1])
            if count == 1 then redis.call('EXPIRE', KEYS[1], ARGV[1]) end
            return count
        "#;
        let Some(mut connection) = self.redis.connection_if_healthy() else {
            return Ok(());
        };
        let bucket = (unix_seconds() / (self.window_seconds as u128)) as u64;
        let key = format!("quran-api:v1:ratelimit:{identity}:{bucket}");
        let timeout = self.redis.operation_timeout();
        let script = Script::new(SCRIPT);
        let mut prepared = script.key(key);
        let invocation = prepared.arg(self.window_seconds);

        match tokio::time::timeout(timeout, invocation.invoke_async::<u64>(&mut connection)).await {
            Ok(Ok(count)) => {
                self.redis.record_success();
                if count > self.max_requests {
                    return Err(ApiError::RateLimited);
                }
                Ok(())
            }
            Ok(Err(error)) => {
                warn!(error = %error, "redis rate limit check failed; bypassing rate limit");
                self.redis.record_failure("ratelimit");
                Ok(())
            }
            Err(_) => {
                warn!(
                    timeout_ms = timeout.as_millis() as u64,
                    "redis rate limit check timed out; bypassing rate limit"
                );
                self.redis.record_failure("ratelimit_timeout");
                Ok(())
            }
        }
    }
}

fn unix_seconds() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as u128
}
