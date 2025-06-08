use chrono::{DateTime, Utc};
use thiserror::Error;

pub mod entsoe;
pub mod nordpool;

#[derive(Error, Debug)]
pub enum SourceError {
    #[error("Generic HTTP request failure")]
    GenericRequestFailure(#[from] reqwest::Error),

    #[error("Unable to deserialize data from API")]
    DeserializationError(#[from] serde_json::Error),

    #[error("Missing datapoints")]
    MissingDatapoints,
}

#[derive(Debug)]
pub struct HourPriceOutput {
    pub hour_index: u32,
    pub start_time: DateTime<Utc>,
    pub price_nok: Option<f64>,
}

pub trait PriceSource {
    /// Fetches prices for the day of the datetime, from midnight to midnight of the next day.
    /// This totals 24 hours, and thus there are 24 entries in the resulting vec.
    ///
    /// Using async traits is generally considered bad practice, but it's fine since this is a
    /// program not a library. Consider using `async-trait` crate in the future.
    #[allow(async_fn_in_trait)]
    async fn fetch_24hr_prices(
        &self,
        start_day: DateTime<Utc>,
    ) -> Result<Vec<HourPriceOutput>, SourceError>;
}
