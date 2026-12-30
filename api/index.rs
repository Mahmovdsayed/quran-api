use axum::body::Body;
use http::{ StatusCode, header };
use http_body_util::BodyExt;
use quran_api::{
    AppState,
    build_router,
    core::config::Config,
    infrastructure::{ observability::init_tracing, rate_limit::RateLimiter },
    providers::quran_foundation::adapter::QuranFoundationProvider,
};
use std::sync::Arc;
use tokio::sync::OnceCell;
use tower::ServiceExt;
use vercel_runtime::{ Error, Request, Response, ResponseBody, run, service_fn };

static ROUTER: OnceCell<axum::Router> = OnceCell::const_new();

async fn get_router() -> Result<&'static axum::Router, quran_api::ApiError> {
    ROUTER.get_or_try_init(|| async {
        let config = Config::from_env()?;
        let rate_limiter = match config.redis_url.as_deref() {
            Some(url) if !url.is_empty() =>
                RateLimiter::new(
                    url,
                    config.rate_limit_max_requests,
                    config.rate_limit_window_seconds
                ).await.ok(),
            _ => None,
        };
        let provider = Arc::new(QuranFoundationProvider::with_redis(config).await?);
        let state = AppState::new(provider, rate_limiter);
        Ok(build_router(state))
    }).await
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    init_tracing();
    run(service_fn(handler)).await
}

async fn handler(req: Request) -> Result<Response<ResponseBody>, Error> {
    let router = match get_router().await {
        Ok(r) => r.clone(),
        Err(error) => {
            let body = serde_json::to_vec(
                &serde_json::json!({
                "error": {
                    "code": error.public_code(),
                    "message": error.public_message()
                }
            })
            )?;
            return Ok(
                Response::builder()
                    .status(error.status_code())
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(body.into())?
            );
        }
    };

    let (parts, _body) = req.into_parts();
    let http_req = http::Request::from_parts(parts, Body::empty());

    let res = match router.oneshot(http_req).await {
        Ok(res) => res,
        Err(never) =>
            match never {
            }
    };
    let status = res.status();
    let headers = res.headers().clone();
    let collected = res
        .into_body()
        .collect().await
        .map_err(|err| -> Error { Box::new(err) })?;
    let bytes = collected.to_bytes();

    let mut builder = Response::builder().status(status);
    for (name, value) in headers.iter() {
        builder = builder.header(name, value);
    }
    if !headers.contains_key(header::CONTENT_TYPE) {
        builder = builder.header(header::CONTENT_TYPE, "application/json");
    }

    Ok(
        builder.body(bytes.to_vec().into()).unwrap_or_else(|_| {
            let mut fallback = Response::new(Vec::new().into());
            *fallback.status_mut() = StatusCode::INTERNAL_SERVER_ERROR;
            fallback
        })
    )
}
