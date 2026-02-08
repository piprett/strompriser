//! Strompriser is a robust microservice to fetch and process Norwegian electricity prices.

#![forbid(unsafe_code)]

pub mod cli;
pub mod core;
pub mod routes;
pub mod sources;
pub mod utils;

use crate::core::{
    delivery_area::DeliveryArea,
    fees::FeeConfig,
    price_source::{PriceSourceContainer, fetch_prices},
    pricing_data::PricingData,
};
use axum::{Router, routing::get};
use chrono::{DateTime, Days, Timelike, Utc};
use chrono_tz::Europe::Oslo;
use std::{
    collections::HashMap,
    sync::{Arc, RwLock},
    time::Duration,
};
use tracing::{debug, info};

#[derive(Clone)]
pub struct AppState {
    pub sources: Vec<Arc<PriceSourceContainer>>,
    pub fee_config: Arc<FeeConfig>,
    pub price_data: Arc<RwLock<HashMap<DeliveryArea, PricingData>>>,
    pub delivery_areas: Vec<DeliveryArea>,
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

    debug!("Bound HTTP listener to 0.0.0.0:3000");
    // axum::serve will never return, and thus will never be Result::Err. As such, we can safely unwrap.
    // See rustdoc of the function for more information.
    axum::serve(listener, router).await.unwrap();
}

/// An infinite loop that schedules fetching and distribution of price data.
/// Will never return.
pub async fn scheduler(state: &AppState) {
    loop {
        info!("Starting recheck");

        for area in &state.delivery_areas {
            // TODO: unwind panics
            let pricing_data = fetch_prices(&state.sources, &state.fee_config, *area).await;
            info!("Fetched prices for area {area}");

            {
                let mut writer = state.price_data.write().unwrap();
                writer.insert(*area, pricing_data);
                // Drops lock as soon as possible.
            }
            debug!("Wrote price data to shared RwLock");
        }

        let to_recheck = time_until_recheck(Utc::now());
        info!("Scheduling recheck to start in {to_recheck} seconds.");
        tokio::time::sleep(Duration::from_secs(to_recheck)).await;
    }
}

/// Returns the ca. amount of seconds until the next recheck shall be performed.
/// This is based on price sources usually publishing data between 12:45—13:05 (Europe/Oslo).
/// 12:50 is the first attempt to fetch. Maxes out at 3 hours (10800s) incase sources have updated their prices.
/// Also fetches at 00:05 in order to invalidate expired and thus irrelevant data data.
fn time_until_recheck(now: DateTime<Utc>) -> u64 {
    let now = now.with_timezone(&Oslo);

    let mut next_publish_time = now
        .with_hour(12)
        .unwrap()
        .with_minute(50)
        .unwrap()
        .with_second(0)
        .unwrap();

    let next_midnight = now
        .with_hour(00)
        .unwrap()
        .with_minute(05)
        .unwrap()
        .with_second(0)
        .unwrap()
        .checked_add_days(Days::new(1))
        .unwrap();

    if now >= next_publish_time {
        next_publish_time = next_publish_time.checked_add_days(Days::new(1)).unwrap();
    }

    let delta_publish = next_publish_time - now;
    let delta_midnight = next_midnight - now;
    let lowest_delta = delta_publish.min(delta_midnight);

    let delta_secs = u64::try_from(lowest_delta.num_seconds())
        .expect("Expected time for next recheck to be in the future.");

    // Maxes out at 3 hours.
    delta_secs.min(3 * 60 * 60)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;
    use googletest::prelude::*;

    #[gtest]
    fn test_time_until_recheck_publish() {
        expect_that!(
            time_until_recheck(
                Oslo.with_ymd_and_hms(2026, 02, 06, 11, 02, 58)
                    .unwrap()
                    .to_utc()
            ),
            eq(6422) //1h 47min
        );
    }

    #[gtest]
    fn test_time_until_recheck_midnight() {
        expect_that!(
            time_until_recheck(
                Oslo.with_ymd_and_hms(2026, 02, 06, 23, 49, 28)
                    .unwrap()
                    .to_utc()
            ),
            eq(932) //~15.5min
        );
    }

    #[gtest]
    fn test_time_until_recheck_max_pre() {
        expect_that!(
            time_until_recheck(
                Oslo.with_ymd_and_hms(2026, 02, 06, 01, 02, 58)
                    .unwrap()
                    .to_utc()
            ),
            eq(10800) //3h
        );
    }

    #[gtest]
    fn test_time_until_recheck_max_post() {
        expect_that!(
            time_until_recheck(
                Oslo.with_ymd_and_hms(2026, 02, 06, 13, 59, 01)
                    .unwrap()
                    .to_utc()
            ),
            eq(10800) //3h
        );
    }
}
