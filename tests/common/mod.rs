use axum::{Router, response::Response};
use std::sync::Arc;
use strompriser::{AppState, configure_router, core::fees::FeeConfig};

#[bon::builder]
pub async fn testing_setup() -> Router {
    configure_router(AppState {
        sources: vec![],
        fee_config: Arc::new(FeeConfig::default()),
    })
}

pub async fn convert_response_str(response: Response) -> String {
    String::from_utf8(
        axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap()
            .to_vec(),
    )
    .unwrap()
}

pub async fn convert_response(response: Response) -> serde_json::Value {
    serde_json::from_str(&convert_response_str(response).await).unwrap()
}
