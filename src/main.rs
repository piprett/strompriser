pub mod nordpool;
pub mod utils;
use chrono::{DateTime, Utc};
use dotenvy::dotenv;
use nordpool::NordpoolPriceSource;
use serde::Serialize;

#[tokio::main]
async fn main() {
    let _ = dotenv();
    let prices = fetch_prices().await;
}

#[derive(Debug, Serialize)]
struct MqttPricesOutput {
    /// Starting date of format YYYY-MM-DD.
    /// First hour of the day is the first hour in prices vector.
    pub day1: String,

    /// Ending date of format YYYY-MM-DD.
    /// Last hour of the day in UTC is the last element in the prices vector.
    pub day2: String,

    /// Vector containing exactly 48 floats representing NOK price of the hear.
    /// First entry is 00:00 → 01:00 during UTC based on day1
    pub prices: Vec<f64>,
}

/// Fetches prices from Nordpool, and fills with Entso-e if needed.
/// In the case of both datasources missing an hour, take the average between previous and next filled hour.
async fn fetch_prices() -> Option<MqttPricesOutput> {
    let price_sources = vec![NordpoolPriceSource {
        area_code: "NO2".into(),
    }];

    let (start, end) = utils::get_dates();

    for price_source in price_sources {
        price_source.fetch_24hr_prices(start).await;
    }

    None
    // let nordpool_data = nordpool::fetch_nordpool_day_ahead().await;
}

#[derive(Debug)]
pub struct HourPriceOutput {
    hour: u32,
    price_nok: Option<f64>,
}

pub trait PriceSource {
    async fn fetch_24hr_prices(
        self,
        start: DateTime<Utc>,
    ) -> Result<Vec<HourPriceOutput>, Box<dyn std::error::Error + Send + Sync>>;
}
