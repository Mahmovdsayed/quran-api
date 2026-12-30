use http::{ StatusCode, header };
use quran_api::infrastructure::observability::{ init_tracing, new_request_id };
use serde_json::json;
use vercel_runtime::{ Error, Request, Response, ResponseBody, run, service_fn };

#[tokio::main]
async fn main() -> Result<(), Error> {
    init_tracing();
    run(service_fn(handler)).await
}

async fn handler(_req: Request) -> Result<Response<ResponseBody>, Error> {
    let request_id = new_request_id();
    let body = serde_json::to_vec(
        &json!({
        "data": { "status": "ok", "service": "quran-api" },
        "request_id": request_id
    })
    )?;
    Ok(
        Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, "application/json")
            .header("x-request-id", request_id)
            .body(body.into())?
    )
}
