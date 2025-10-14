use crate::sources::{PriceEntry, PricePeriods, PriceSource, SourceError};
use crate::utils;
use chrono::{DateTime, Utc};
use reqwest::StatusCode;
use serde::Deserialize;
use std::collections::HashMap;
use tracing::debug;

#[derive(Debug)]
pub struct NordpoolPriceSource {}

/// The interesting fields of the API response from the NordPool DayAhead API.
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
struct NordpoolApiResponse {
    #[serde(rename = "deliveryDateCET")]
    pub delivery_date: String,
    // TODO: Check for version mismatch
    pub version: u64,
    // TODO: Check for currency mismatch
    pub currency: String,
    pub multi_area_entries: Vec<NordpoolApiMultiAreaEntry>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct NordpoolApiMultiAreaEntry {
    pub delivery_start: DateTime<Utc>,
    pub delivery_end: DateTime<Utc>,
    pub entry_per_area: HashMap<String, f64>,
}

#[async_trait::async_trait]
impl PriceSource for NordpoolPriceSource {
    async fn price_periods_24h(
        &self,
        start_day: DateTime<Utc>,
        area_code: &str,
    ) -> Result<PricePeriods, SourceError> {
        let request = reqwest::get(get_api_url(area_code, start_day)).await?;
        if request.status() == StatusCode::NO_CONTENT {
            Err(SourceError::MissingForDate)?
        }
        let result = request.json::<NordpoolApiResponse>().await?;

        let mut periods = PricePeriods::default();

        for price in result.multi_area_entries.iter() {
            // Prices are in megawatt-hours, divide by 1000 for kilowatt-hours.
            let price_nok = price
                .entry_per_area
                .get(area_code)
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

    fn name(&self) -> String {
        "Nordpool".to_string()
    }

    fn check_config(&self) -> bool {
        // Nordpool doesn't require any config, and as such the config is always valid.
        true
    }
}

fn get_api_url(area_code: &str, date: DateTime<Utc>) -> String {
    let url = format!(
        "https://dataportal-api.nordpoolgroup.com/api/DayAheadPrices?currency=NOK&market=DayAhead&deliveryArea={area_code}&date={}",
        utils::datetime_to_yyyy_mm_dd(date)
    );

    debug!("Nordpool url is {url}");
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
                "NO1",
                Utc.with_ymd_and_hms(2024, 05, 04, 11, 54, 01).unwrap()
            ),
            eq(
                "https://dataportal-api.nordpoolgroup.com/api/DayAheadPrices?currency=NOK&market=DayAhead&deliveryArea=NO1&date=2024-05-04"
            )
        );
    }
}
