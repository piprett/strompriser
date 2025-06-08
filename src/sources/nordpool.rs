// https://dataportal-api.nordpoolgroup.com/api/DayAheadPrices?currency=NOK&market=DayAhead&deliveryArea=NO1&date=2024-10-25

use crate::sources::{HourPriceOutput, PriceSource, SourceError};
use crate::utils;
use chrono::{DateTime, Utc};
use serde::Deserialize;
use std::{collections::HashMap, ops::Div};

#[derive(Debug)]
pub struct NordpoolPriceSource {
    pub area_code: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct NordpoolApiResponse {
    #[serde(rename = "deliveryDateCET")]
    pub delivery_date: String,
    pub version: u64,
    pub updated_at: DateTime<Utc>,
    pub multi_area_entries: Vec<NordpoolApiMultiAreaEntry>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct NordpoolApiMultiAreaEntry {
    pub delivery_start: DateTime<Utc>,
    pub delivery_end: DateTime<Utc>,
    pub entry_per_area: HashMap<String, f64>,
}

impl PriceSource for NordpoolPriceSource {
    async fn fetch_24hr_prices(
        &self,
        start_day: DateTime<Utc>,
    ) -> Result<Vec<HourPriceOutput>, SourceError> {
        let result = reqwest::get(get_api_url(&self.area_code, start_day))
            .await?
            .json::<NordpoolApiResponse>()
            .await?;

        let mut output: Vec<HourPriceOutput> = vec![];

        for (index, price) in result.multi_area_entries.iter().enumerate() {
            // todo: check index vs period start and end

            output.push(HourPriceOutput {
                hour_index: index as u32,
                price_nok: Some(
                    price
                        .entry_per_area
                        .get(&self.area_code)
                        .expect("Price for area not found")
                        .div(1000_f64),
                ),
                start_time: price.delivery_start,
            });
        }

        Ok(output)
    }
}

fn get_api_url(area_code: &str, date: DateTime<Utc>) -> String {
    format!(
        "https://dataportal-api.nordpoolgroup.com/api/DayAheadPrices?currency=NOK&market=DayAhead&deliveryArea={area_code}&date={}",
        utils::datetime_to_yyyy_mm_dd(date)
    )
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
