//! Strompriser is a robust microservice to fetch and process Norwegian electricity prices.

#![forbid(unsafe_code)]

pub mod cli;
pub mod energy_tax;
pub mod routes;
pub mod sources;
pub mod utils;

use crate::sources::PriceSourceContainer;
use axum::{Router, routing::get};
use std::sync::Arc;
use tower_http::validate_request::ValidateRequestHeaderLayer;

#[derive(Clone)]
pub struct AppState {
    sources: Vec<Arc<PriceSourceContainer>>,
}

pub fn configure_router(sources: Vec<Arc<PriceSourceContainer>>, password: Option<&str>) -> Router {
    let mut r = Router::new()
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
        .with_state(AppState { sources });

    if let Some(pw) = password {
        r = r.layer(ValidateRequestHeaderLayer::basic("", pw));
    };

    r
}

pub async fn serve(router: Router) {
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .expect("Unable to bind to :3000. Is the port already in use by a different process?");

    // axum::serve will never return, and thus will never be Result::Err. As such, we can safely unwrap.
    axum::serve(listener, router).await.unwrap();
}
