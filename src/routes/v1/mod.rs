use axum::{Json, response::IntoResponse};
use reqwest::StatusCode;
use serde::Serialize;

pub mod misc;
pub mod prices;

#[derive(thiserror::Error, Debug)]
pub enum ApiError {
    #[error("no pricing data available")]
    NoPriceData,
}

#[derive(Serialize)]
struct ApiErrorResponse {
    message: String,
    kind: String,
}

impl ApiError {
    // Displays the name of the enum for use in the `kind` field.
    #[inline(always)]
    fn kind(&self) -> String {
        match self {
            ApiError::NoPriceData => "NoPriceData",
        }
        .to_string()
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> axum::response::Response {
        let status_code = match self {
            // TODO: Return NOT_FOUND for non-configured, NO_CONTENT for without/expired data
            ApiError::NoPriceData => StatusCode::NO_CONTENT,
        };

        let response = ApiErrorResponse {
            message: self.to_string(),
            kind: self.kind(),
        };

        (status_code, Json(response)).into_response()
    }
}
