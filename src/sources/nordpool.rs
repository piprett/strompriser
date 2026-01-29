use crate::core::http_client::HTTP_CLIENT;
use crate::sources::{DeliveryArea, PriceEntry, PricePeriods, PriceSource, SourceError};
use crate::utils;
use chrono::{DateTime, Utc};
use reqwest::StatusCode;
use serde::Deserialize;
use std::collections::HashMap;
use tracing::debug;

#[derive(Debug)]
pub struct NordPoolPriceSource {}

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
    pub delivery_start: DateTime<Utc>,
    pub delivery_end: DateTime<Utc>,
    pub entry_per_area: HashMap<String, f64>,
}

#[async_trait::async_trait]
impl PriceSource for NordPoolPriceSource {
    async fn price_periods_24h(
        &self,
        start_day: DateTime<Utc>,
        area_code: DeliveryArea,
    ) -> Result<PricePeriods, SourceError> {
        let url = get_api_url(area_code, start_day);
        debug!("Nord Pool url is {url}");

        let request = HTTP_CLIENT.get(url).send().await?;
        if request.status() == StatusCode::NO_CONTENT {
            Err(SourceError::MissingForDate)?
        }
        let result = request.json::<NordPoolApiResponse>().await?;

        let mut periods = PricePeriods::default();

        for price in result.multi_area_entries.iter() {
            // Prices are in megawatt-hours, divide by 1000 for kilowatt-hours.
            let price_nok = price
                .entry_per_area
                .get(&area_code.to_string())
                .ok_or(SourceError::MissingForArea)?
                / 1000f64;

            periods.0.push(PriceEntry {
                start_time: price.delivery_start,
                end_time: price.delivery_end,
                price_nok,
            });
        }

        Ok(periods)
    }

    fn check_config(&self) -> bool {
        // Nord Pool fetcher doesn't require any config, and as such the config is always valid.
        true
    }
}

fn get_api_url(area_code: DeliveryArea, date: DateTime<Utc>) -> String {
    let url = format!(
        "https://dataportal-api.nordpoolgroup.com/api/DayAheadPrices?currency=NOK&market=DayAhead&deliveryArea={area_code}&date={}",
        utils::datetime_to_yyyy_mm_dd(date)
    );

    url
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;
    use googletest::prelude::*;

    #[gtest]
    fn test_api_url() {
        expect_that!(
            get_api_url(
                DeliveryArea::NO1,
                Utc.with_ymd_and_hms(2024, 05, 04, 11, 54, 01).unwrap()
            ),
            eq(
                "https://dataportal-api.nordpoolgroup.com/api/DayAheadPrices?currency=NOK&market=DayAhead&deliveryArea=NO1&date=2024-05-04"
            )
        );
    }
}
