use crate::{
    core::{
        delivery_area::DeliveryArea,
        fees::FeeConfig,
        pricing_data::PricingData,
        time::{DURATION_24HOUR, Time, TimeError},
    },
    integrations::currency_exchange::CurrencyExchange,
};
use std::sync::Arc;
use thiserror::Error;
use tracing::{info, warn};

/// Errors that may be produced by price sources when fetching prices.
#[derive(Error, Debug)]
pub enum SourceFetchError {
    #[error("generic HTTP request failure: {0}")]
    GenericRequestFailure(#[from] reqwest::Error),

    #[error("enable to deserialize JSON data from API: {0}")]
    JsonDeserializationError(#[from] serde_json::Error),

    #[error("unable to deserialize XML data from API: {0}")]
    XmlDeserializationError(#[from] quick_xml::DeError),

    #[error("missing data for specified area code ({0})")]
    MissingForArea(DeliveryArea),

    #[error("no data for requested time")]
    MissingForDate,

    #[error("upstream unexpected server error")]
    ServerError,

    #[error("not permitted by upstream API to make request")]
    Unauthorized,

    #[error("unable to fetch required exchange rate")]
    MissingExchangeRate,

    #[error("unable to parse the serialized time")]
    UnparsableDatetime(#[from] TimeError),
}

#[async_trait::async_trait]
pub trait PriceSource: Send + Sync {
    /// Fetches price periods for the day of the datetime, from midnight to midnight of the next day in Europe/Oslo.
    async fn pricing_data_24h(
        &self,
        start_day: Time,
        area_code: DeliveryArea,
        exchange_rates: &CurrencyExchange,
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
    currency_exchange: &CurrencyExchange,
) -> Option<PricingData> {
    let today_date = Time::now().start_of_day();
    let tomorrow_date = today_date.plus(DURATION_24HOUR);
    let mut entries = vec![];

    for day in [today_date, tomorrow_date].iter() {
        // Loops every source, but breaks as soon as one succeeds
        for price_source in sources {
            info!("fetching prices using {}", price_source.name);

            // TODO: unwind panics
            let day = match price_source
                .source
                .pricing_data_24h(*day, area, currency_exchange)
                .await
            {
                Ok(today) => today,
                Err(err) => {
                    warn!("retrying with next price source due to failure: {err}");
                    continue;
                }
            };

            let missing = day.missing_timeslots();
            if !missing.is_empty() {
                warn!(
                    "retrying with next price source due to missing price period in 24 hours: {missing:?}"
                );
                continue;
            }

            let day_taxed = fee_config.add_fees(&day, area);

            entries.append(&mut day_taxed.entries.clone());
            break;
        }
    }

    if entries.is_empty() {
        return None;
    }

    Some(PricingData {
        delivery_area: area,
        target_start: today_date,
        target_end: tomorrow_date,
        entries,
    })
}
