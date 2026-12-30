use crate::core::error::ApiError;
use redis::{Script, aio::ConnectionManager};

#[derive(Clone)]
pub struct RateLimiter {
    connection: ConnectionManager,
    max_requests: u64,
    window_seconds: u64,
}

impl RateLimiter {
    pub async fn new(
        redis_url: &str,
        max_requests: u64,
        window_seconds: u64,
    ) -> Result<Self, ApiError> {
        let client = redis::Client::open(redis_url).map_err(|_| ApiError::Unavailable)?;
        let connection = ConnectionManager::new(client)
            .await
            .map_err(|_| ApiError::Unavailable)?;
        Ok(Self {
            connection,
            max_requests: max_requests.max(1),
            window_seconds: window_seconds.max(1),
        })
    }

    pub async fn check(&self, identity: &str) -> Result<(), ApiError> {
        const SCRIPT: &str = r#"
            local count = redis.call('INCR', KEYS[1])
            if count == 1 then redis.call('EXPIRE', KEYS[1], ARGV[1]) end
            return count
        "#;
        let bucket = (unix_seconds() / (self.window_seconds as u128)) as u64;
        let key = format!("quran-api:v1:ratelimit:{identity}:{bucket}");
        let mut connection = self.connection.clone();
        let count: u64 = Script::new(SCRIPT)
            .key(key)
            .arg(self.window_seconds)
            .invoke_async(&mut connection)
            .await
            .map_err(|_| ApiError::Unavailable)?;
        if count > self.max_requests {
            return Err(ApiError::RateLimited);
        }
        Ok(())
    }
}

fn unix_seconds() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as u128
}
