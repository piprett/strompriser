use crate::core::currency::CurrencyExchange;
use crate::core::delivery_area::DeliveryArea;
use crate::core::http_client::HTTP_CLIENT;
use crate::core::price_source::PriceSource;
use crate::core::price_source::SourceFetchError;
use crate::core::pricing_data::{PriceEntry, PricingData};
use crate::core::time::DURATION_24HOUR;
use crate::core::time::Time;
use chrono::{DateTime, Utc};
use reqwest::StatusCode;
use serde::Deserialize;
use std::collections::HashMap;
use tracing::debug;

#[derive(Debug)]
pub struct NordPoolPriceSource {
    base_url: String,
}

impl NordPoolPriceSource {
    /// Creates a new instance of the Nord Pool price source, with a custom base URL.
    /// See [NordPoolPriceSource::default] to use the default base URL.
    // Useful for integration testing.
    pub fn new_with_base_url(base_url: &str) -> Self {
        NordPoolPriceSource {
            base_url: base_url.into(),
        }
    }

    fn get_api_url(&self, area_code: DeliveryArea, date: Time) -> String {
        let url = format!(
            "{}api/DayAheadPrices?currency=NOK&market=DayAhead&deliveryArea={area_code}&date={}",
            self.base_url,
            date.format_date_iso()
        );

        url
    }
}

impl Default for NordPoolPriceSource {
    fn default() -> Self {
        NordPoolPriceSource {
            base_url: "https://dataportal-api.nordpoolgroup.com/".to_string(),
        }
    }
}

/// The interesting fields of the API response from the Nord Pool DayAhead API.
/// The fields that aren't included:
/// - updatedAt
/// - market
/// - blockPriceAggregates
/// - exchangeRate
/// - areaStates
/// - areaAverages
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
#[allow(unused)]
struct NordPoolApiResponse {
    #[serde(rename = "deliveryDateCET")]
    pub delivery_date: String,
    // TODO: Check for version mismatch
    pub version: u64,
    // TODO: Check for currency mismatch
    pub currency: String,
    pub multi_area_entries: Vec<NordPoolApiMultiAreaEntry>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct NordPoolApiMultiAreaEntry {
    pub delivery_start: DateTime<Utc>, // chrono implements serde deserialize
    pub delivery_end: DateTime<Utc>,
    pub entry_per_area: HashMap<String, f64>,
}

#[async_trait::async_trait]
impl PriceSource for NordPoolPriceSource {
    async fn pricing_data_24h(
        &self,
        start_day: Time,
        area_code: DeliveryArea,
        _exchange_rates: &CurrencyExchange,
    ) -> Result<PricingData, SourceFetchError> {
        let url = self.get_api_url(area_code, start_day);
        debug!("Nord Pool url is {url}");

        let request = HTTP_CLIENT.get(url).send().await?;
        if request.status() == StatusCode::NO_CONTENT {
            Err(SourceFetchError::MissingForDate)?
        }
        let result = request.json::<NordPoolApiResponse>().await?;
        let start = Time::parse_date_iso(&result.delivery_date);

        let mut periods = PricingData {
            delivery_area: area_code,
            entries: vec![],
            target_start: start,
            target_end: start.plus(DURATION_24HOUR), // 24h
        };

        for price in result.multi_area_entries.iter() {
            // Prices are in megawatt-hours, divide by 1000 for kilowatt-hours.
            let price_nok = price
                .entry_per_area
                .get(&area_code.to_string())
                .ok_or_else(|| SourceFetchError::MissingForArea(area_code))?
                / 1000f64;

            periods.entries.push(PriceEntry {
                start_time: Time::from(price.delivery_start),
                end_time: Time::from(price.delivery_end),
                price_nok,
            });
        }

        Ok(periods)
    }

    fn check_config(&self) -> bool {
        // The Nord Pool price source doesn't require any config, and as such the config is always valid.
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use googletest::prelude::*;

    #[gtest]
    fn test_api_url() {
        expect_that!(
            NordPoolPriceSource::default().get_api_url(
                DeliveryArea::NO1,
                Time::date(2024, 05, 04).clock(11, 54, 01)
            ),
            eq(
                "https://dataportal-api.nordpoolgroup.com/api/DayAheadPrices?currency=NOK&market=DayAhead&deliveryArea=NO1&date=2024-05-04"
            )
        );
    }

    #[gtest]
    fn test_api_url_laster_second() {
        expect_that!(
            NordPoolPriceSource::default().get_api_url(
                DeliveryArea::NO1,
                Time::date(2024, 11, 12).clock(23, 59, 59)
            ),
            eq(
                "https://dataportal-api.nordpoolgroup.com/api/DayAheadPrices?currency=NOK&market=DayAhead&deliveryArea=NO1&date=2024-11-12"
            )
        );
    }

    #[gtest]
    fn test_api_url_custom_base() {
        expect_that!(
            NordPoolPriceSource::new_with_base_url("https://example.com/").get_api_url(
                DeliveryArea::NO1,
                Time::date(2024, 05, 04).clock(11, 54, 01)
            ),
            eq(
                "https://example.com/api/DayAheadPrices?currency=NOK&market=DayAhead&deliveryArea=NO1&date=2024-05-04"
            )
        );
    }
}
