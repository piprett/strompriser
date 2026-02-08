use crate::{AppState, core::delivery_area::DeliveryArea, routes::v1::ApiError, utils};
use axum::{
    Json,
    extract::{Path, State},
};
use serde::Serialize;
use tracing::debug;

#[derive(Debug, Serialize)]
pub struct PriceOutput {
    /// Starting date of format YYYY-MM-DD.
    /// First hour of the day is the first hour in prices vector.
    #[serde(rename = "timestamp1")]
    pub day1: String,

    /// Ending date of format YYYY-MM-DD.
    /// Last hour of the day in UTC is the last element in the prices vector.
    #[serde(rename = "timestamp2")]
    pub day2: String,

    /// Vector containing exactly 48 floats representing NOK/kWh price of the hour.
    /// The first entry is 00:00 → 01:00 during UTC based on day1
    pub prices: Vec<f64>,
}

pub async fn get_prices_for_area(
    Path(area): Path<DeliveryArea>,
    State(state): State<AppState>,
) -> Result<Json<PriceOutput>, ApiError> {
    debug!("Received HTTP request for price data in area {area}");

    let price_data = state
        .price_data
        .read()
        .unwrap()
        .get(&area)
        .ok_or(ApiError::NoPriceData)?
        .clone();

    debug!("Returning price data");

    Ok(Json(PriceOutput {
        day1: utils::datetime_to_yyyy_mm_dd(price_data.target_start),
        day2: utils::datetime_to_yyyy_mm_dd(price_data.target_end),
        prices: price_data.to_price_by_hour().unwrap(),
    }))
}
