use crate::{AppState, sources::DeliveryArea, utils};
use axum::{
    Json,
    extract::{Path, State},
};
use serde::Serialize;
use tracing::{info, warn};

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

    /// Vector containing exactly 48 floats representing NOK price of the hour.
    /// The first entry is 00:00 → 01:00 during UTC based on day1
    pub prices: Vec<f64>,
}

// TODO: consider making an area enum
pub async fn get_prices_for_area(
    Path(area): Path<DeliveryArea>,
    State(state): State<AppState>,
) -> Json<PriceOutput> {
    let (today_date, tomorrow_date) = utils::get_dates();
    let mut prices = vec![];

    for day in [today_date, tomorrow_date].iter() {
        // Loops every source, but breaks as soon as one succeeds
        for price_source in &state.sources {
            info!("Fetching prices using {}", price_source.name);

            let mut day = match price_source.source.price_periods_24h(*day, &area).await {
                Ok(today) => today,
                Err(err) => {
                    warn!(
                        "Price source failed with error: {err}. Re-trying with next price source"
                    );
                    continue;
                }
            };

            if let Some(missing) = day.missing_timeslots() {
                // TODO: Properly format warning
                warn!(
                    "Missing price period in 24 hour period. Missing periods: {missing:?}. Re-trying with next price source"
                );
                continue;
            }

            day.taxify_mut();

            // Should never error due to `day.is_complete()`.
            prices.append(&mut day.to_price_by_hour().unwrap());
            break;
        }
    }

    if prices.len() != 48 {
        warn!("Unexpected: price count is not 48");
    }

    Json(PriceOutput {
        day1: utils::datetime_to_yyyy_mm_dd(today_date),
        day2: utils::datetime_to_yyyy_mm_dd(tomorrow_date),
        prices,
    })
}
