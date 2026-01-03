//! Strompriser is a robust microservice to fetch and process Norwegian electricity prices.

#![forbid(unsafe_code)]
// Enable unstable feature for easier testing (https://github.com/rust-lang/rust/issues/73662)
#![feature(variant_count)]

pub mod cli;
pub mod core;
pub mod routes;
pub mod sources;
pub mod utils;

use crate::{core::fees::FeeConfig, sources::PriceSourceContainer};
use axum::{Router, routing::get};
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    pub sources: Vec<Arc<PriceSourceContainer>>,
    pub fee_config: Arc<FeeConfig>,
}

pub fn configure_router(app_state: AppState) -> Router {
    Router::new()
        .route("/", get(routes::dashboard::get_dashboard))
        .route("/v1", get(routes::v1::misc::instance_metadata))
        .route(
            "/.well-known/security.txt",
            get(routes::v1::misc::security_txt),
        )
        .route(
            "/v1/prices/{area}",
            get(routes::v1::prices::get_prices_for_area),
        )
        .with_state(app_state)
}

pub async fn serve(router: Router) {
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .expect("Unable to bind to :3000. Is the port already in use by a different process?");

    // axum::serve will never return, and thus will never be Result::Err. As such, we can safely unwrap.
    axum::serve(listener, router).await.unwrap();
}
