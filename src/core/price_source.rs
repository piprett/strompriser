use std::sync::Arc;

use crate::{
    core::{delivery_area::DeliveryArea, fees::FeeConfig, pricing_data::PricingData},
    utils,
};
use chrono::{DateTime, Utc};
use thiserror::Error;
use tracing::{info, warn};

/// Errors that may be produced by price sources when fetching prices.
#[derive(Error, Debug)]
pub enum SourceFetchError {
    #[error("Generic HTTP request failure")]
    GenericRequestFailure(#[from] reqwest::Error),

    #[error("Unable to deserialize data from API")]
    DeserializationError(#[from] serde_json::Error),

    #[error("Missing data for specified area code ({0})")]
    MissingForArea(DeliveryArea),

    #[error("No data for requested time")]
    MissingForDate,
}

#[async_trait::async_trait]
pub trait PriceSource: Send + Sync {
    /// Fetches price periods for the day of the datetime, from midnight to midnight of the next day (TODO: what tz).
    async fn pricing_data_24h(
        &self,
        start_day: DateTime<Utc>,
        area_code: DeliveryArea,
    ) -> Result<PricingData, SourceFetchError>;

    /// Validates if the source configuration is valid.
    /// This could for example check if an API-key was provided and works.
    /// If validation fails, the source will not be used and an error will be thrown.
    fn check_config(&self) -> bool;
}

/// Contains a price source along with metadata such as its name.
pub struct PriceSourceContainer {
    pub source: Box<dyn PriceSource>,
    pub name: &'static str,
}

impl PriceSourceContainer {
    pub fn new(name: &'static str, source: Box<dyn PriceSource>) -> Self {
        Self { source, name }
    }
}

/// Will fetch prices for the current day, and the next one if possible.
pub async fn fetch_prices(
    sources: &Vec<Arc<PriceSourceContainer>>,
    fee_config: &FeeConfig,
    area: DeliveryArea,
) -> PricingData {
    // TODO: Probably Europe/Oslo ideally
    let (today_date, tomorrow_date) = utils::get_dates_norway();
    let mut entries = vec![];

    for day in [today_date, tomorrow_date].iter() {
        // Loops every source, but breaks as soon as one succeeds
        for price_source in sources {
            info!("Fetching prices using {}", price_source.name);

            let day = match price_source.source.pricing_data_24h(*day, area).await {
                Ok(today) => today,
                Err(err) => {
                    warn!(
                        "Price source failed with error: {err}. Re-trying with next price source"
                    );
                    continue;
                }
            };

            let missing = day.missing_timeslots();
            if !missing.is_empty() {
                warn!(
                    "Missing price period in 24 hour period. Missing periods: {missing:?}. Re-trying with next price source"
                );
                continue;
            }

            let day_taxed = fee_config.add_fees(&day, area);

            entries.append(&mut day_taxed.entries.clone());
            break;
        }
    }

    PricingData {
        delivery_area: area,
        target_start: today_date,
        target_end: tomorrow_date,
        entries,
    }
}
