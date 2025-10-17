use crate::energy_tax::EnergyTax;
use crate::utils;
use async_trait::async_trait;
use chrono::{DateTime, Datelike, Duration, Timelike, Utc};
use serde::Deserialize;
use std::{collections::HashMap, fmt::Display};
use thiserror::Error;
use tracing::{debug, warn};

pub mod nordpool;

#[derive(Error, Debug)]
pub enum SourceError {
    #[error("Generic HTTP request failure")]
    GenericRequestFailure(#[from] reqwest::Error),

    #[error("Unable to deserialize data from API")]
    DeserializationError(#[from] serde_json::Error),

    #[error("Missing data for specified area code")]
    MissingForArea,

    #[error("No data for requested time")]
    MissingForDate,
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
    }
}

#[derive(Default, Debug)]
pub struct PricePeriods(Vec<PriceEntry>);

impl PricePeriods {
    pub fn to_price_by_hour(&self) -> Result<Vec<f64>, SourceError> {
        // Hashmap of hours, starting at 0 meaning 00:00.
        // Value is a Vec of the price entries for that hour
        let mut prices_by_hour: HashMap<u32, Vec<f64>> = HashMap::new();

        // Identify offset between UTC and local timezone delivered by Nordpool
        let first_delivery = self.0.first().unwrap().start_time;
        let last_delivery = self.0.last().unwrap().start_time;
        let timezone_offset = if first_delivery.day() != last_delivery.day() {
            24 - first_delivery.hour()
        } else {
            0
        };
        debug!("Timezone offset between source timestamp and source days: {timezone_offset} hours");

        for period in &self.0 {
            let between = utils::hours_between(&period.start_time, &period.end_time);

            for hour in between {
                let mut index = hour.hour() + timezone_offset;
                if index >= 24 {
                    index -= 24;
                }

                debug!(
                    "Pushing price {} for source hour {}, index {index}",
                    period.price_nok,
                    hour.hour()
                );

                prices_by_hour
                    .entry(index)
                    .or_default()
                    .push(period.price_nok);
            }
        }

        let mut hours: Vec<f64> = vec![];

        if prices_by_hour.len() != 24 {
            warn!("Unexpected: prices grouped by hour does not have 24 entries");
        }

        for index in 0..prices_by_hour.len() {
            let grouped = prices_by_hour
                .get(&(index as u32))
                .expect("Unable to get grouped price for hour");

            if grouped.is_empty() {
                return Err(SourceError::MissingForArea);
            }

            let average = utils::round_to_decimals(utils::average_f64_vec(grouped.clone()), 2);
            debug!("Average price for hour {} is {}NOK.", index, average,);
            hours.push(average);
        }

        Ok(hours)
    }

    pub fn taxify_mut(&mut self) {
        self.0.iter_mut().for_each(|v| v.taxify_mut());
    }

    /// Returns the list of missing timeslots in the 24h period starting from `start`.
    /// If [Option::None] is returned, the time period is complete.
    pub fn missing_timeslots(&self) -> Option<Vec<(DateTime<Utc>, DateTime<Utc>)>> {
        let mut entries = self.0.clone();
        let mut missing = Vec::new();

        if entries.is_empty() {
            // We don't know when it is supposed to start, so we can't add it to the Vec.
            // This will still return an [Option::Some], so it should consider the data faulty.
            return Some(missing);
        }

        entries.sort_by_key(|e| e.start_time);
        // We can safely unwrap, since we already checked if ::is_empty()
        let start = entries.first().unwrap().start_time;

        let mut current_time = start;
        let end = start + Duration::hours(24);

        for entry in entries {
            // Skip entries that are entirely before the current window
            if entry.end_time <= current_time {
                continue;
            }

            // If there's a gap between current time and entry's start, record it
            if entry.start_time > current_time {
                missing.push((current_time, entry.start_time));
                current_time = entry.start_time;
            }

            // Extend current_time to entry's end_time if it's beyond
            if entry.end_time > current_time {
                current_time = entry.end_time;
            }
        }

        // If time remains after the last entry, add it to missing
        if current_time < end {
            missing.push((current_time, end));
        }

        if missing.is_empty() {
            return None;
        }

        Some(missing)
    }
}

#[async_trait]
pub trait PriceSource: Send + Sync {
    /// Fetches price periods for the day of the datetime, from midnight to midnight of the next day.
    async fn price_periods_24h(
        &self,
        start_day: DateTime<Utc>,
        area_code: &DeliveryArea,
    ) -> Result<PricePeriods, SourceError>;

    /// Validates if the source configuration is valid.
    /// This may for example check if an API was provided and works.
    fn check_config(&self) -> bool;
}

pub struct PriceSourceContainer {
    pub source: Box<dyn PriceSource>,
    pub failed_at: Option<DateTime<Utc>>,
    pub name: &'static str,
}

impl PriceSourceContainer {
    pub fn new(name: &'static str, source: Box<dyn PriceSource>) -> Self {
        Self {
            source: source,
            name,
            failed_at: None,
        }
    }
}

#[derive(Deserialize)]
pub enum DeliveryArea {
    NO1,
    NO2,
    NO3,
    NO4,
    NO5,
}

impl Display for DeliveryArea {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            DeliveryArea::NO1 => "NO1",
            DeliveryArea::NO2 => "NO2",
            DeliveryArea::NO3 => "NO3",
            DeliveryArea::NO4 => "NO4",
            DeliveryArea::NO5 => "NO5",
        })
    }
}
