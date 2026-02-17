use crate::core::{
    http_client::HTTP_CLIENT,
    time::{DURATION_HOUR, Time},
};
use serde::Deserialize;
use std::{collections::HashMap, sync::Arc};
use tokio::sync::Mutex;
use tracing::{debug, info, warn};

#[derive(Debug, Hash, PartialEq, Eq, Clone, Copy)]
pub enum ForeignCurrency {
    Euro,
}

impl std::fmt::Display for ForeignCurrency {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Euro => "EUR",
        })
    }
}

/// Stores information about exchange-rates between currencies to NOK.
/// Useful as some price sources do not respond with prices in NOK.
/// Is thread-safe as it stores data in an [Arc] and [Mutex] internally.
#[derive(Debug, Clone, Default)]
pub struct CurrencyExchange {
    /// Mapping between 1 foreign currency into amount in NOK.
    // Uses a Mutex over RwLock since we do not want any readers while fetching new data.
    rates_to_nok: Arc<Mutex<HashMap<ForeignCurrency, (Time, f32)>>>,
}

impl CurrencyExchange {
    /// Gets the exchange rate from cache, or fetches from an external API.
    /// Exchange rates are fetched lazily as not all price sources require exchange rates.
    /// Cached for 24h at a time. Errors are logged but not propegated.
    // TODO: Allow re-use of old data even if >24h, for stability
    // TODO: Error propegation
    pub async fn get_or_fetch(&self, from: ForeignCurrency) -> Option<f32> {
        let mut lock = self.rates_to_nok.lock().await;

        if let Some(rate) = lock.get(&from) {
            if Time::now().diff(&rate.0) < DURATION_HOUR * 24 {
                return Some(rate.1);
            }
        }

        fetch_exchange_rate(from)
            .await
            .inspect_err(|e| {
                warn!("Error occoured while fetching exchange rate for currency {from}: {e}");
            })
            .ok()
            .inspect(|x| {
                // Adds to cache
                lock.insert(from, (Time::now(), *x));
            })
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ExchangeRateError {
    #[error("HTTP fetch request failure: {0}")]
    RequestFailure(#[from] reqwest::Error),
    #[error("HTTP fetch response JSON parsing error: {0}")]
    ParsingFailure(#[from] serde_json::Error),
    #[error("Upstream API missing exchange rate data for the requested currency, {0}, into NOK")]
    MissingData(ForeignCurrency),
}

/// Fetches the exchange rate for a foreign currency to NOK using Norges Bank's API.
/// Returns the result as an f32 as that is precise enough.
// Documentation: https://wiki.sdmxcloud.org/SDMX-JSON_Data
// Example: https://data.norges-bank.no/api/data/EXR/B.EUR.NOK.SP?format=sdmx-json&lastNObservations=1&locale=en
async fn fetch_exchange_rate(currency: ForeignCurrency) -> Result<f32, ExchangeRateError> {
    info!("Fetching new exchange rate data from Norges Bank");

    let req = HTTP_CLIENT
        .get(get_api_url(currency))
        .send()
        .await?
        .json::<ApiResponse>()
        .await?;

    // The response data from Norges Bank is highly nested.

    let dataset = req
        .data
        .data_sets
        .get(0)
        .ok_or(ExchangeRateError::MissingData(currency))?;

    let series = dataset
        .series
        .values()
        .next()
        .ok_or(ExchangeRateError::MissingData(currency))?;

    let observation = series
        .observations
        .values()
        .next()
        .ok_or(ExchangeRateError::MissingData(currency))?;

    let exchange_rate = observation
        .get(0)
        .ok_or(ExchangeRateError::MissingData(currency))?
        .parse::<f32>()
        .map_err(|_| ExchangeRateError::MissingData(currency))?;

    Ok(exchange_rate)
}

/// Creates the API URL to be used with [fetch_exchange_rate] to get the latest exchange rate for a [ForeignCurrency].
fn get_api_url(currency: ForeignCurrency) -> String {
    format!(
        "https://data.norges-bank.no/api/data/EXR/B.{currency}.NOK.SP?format=sdmx-json&lastNObservations=1&locale=en"
    )
}

#[derive(Debug, Deserialize)]
struct ApiResponse {
    data: ApiData,
}

#[derive(Debug, Deserialize)]
struct ApiData {
    #[serde(rename = "dataSets")]
    data_sets: Vec<ApiDataSet>,
}

#[derive(Debug, Deserialize)]
struct ApiDataSet {
    series: HashMap<String, ApiSeries>,
}

#[derive(Debug, Deserialize)]
struct ApiSeries {
    pub observations: HashMap<String, Vec<String>>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use googletest::prelude::*;

    #[gtest]
    fn test_get_api_url_euro() {
        expect_that!(
            get_api_url(ForeignCurrency::Euro),
            eq(
                "https://data.norges-bank.no/api/data/EXR/B.EUR.NOK.SP?format=sdmx-json&lastNObservations=1&locale=en"
            )
        )
    }
}
