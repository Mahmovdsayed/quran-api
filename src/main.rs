use quran_api::{
    AppState, build_router,
    core::config::Config,
    infrastructure::{
        observability::init_tracing,
        rate_limit::RateLimiter,
        redis_client::{RedisStatus, SharedRedis},
    },
    providers::quran_foundation::adapter::QuranFoundationProvider,
};
use std::{sync::Arc, time::Duration};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    init_tracing();

    let config = Config::from_env()?;
    let port = config.port;
    let shared_redis = SharedRedis::connect_optional(
        config.redis_url.as_deref(),
        Duration::from_millis(config.redis_connect_timeout_ms),
        Duration::from_millis(config.redis_operation_timeout_ms),
        config.redis_cooldown_seconds,
    )
    .await;

    let rate_limiter = if shared_redis.status() == RedisStatus::Disabled {
        None
    } else {
        Some(RateLimiter::from_shared(
            shared_redis.clone(),
            config.rate_limit_max_requests,
            config.rate_limit_window_seconds,
        ))
    };

    let provider = Arc::new(QuranFoundationProvider::with_shared_redis(
        config,
        shared_redis,
    )?);
    let state = AppState::new(provider, rate_limiter);
    let app = build_router(state);

    let address = format!("127.0.0.1:{port}");
    let listener = tokio::net::TcpListener::bind(&address).await?;

    println!("quran-api running at http://{address}");
    println!("API Index: http://{address}/api");
    println!("Health: http://{address}/api/health");
    println!("Ready: http://{address}/api/ready");

    axum::serve(listener, app).await?;

    Ok(())
}
