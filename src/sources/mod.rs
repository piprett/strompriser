use crate::energy_tax::EnergyTax;
use crate::utils;
use chrono::{DateTime, Duration, Timelike, Utc};
use std::collections::HashMap;
use thiserror::Error;

pub mod entsoe;
pub mod nordpool;

#[derive(Error, Debug)]
pub enum SourceError {
    #[error("Generic HTTP request failure")]
    GenericRequestFailure(#[from] reqwest::Error),

    #[error("Unable to deserialize data from API")]
    DeserializationError(#[from] serde_json::Error),

    #[error("Missing data for specified area code")]
    MissingForArea,
}

#[derive(Debug, Clone)]
pub struct PriceEntry {
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub price_nok: f64,
}

impl PriceEntry {
    pub fn taxify_mut(&mut self) {
        self.price_nok *= 1.25; // 25% moms
        self.price_nok += EnergyTax::from_datetime(self.start_time).get_price();
        self.price_nok = utils::round_to_decimals(self.price_nok, 3);
    }
}

#[derive(Default)]
pub struct PricePeriods(Vec<PriceEntry>);

impl PricePeriods {
    pub fn to_price_by_hour(&self) -> Result<Vec<f64>, SourceError> {
        // Hashmap of hours, starting at 0 meaning 00:00.
        // Value is a Vec of the price entries for that hour
        let mut prices_by_hour: HashMap<u32, Vec<f64>> = HashMap::new();

        for period in &self.0 {
            let between = utils::hours_between(&period.start_time, &period.end_time);

            for hour in between {
                prices_by_hour
                    .entry(hour.hour())
                    .or_insert_with(Vec::<f64>::new)
                    .push(period.price_nok);
            }
        }

        let mut hours: Vec<f64> = vec![];

        // FIXME: Numberical for loop since hashmap doesn't guarantee order
        for (_, grouped_prices) in prices_by_hour {
            if grouped_prices.is_empty() {
                return Err(SourceError::MissingForArea);
            }

            hours.push(utils::average_f64_vec(grouped_prices));
        }

        Ok(hours)
    }

    pub fn taxify_mut(&mut self) {
        self.0.iter_mut().for_each(|v| v.taxify_mut());
    }

    /// Checks if every timeslot in the 24h period, is accounted for.
    pub fn is_complete(&self, start: DateTime<Utc>) -> bool {
        let mut entries = self.0.clone();
        if entries.is_empty() {
            return false;
        }

        entries.sort_by_key(|e| e.start_time);

        let end = start + Duration::hours(24);
        let mut current_time = start;

        for entry in entries {
            if entry.start_time != current_time {
                return false;
            }
            if entry.end_time <= entry.start_time {
                return false;
            }
            current_time = entry.end_time;
        }

        current_time == start
    }
}

pub trait PriceSource {
    /// Fetches price periods for the day of the datetime, from midnight to midnight of the next day.
    ///
    /// Using async traits is generally considered bad practice, but it's fine since this is a
    /// program not a library. Consider using `async-trait` crate in the future.
    #[allow(async_fn_in_trait)]
    /// Fetches price periods for the day of the datetime, from midnight to midnight of the next day.
    async fn price_periods_24h(
        &self,
        start_day: DateTime<Utc>,
    ) -> Result<PricePeriods, SourceError>;
}
