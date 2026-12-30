use http::StatusCode;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ApiError {
    #[error("Invalid request: {0}")] BadRequest(String),
    #[error("Resource not found: {0}")] NotFound(String),
    #[error("Unauthorized")]
    Unauthorized,
    #[error("Forbidden: {0}")] Forbidden(String),
    #[error("Rate limit exceeded")]
    RateLimited,
    #[error("Service temporarily unavailable")]
    Unavailable,
    #[error("Upstream provider failed")]
    Upstream,
    #[error("Upstream provider rejected request with status {status}: {message}")] UpstreamStatus {
        status: u16,
        message: String,
    },
    #[error("Upstream returned an unexpected response")]
    UpstreamDecode,
    #[error("Configuration error: {0}")] Configuration(String),
    #[error("Internal service error")]
    Internal,
}

impl ApiError {
    pub fn status_code(&self) -> StatusCode {
        match self {
            Self::BadRequest(_) => StatusCode::BAD_REQUEST,
            Self::NotFound(_) => StatusCode::NOT_FOUND,
            Self::Unauthorized => StatusCode::UNAUTHORIZED,
            Self::Forbidden(_) => StatusCode::FORBIDDEN,
            Self::RateLimited => StatusCode::TOO_MANY_REQUESTS,
            Self::Unavailable | Self::Configuration(_) => StatusCode::SERVICE_UNAVAILABLE,
            Self::UpstreamStatus { status, .. } => {
                StatusCode::from_u16(*status).unwrap_or(StatusCode::BAD_GATEWAY)
            }
            Self::Upstream | Self::UpstreamDecode => StatusCode::BAD_GATEWAY,
            Self::Internal => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    pub fn public_code(&self) -> &'static str {
        match self {
            Self::BadRequest(_) => "BAD_REQUEST",
            Self::NotFound(_) => "NOT_FOUND",
            Self::Unauthorized => "UNAUTHORIZED",
            Self::Forbidden(_) => "INSUFFICIENT_SCOPE",
            Self::RateLimited => "RATE_LIMITED",
            Self::Unavailable | Self::Configuration(_) => "SERVICE_UNAVAILABLE",
            Self::UpstreamStatus { status, .. } =>
                match *status {
                    400 => "BAD_REQUEST",
                    401 => "UNAUTHORIZED",
                    403 => "INSUFFICIENT_SCOPE",
                    404 => "NOT_FOUND",
                    422 => "UNPROCESSABLE_ENTITY",
                    429 => "RATE_LIMITED",
                    _ => "UPSTREAM_ERROR",
                }
            Self::Upstream => "UPSTREAM_ERROR",
            Self::UpstreamDecode => "UPSTREAM_INVALID_RESPONSE",
            Self::Internal => "INTERNAL_ERROR",
        }
    }

    pub fn public_message(&self) -> String {
        match self {
            Self::BadRequest(message) => message.clone(),
            Self::NotFound(message) => message.clone(),
            Self::Unauthorized => "Upstream authentication failed.".into(),
            Self::Forbidden(message) => message.clone(),
            Self::RateLimited => "Too many requests. Please retry later.".into(),
            Self::Unavailable => "The service is temporarily unavailable.".into(),
            Self::UpstreamStatus { message, .. } => message.clone(),
            Self::Upstream => "The Quran data provider could not complete the request.".into(),
            Self::UpstreamDecode => "The Quran data provider returned an invalid response.".into(),
            Self::Configuration(_) | Self::Internal => "An internal service error occurred.".into(),
        }
    }
}
