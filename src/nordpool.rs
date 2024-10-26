// https://dataportal-api.nordpoolgroup.com/api/DayAheadPrices?currency=NOK&market=DayAhead&deliveryArea=NO1&date=2024-10-25

use crate::{utils, HourPriceOutput, PriceSource};
use chrono::{DateTime, Utc};
use serde::Deserialize;
use std::{collections::HashMap, ops::Div};

#[derive(Debug)]
pub struct NordpoolPriceSource {
    pub area_code: String,
}

impl PriceSource for NordpoolPriceSource {
    async fn fetch_24hr_prices(
        &self,
        start: DateTime<Utc>,
    ) -> Result<Vec<HourPriceOutput>, Box<dyn std::error::Error + Send + Sync>> {
        let result = reqwest::get(generate_nordpool_api_url(self.area_code.clone(), start))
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

fn generate_nordpool_api_url(area: String, date: DateTime<Utc>) -> String {
    format!(
		"https://dataportal-api.nordpoolgroup.com/api/DayAheadPrices?currency=NOK&market=DayAhead&deliveryArea={area}&date={}",
		utils::datetime_to_yyyy_mm_dd(date)
	)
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
