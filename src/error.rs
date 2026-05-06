use thiserror::Error;

#[derive(Error, Debug)]
pub enum DivisasError {
    #[error("API Key is missing or unauthorized (401)")]
    Unauthorized,

    #[error("Rate limit exceeded (429)")]
    RateLimitExceeded,

    #[error("API returned an error: {status}")]
    ApiError { status: u16, message: String },

    #[error("Network error: {0}")]
    NetworkError(#[from] reqwest::Error),

    #[error("Validation error: {0}")]
    ValidationError(String),
}
