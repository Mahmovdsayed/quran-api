use quran_api::{
    AppState,
    build_router,
    core::config::Config,
    infrastructure::{ observability::init_tracing, rate_limit::RateLimiter },
    providers::quran_foundation::adapter::QuranFoundationProvider,
};
use std::sync::Arc;
use tracing::warn;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    init_tracing();

    let config = Config::from_env()?;
    let port = config.port;
    let rate_limiter = match config.redis_url.as_deref() {
        Some(url) if !url.is_empty() => {
            match
                RateLimiter::new(
                    url,
                    config.rate_limit_max_requests,
                    config.rate_limit_window_seconds
                ).await
            {
                Ok(limiter) => Some(limiter),
                Err(_) => {
                    warn!(
                        "redis rate limiter unavailable; continuing without distributed rate limiting"
                    );
                    None
                }
            }
        }
        _ => None,
    };

    let provider = Arc::new(QuranFoundationProvider::with_redis(config).await?);
    let state = AppState::new(provider, rate_limiter);
    let app = build_router(state);

    let address = format!("127.0.0.1:{port}");
    let listener = tokio::net::TcpListener::bind(&address).await?;

    println!("quran-api running at http://{address}");
    println!("API Index: http://{address}/api");
    println!("Health: http://{address}/api/health");

    axum::serve(listener, app).await?;

    Ok(())
}
