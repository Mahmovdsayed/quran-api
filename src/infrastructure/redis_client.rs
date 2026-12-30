use redis::aio::{ConnectionManager, ConnectionManagerConfig};
use std::{
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tracing::{info, warn};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RedisStatus {
    Disabled,
    Connected,
    Degraded,
}

impl RedisStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Disabled => "disabled",
            Self::Connected => "connected",
            Self::Degraded => "degraded",
        }
    }
}

#[derive(Clone)]
pub struct SharedRedis {
    inner: Arc<SharedRedisInner>,
}

struct SharedRedisInner {
    connection: Option<ConnectionManager>,
    operation_timeout: Duration,
    cooldown_seconds: u64,
    disabled_until_unix: AtomicU64,
    configured: bool,
}

impl SharedRedis {
    pub fn disabled() -> Self {
        Self {
            inner: Arc::new(SharedRedisInner {
                connection: None,
                operation_timeout: Duration::from_millis(800),
                cooldown_seconds: 30,
                disabled_until_unix: AtomicU64::new(0),
                configured: false,
            }),
        }
    }

    pub async fn connect_optional(
        redis_url: Option<&str>,
        connect_timeout: Duration,
        operation_timeout: Duration,
        cooldown_seconds: u64,
    ) -> Self {
        let Some(url) = redis_url.map(str::trim).filter(|s| !s.is_empty()) else {
            info!("redis not configured; using L1 in-memory cache only");
            return Self::disabled();
        };

        let started = Instant::now();
        let client = match redis::Client::open(url) {
            Ok(client) => client,
            Err(_) => {
                warn!("redis url invalid; falling back to L1 in-memory cache only");
                return Self::disabled();
            }
        };

        let manager_config = ConnectionManagerConfig::new()
            .set_connection_timeout(connect_timeout)
            .set_response_timeout(operation_timeout)
            .set_number_of_retries(1)
            .set_max_delay(connect_timeout.as_millis().min(1000) as u64);

        let connect_result = tokio::time::timeout(
            connect_timeout,
            ConnectionManager::new_with_config(client, manager_config),
        )
        .await;

        let elapsed_ms = started.elapsed().as_millis() as u64;
        match connect_result {
            Ok(Ok(manager)) => {
                info!(latency_ms = elapsed_ms, "redis connection established");
                Self {
                    inner: Arc::new(SharedRedisInner {
                        connection: Some(manager),
                        operation_timeout,
                        cooldown_seconds: cooldown_seconds.max(5),
                        disabled_until_unix: AtomicU64::new(0),
                        configured: true,
                    }),
                }
            }
            Ok(Err(_)) => {
                warn!(
                    latency_ms = elapsed_ms,
                    "redis connection failed; falling back to L1 in-memory cache"
                );
                Self::disabled()
            }
            Err(_) => {
                warn!(
                    latency_ms = elapsed_ms,
                    timeout_ms = connect_timeout.as_millis() as u64,
                    "redis connection timed out; falling back to L1 in-memory cache"
                );
                Self::disabled()
            }
        }
    }

    pub fn status(&self) -> RedisStatus {
        if !self.inner.configured || self.inner.connection.is_none() {
            return RedisStatus::Disabled;
        }
        if self.is_in_cooldown() {
            RedisStatus::Degraded
        } else {
            RedisStatus::Connected
        }
    }

    pub fn operation_timeout(&self) -> Duration {
        self.inner.operation_timeout
    }

    pub fn connection_if_healthy(&self) -> Option<ConnectionManager> {
        let manager = self.inner.connection.as_ref()?;
        if self.is_in_cooldown() {
            return None;
        }
        Some(manager.clone())
    }

    pub fn record_failure(&self, operation: &str) {
        let until = now_unix_secs().saturating_add(self.inner.cooldown_seconds);
        let prev = self
            .inner
            .disabled_until_unix
            .swap(until, Ordering::Relaxed);
        if prev <= now_unix_secs() {
            warn!(
                operation = operation,
                cooldown_seconds = self.inner.cooldown_seconds,
                "redis operation failed; temporarily bypassing redis and using L1 fallback"
            );
        }
    }

    pub fn record_success(&self) {
        if self.inner.disabled_until_unix.swap(0, Ordering::Relaxed) != 0 {
            info!("redis connection recovered");
        }
    }

    fn is_in_cooldown(&self) -> bool {
        let until = self.inner.disabled_until_unix.load(Ordering::Relaxed);
        until > now_unix_secs()
    }
}

fn now_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
