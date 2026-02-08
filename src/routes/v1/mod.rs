use axum::response::IntoResponse;
use reqwest::StatusCode;

pub mod misc;
pub mod prices;

#[derive(thiserror::Error, Debug)]
pub enum ApiError {
    #[error("no pricing data available")]
    NoPriceData,
}

// TODO: Add error kind based on error-type
struct ApiErrorResponse {
    message: String,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> axum::response::Response {
        let status = match self {
            ApiError::NoPriceData => StatusCode::NO_CONTENT,
        };

        (status).into_response()
    }
}
