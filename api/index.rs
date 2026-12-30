use axum::body::Body;
use http::{StatusCode, header};
use http_body_util::BodyExt;
use quran_api::{
    AppState, build_router,
    core::config::Config,
    infrastructure::{
        observability::{init_tracing, new_request_id},
        rate_limit::RateLimiter,
        redis_client::{RedisStatus, SharedRedis},
    },
    providers::quran_foundation::adapter::QuranFoundationProvider,
};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::sync::OnceCell;
use tower::ServiceExt;
use tracing::{info, warn};
use vercel_runtime::{Error, Request, Response, ResponseBody, run, service_fn};

static ROUTER: OnceCell<axum::Router> = OnceCell::const_new();

async fn get_router() -> Result<&'static axum::Router, quran_api::ApiError> {
    ROUTER
        .get_or_try_init(|| async {
            let started = Instant::now();
            let config = Config::from_env()?;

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
            let router = build_router(state);

            info!(
                router_init_ms = started.elapsed().as_millis() as u64,
                "vercel router initialized"
            );

            Ok(router)
        })
        .await
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    let started = Instant::now();
    init_tracing();
    info!(
        init_ms = started.elapsed().as_millis() as u64,
        "vercel function runtime started"
    );
    run(service_fn(handler)).await
}

fn immediate_health_response(request_id: &str) -> Result<Response<ResponseBody>, Error> {
    let body = serde_json::to_vec(&serde_json::json!({
        "data": { "status": "ok", "service": "quran-api" },
        "request_id": request_id
    }))?;
    Ok(Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "application/json")
        .header("x-request-id", request_id)
        .body(body.into())?)
}

async fn handler(req: Request) -> Result<Response<ResponseBody>, Error> {
    let started = Instant::now();
    let request_id = new_request_id();
    let path = req.uri().path().to_owned();
    let method = req.method().clone();

    if path == "/health" || path == "/api/health" {
        return immediate_health_response(&request_id);
    }

    let router = match get_router().await {
        Ok(r) => r.clone(),
        Err(error) => {
            warn!(
                request_id = %request_id,
                method = %method,
                path = %path,
                code = error.public_code(),
                duration_ms = started.elapsed().as_millis() as u64,
                "router initialization failed"
            );
            let body = serde_json::to_vec(&serde_json::json!({
                "error": {
                    "code": error.public_code(),
                    "message": error.public_message()
                },
                "request_id": request_id
            }))?;
            return Ok(Response::builder()
                .status(error.status_code())
                .header(header::CONTENT_TYPE, "application/json")
                .header("x-request-id", request_id)
                .body(body.into())?);
        }
    };

    let (parts, incoming_body) = req.into_parts();
    let body_bytes = match incoming_body.collect().await {
        Ok(collected) => collected.to_bytes(),
        Err(error) => {
            warn!(
                request_id = %request_id,
                method = %method,
                path = %path,
                error = %error,
                "failed to read request body"
            );
            let body = serde_json::to_vec(&serde_json::json!({
                "error": {
                    "code": "BAD_REQUEST",
                    "message": "Invalid request body"
                },
                "request_id": request_id
            }))?;
            return Ok(Response::builder()
                .status(StatusCode::BAD_REQUEST)
                .header(header::CONTENT_TYPE, "application/json")
                .header("x-request-id", request_id)
                .body(body.into())?);
        }
    };

    let http_req = if body_bytes.is_empty() {
        http::Request::from_parts(parts, Body::empty())
    } else {
        http::Request::from_parts(parts, Body::from(body_bytes))
    };

    let res = match router.oneshot(http_req).await {
        Ok(res) => res,
        Err(never) => match never {},
    };
    let status = res.status();
    let headers = res.headers().clone();
    let collected = res
        .into_body()
        .collect()
        .await
        .map_err(|err| -> Error { Box::new(err) })?;
    let bytes = collected.to_bytes();

    info!(
        request_id = %request_id,
        method = %method,
        path = %path,
        status = status.as_u16(),
        duration_ms = started.elapsed().as_millis() as u64,
        "vercel request completed"
    );

    let mut builder = Response::builder().status(status);
    for (name, value) in headers.iter() {
        builder = builder.header(name, value);
    }
    if !headers.contains_key(header::CONTENT_TYPE) {
        builder = builder.header(header::CONTENT_TYPE, "application/json");
    }
    if !headers.contains_key("x-request-id") {
        builder = builder.header("x-request-id", request_id);
    }

    Ok(builder.body(bytes.to_vec().into()).unwrap_or_else(|_| {
        let mut fallback = Response::new(Vec::new().into());
        *fallback.status_mut() = StatusCode::INTERNAL_SERVER_ERROR;
        fallback
    }))
}
