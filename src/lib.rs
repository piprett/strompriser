#![forbid(unsafe_code)]

pub mod cli;
pub mod energy_tax;
pub mod routes;
pub mod sources;
pub mod utils;

use crate::sources::PriceSourceContainer;
use axum::{Router, routing::get};
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    sources: Vec<Arc<PriceSourceContainer>>,
}

pub fn configure_router(sources: Vec<Arc<PriceSourceContainer>>) -> Router {
    Router::new()
        .route("/", get(routes::dashboard::get_dashboard))
        .route(
            "/v1/prices/{area}",
            get(routes::v1::prices::get_prices_for_area),
        )
        .with_state(AppState { sources })
}

pub async fn serve(router: Router) {
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .expect("Unable to bind to :3000. Is the port in use?");

    // axum::serve will never return, and thus will never be Result::Err. As such, we can safely unwrap.
    axum::serve(listener, router).await.unwrap();
}
