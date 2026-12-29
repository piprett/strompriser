//! The currency exchange fetches and caches exchange rates on-demand from the Norges Bank API.

// As mentioned in the README:
// There is only implemented one exchange rate provider, as fail-over is not
// neccesarry. Not all power price sources require currency conversion. For
// example, the Nord Pool price source does not require conversion. This means
// that Strompriser can fetch prices like normal, even without working currency
// conversion. The exchange rates are also heavily cached as they are not
// critical. Often times, consumers are only interested in how the electricity
// prices are in relation to others.

use crate::core::{
    http_client::HTTP_CLIENT,
    time::{DURATION_24HOUR, Time},
};
use serde::Deserialize;
use std::{collections::HashMap, sync::Arc};
use tokio::sync::Mutex;
use tracing::{info, warn};

const DEFAULT_BASE_URL: &str = "https://data.norges-bank.no/";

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

#[derive(Debug, thiserror::Error)]
pub enum ExchangeRateError {
    #[error("HTTP fetch request failure: {0}")]
    RequestFailure(#[from] reqwest::Error),
    #[error("HTTP response failure to parse as JSON: {0}")]
    ParsingFailure(#[from] serde_json::Error),
    #[error("parse failure rate to float: {0}")]
    InvalidRate(#[from] std::num::ParseFloatError),
    #[error("upstream API missing exchange rate for requested currency into NOK: {0}")]
    MissingData(ForeignCurrency),
}

/// Thread-safely stores information about exchange-rates between currencies to NOK.
/// Useful as some price sources do not respond with prices in NOK.
#[derive(Debug, Clone)]
pub struct CurrencyExchange {
    // Uses a Mutex since we do not want any readers while fetching new data.
    to_nok_rates: Arc<Mutex<HashMap<ForeignCurrency, (Time, f32)>>>,
    base_url: String,
}

impl Default for CurrencyExchange {
    fn default() -> Self {
        Self {
            to_nok_rates: Default::default(),
            base_url: DEFAULT_BASE_URL.to_string(),
        }
    }
}

impl CurrencyExchange {
    pub fn new_with_base_url(base_url: &str) -> CurrencyExchange {
        CurrencyExchange {
            base_url: base_url.to_string(),
            ..Default::default()
        }
    }

    /// Gets the exchange rate from cache, or fetches from an external provider.
    /// Exchange rates are fetched lazily as not all price sources require exchange rates.
    /// Cached for 24h at a time, and up to 7 days if the provider returns errors.
    pub async fn get_or_fetch(&self, from: ForeignCurrency) -> Result<f32, ExchangeRateError> {
        let mut lock = self.to_nok_rates.lock().await;
        let cached = lock.get(&from);

        if let Some(rate) = cached
            && rate.0.diff(&Time::now()) < DURATION_24HOUR
        {
            return Ok(rate.1);
        }

        match self.fetch_exchange_rate(from).await {
            Ok(rate) => {
                lock.insert(from, (Time::now(), rate));
                Ok(rate)
            }
            Err(e) => {
                warn!("failure to fetch currency exchange rate {from}: {e}");

                // Acceptable to use up to 7 days old rate, but throw warning.
                if let Some(rate) = cached
                    && rate.0.diff(&Time::now()) < DURATION_24HOUR * 7
                {
                    Ok(rate.1)
                } else {
                    Err(e)
                }
            }
        }
    }

    // Documentation: https://wiki.sdmxcloud.org/SDMX-JSON_Data
    async fn fetch_exchange_rate(
        &self,
        from_currency: ForeignCurrency,
    ) -> Result<f32, ExchangeRateError> {
        info!("fetching new exchange rates from Norges Bank");

        let req = HTTP_CLIENT
            .get(self.get_api_url(from_currency))
            .send()
            .await?
            .json::<ApiResponse>()
            .await?;

        Ok(req
            .data
            .data_sets
            .first()
            .and_then(|dataset| dataset.series.values().next())
            .and_then(|series| series.observations.values().next())
            .and_then(|observation| observation.first())
            .ok_or(ExchangeRateError::MissingData(from_currency))?
            .parse::<f32>()?)
    }

    // Example: https://data.norges-bank.no/api/data/EXR/B.EUR.NOK.SP?format=sdmx-json&lastNObservations=1&locale=en
    fn get_api_url(&self, currency: ForeignCurrency) -> String {
        format!(
            "{}api/data/EXR/B.{currency}.NOK.SP?format=sdmx-json&lastNObservations=1&locale=en",
            self.base_url
        )
    }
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
    observations: HashMap<String, Vec<String>>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use googletest::prelude::*;

    #[gtest]
    fn test_get_api_url_euro() {
        let exchange = CurrencyExchange::new_with_base_url("https://example.com/");
        expect_that!(
            exchange.get_api_url(ForeignCurrency::Euro),
            eq(
                "https://example.com/api/data/EXR/B.EUR.NOK.SP?format=sdmx-json&lastNObservations=1&locale=en"
            )
        )
    }
}
