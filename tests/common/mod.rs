use axum::{Router, response::Response};
use std::{
    collections::{HashMap, HashSet},
    sync::{Arc, RwLock},
};
use strompriser::{
    AppState, configure_router,
    core::{
        currency::CurrencyExchange, delivery_area::DeliveryArea, fees::FeeConfig,
        price_source::PriceSourceContainer,
    },
};

#[bon::builder]
pub async fn testing_setup(sources: Option<Vec<Arc<PriceSourceContainer>>>) -> Router {
    configure_router(AppState {
        sources: sources.unwrap_or(vec![]),
        fee_config: Arc::new(FeeConfig::default()),
        price_data: Arc::new(RwLock::new(HashMap::new())),
        delivery_areas: HashSet::from([DeliveryArea::NO3]),
        exchange_rates: CurrencyExchange::default(),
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
