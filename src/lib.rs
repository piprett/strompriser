//! Strompriser is a robust microservice to fetch and process Norwegian electricity prices.

#![forbid(unsafe_code)]
#![allow(clippy::zero_prefixed_literal)]

pub mod cli;
pub mod core;
pub mod integrations;
pub mod routes;
pub mod sources;
pub mod utils;

use crate::{
    core::{
        delivery_area::DeliveryArea,
        fees::FeeConfig,
        price_source::{PriceSourceContainer, fetch_prices},
        pricing_data::PricingData,
        time::{DURATION_24HOUR, DURATION_HOUR, DURATION_SEC, Time},
    },
    integrations::currency_exchange::CurrencyExchange,
};
use axum::{Router, routing::get};
use std::{
    collections::{HashMap, HashSet},
    sync::{Arc, RwLock},
};
use tower_http::trace::TraceLayer;
use tracing::{debug, info, warn};

#[derive(Clone)]
pub struct AppState {
    pub sources: Vec<Arc<PriceSourceContainer>>,
    pub fee_config: Arc<FeeConfig>,
    pub price_data: Arc<RwLock<HashMap<DeliveryArea, PricingData>>>,
    pub delivery_areas: HashSet<DeliveryArea>,
    pub exchange_rates: CurrencyExchange,
}

pub fn configure_router(app_state: AppState) -> Router {
    Router::new()
        .route("/", get(routes::homepage::index))
        .route("/v1", get(routes::v1::misc::instance_metadata))
        .route(
            "/.well-known/security.txt",
            get(routes::v1::misc::security_txt),
        )
        .route(
            "/v1/prices/{area}",
            get(routes::v1::prices::get_prices_for_area),
        )
        .layer(TraceLayer::new_for_http())
        .with_state(app_state)
}

pub async fn serve(router: Router) {
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .expect("Unable to bind to :3000. Is the port already in use by a different process?");

    debug!("bound HTTP listener to 0.0.0.0:3000");
    // axum::serve will never return, and thus will never be Result::Err. As such, we can safely unwrap.
    // See rustdoc of the function for more information.
    axum::serve(listener, router)
        .await
        .expect("http server should never return");
}

/// An infinite loop that schedules fetching and distribution of price data.
/// Will never return.
pub async fn scheduler(state: &AppState) {
    let mut retries = 0u16;

    loop {
        info!("starting price recheck");

        let mut failed = false;
        for area in &state.delivery_areas {
            let pricing_data = fetch_prices(
                &state.sources,
                &state.fee_config,
                *area,
                &state.exchange_rates,
            )
            .await;
            info!("fetched prices for area {area}");

            match pricing_data {
                None => {
                    failed = true;
                    continue;
                }

                Some(pricing_data) => {
                    let mut writer = state.price_data.write().unwrap();
                    writer.insert(*area, pricing_data);
                    // Drops lock as soon as possible.
                }
            }
        }

        if failed {
            retries += 1;
            let to_retry = retry_strategy(retries).to_std();
            warn!(
                "retrying in {} seconds due to fetch failure",
                to_retry.as_secs()
            );
            tokio::time::sleep(to_retry).await;
        } else {
            retries = 0;
            let to_recheck = time_until_recheck(Time::now()).to_std();
            info!(
                "scheduling recheck to start in {} seconds",
                to_recheck.as_secs()
            );
            tokio::time::sleep(to_recheck).await;
        }
    }
}

/// Returns the approximate duration until the next recheck shall be performed.
/// This is based on price sources usually publishing data between 12:45—13:05 (Europe/Oslo).
/// 12:50 is the first attempt to fetch. Maxes out at 3 hours (10800s) incase sources have updated their prices.
/// Also fetches at 00:05 in order to invalidate expired and thus irrelevant data.
fn time_until_recheck(now: Time) -> core::time::Duration {
    let mut next_publish_time = now.clock(12, 50, 00);
    let next_midnight = now.clock(00, 05, 00).plus(DURATION_24HOUR);

    if now >= next_publish_time {
        next_publish_time = next_publish_time.plus(DURATION_24HOUR);
    }

    let delta_publish = next_publish_time.diff(&now);
    let delta_midnight = next_midnight.diff(&now);
    let lowest_delta = delta_publish.min(delta_midnight);

    // Maxes out at 3 hours.
    lowest_delta.min(DURATION_HOUR * 3)
}

/// Describes the duration until next retry when failure to fetch. Inspired by exponential backoff.
/// Values are chosen to not be very agressive, as targets are often open APIs which high traffic.
/// We also have no SLA agreement with the providers. Maxes out at 5 minutes.
fn retry_strategy(retry_count: u16) -> core::time::Duration {
    DURATION_SEC
        * match retry_count {
            1 => 5,
            2 => 60,
            3 => 60 * 2,
            4 => 60 * 3,
            _ => 60 * 5,
        }
}

#[cfg(test)]
mod tests {
    use crate::core::time::DURATION_SEC;

    use super::*;
    use googletest::prelude::*;

    #[gtest]
    fn test_time_until_recheck_publish() {
        expect_that!(
            time_until_recheck(Time::date(2026, 02, 06).clock(11, 02, 58)),
            eq(DURATION_SEC * 6422) //1h 47min
        );
    }

    #[gtest]
    fn test_time_until_recheck_midnight() {
        expect_that!(
            time_until_recheck(Time::date(2026, 02, 06).clock(23, 49, 28)),
            eq(DURATION_SEC * 932) //~15.5min
        );
    }

    #[gtest]
    fn test_time_until_recheck_max_pre() {
        expect_that!(
            time_until_recheck(Time::date(2026, 02, 06).clock(01, 02, 58)),
            eq(DURATION_SEC * 10800) //3h
        );
    }

    #[gtest]
    fn test_time_until_recheck_max_post() {
        expect_that!(
            time_until_recheck(Time::date(2026, 02, 06).clock(13, 59, 01)),
            eq(DURATION_SEC * 10800) //3h
        );
    }

    #[gtest]
    fn test_retry_strategy_maxes_out() {
        expect_eq!(retry_strategy(100), retry_strategy(983))
    }

    #[gtest]
    fn test_retry_strategy_reasonable() {
        expect_that!(retry_strategy(6), gt(DURATION_SEC * 10));
    }
}
