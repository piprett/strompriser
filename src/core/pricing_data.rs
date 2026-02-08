use std::collections::HashMap;

use crate::{
    core::{delivery_area::DeliveryArea, price_source::SourceFetchError},
    utils,
};
use chrono::{DateTime, Datelike, Timelike, Utc};
use tracing::{debug, warn};

/// A time slot with a defined price.
#[derive(Debug, Clone)]
pub struct PriceEntry {
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub price_nok: f64,
}

/// Datastructure to store data returned by price sources.
#[derive(Debug, Clone)]
pub struct PricingData {
    pub entries: Vec<PriceEntry>,
    pub target_start: DateTime<Utc>,
    pub target_end: DateTime<Utc>,
    pub delivery_area: DeliveryArea,
}

impl PricingData {
    /// Returns a Vec of missing timeslots in the period starting from `target_start` and ending at `target_end`.
    pub fn missing_timeslots(&self) -> Vec<(DateTime<Utc>, DateTime<Utc>)> {
        let mut entries = self.entries.clone();
        let mut missing = Vec::new();

        entries.sort_by_key(|e| e.start_time);
        let mut current_time = self.target_start;

        for entry in entries {
            // Skip entries that are entirely before the current period
            if entry.end_time <= current_time {
                continue;
            }

            if entry.start_time > current_time {
                missing.push((current_time, entry.start_time));
                current_time = entry.start_time;
            }

            if entry.end_time > current_time {
                current_time = entry.end_time;
            }
        }

        // If time remains after the last entry, add it to missing
        if current_time < self.target_end {
            missing.push((current_time, self.target_end));
        }

        missing
    }

    // TODO: Refactor
    pub fn to_price_by_hour(&self) -> Result<Vec<f64>, SourceFetchError> {
        // Hashmap of hours, starting at 0 meaning 00:00.
        // Value is a Vec of the price entries for that hour
        let mut prices_by_hour: HashMap<u32, Vec<f64>> = HashMap::new();

        // Identify offset between UTC and local timezone delivered by Nord Pool
        let first_delivery = self.entries.first().unwrap().start_time;
        let last_delivery = self.entries.last().unwrap().start_time;
        let timezone_offset = if first_delivery.day() != last_delivery.day() {
            24 - first_delivery.hour()
        } else {
            0
        };
        debug!("Timezone offset between source timestamp and source days: {timezone_offset} hours");

        for period in &self.entries {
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
                return Err(SourceFetchError::MissingForArea(self.delivery_area));
            }

            let average = utils::round_to_decimals(utils::average_f64_vec(grouped.clone()), 2);
            debug!("Average price for hour {} is {}NOK.", index, average,);
            hours.push(average);
        }

        Ok(hours)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;
    use googletest::prelude::*;

    /// Utility function for testing. Creates a PricingData with the supplied entries.
    /// Assumes that there are entries, and that they are sorted chronologically by start_time.
    fn create_pricing_data(entries: Vec<PriceEntry>) -> PricingData {
        PricingData {
            target_start: entries.first().unwrap().start_time,
            target_end: entries.last().unwrap().end_time,
            delivery_area: DeliveryArea::NO3,
            entries,
        }
    }

    #[gtest]
    fn test_missing_timeslots_no_entries() {
        let start = Utc.with_ymd_and_hms(2025, 10, 17, 00, 00, 00).unwrap();
        let end = Utc.with_ymd_and_hms(2025, 10, 18, 00, 00, 00).unwrap();
        let pricing_data = PricingData {
            delivery_area: DeliveryArea::NO5,
            entries: vec![],
            target_start: start,
            target_end: end,
        };

        expect_that!(pricing_data.missing_timeslots(), eq(&vec![(start, end)]));
    }

    #[gtest]
    fn test_missing_timeslots_missing_middle() {
        let pricing_data = create_pricing_data(vec![
            PriceEntry {
                price_nok: 1.2,
                start_time: Utc.with_ymd_and_hms(2025, 10, 17, 13, 00, 00).unwrap(),
                end_time: Utc.with_ymd_and_hms(2025, 10, 17, 14, 40, 00).unwrap(),
            },
            PriceEntry {
                price_nok: 1.2,
                start_time: Utc.with_ymd_and_hms(2025, 10, 17, 15, 00, 00).unwrap(),
                end_time: Utc.with_ymd_and_hms(2025, 10, 17, 16, 00, 00).unwrap(),
            },
        ]);

        expect_that!(
            pricing_data.missing_timeslots(),
            eq(&vec![(
                Utc.with_ymd_and_hms(2025, 10, 17, 14, 40, 00).unwrap(),
                Utc.with_ymd_and_hms(2025, 10, 17, 15, 00, 00).unwrap()
            )])
        );
    }

    #[gtest]
    fn test_missing_timeslots_missing_start() {
        let pricing_data = PricingData {
            entries: vec![PriceEntry {
                price_nok: 1.2,
                start_time: Utc.with_ymd_and_hms(2025, 10, 17, 13, 15, 00).unwrap(),
                end_time: Utc.with_ymd_and_hms(2025, 10, 17, 14, 40, 00).unwrap(),
            }],
            target_start: Utc.with_ymd_and_hms(2025, 10, 17, 12, 00, 00).unwrap(),
            target_end: Utc.with_ymd_and_hms(2025, 10, 17, 14, 40, 00).unwrap(),
            delivery_area: DeliveryArea::NO5,
        };

        expect_that!(
            pricing_data.missing_timeslots(),
            eq(&vec![(
                Utc.with_ymd_and_hms(2025, 10, 17, 12, 00, 00).unwrap(),
                Utc.with_ymd_and_hms(2025, 10, 17, 13, 15, 00).unwrap()
            )])
        );
    }

    #[gtest]
    fn test_missing_timeslots_missing_start_and_end() {
        let pricing_data = PricingData {
            entries: vec![PriceEntry {
                price_nok: 1.2,
                start_time: Utc.with_ymd_and_hms(2025, 10, 17, 13, 15, 00).unwrap(),
                end_time: Utc.with_ymd_and_hms(2025, 10, 17, 14, 40, 00).unwrap(),
            }],
            target_start: Utc.with_ymd_and_hms(2025, 10, 17, 12, 00, 00).unwrap(),
            target_end: Utc.with_ymd_and_hms(2025, 10, 17, 15, 00, 00).unwrap(),
            delivery_area: DeliveryArea::NO5,
        };

        expect_that!(
            pricing_data.missing_timeslots(),
            eq(&vec![
                (
                    Utc.with_ymd_and_hms(2025, 10, 17, 12, 00, 00).unwrap(),
                    Utc.with_ymd_and_hms(2025, 10, 17, 13, 15, 00).unwrap()
                ),
                (
                    Utc.with_ymd_and_hms(2025, 10, 17, 14, 40, 00).unwrap(),
                    Utc.with_ymd_and_hms(2025, 10, 17, 15, 00, 00).unwrap()
                )
            ])
        );
    }

    #[gtest]
    fn test_missing_timeslots_missing_two_middle() {
        // 13:00 - 14:00
        // 15:45 - 17:00
        // 17:15 - 18:00
        let pricing_data = create_pricing_data(vec![
            PriceEntry {
                price_nok: 0.8,
                start_time: Utc.with_ymd_and_hms(2025, 10, 17, 13, 00, 00).unwrap(),
                end_time: Utc.with_ymd_and_hms(2025, 10, 17, 14, 00, 00).unwrap(),
            },
            PriceEntry {
                price_nok: 0.9,
                start_time: Utc.with_ymd_and_hms(2025, 10, 17, 15, 45, 00).unwrap(),
                end_time: Utc.with_ymd_and_hms(2025, 10, 17, 17, 00, 00).unwrap(),
            },
            PriceEntry {
                price_nok: 0.75,
                start_time: Utc.with_ymd_and_hms(2025, 10, 17, 17, 15, 00).unwrap(),
                end_time: Utc.with_ymd_and_hms(2025, 10, 17, 18, 00, 00).unwrap(),
            },
        ]);

        // Missing 14:00 - 15:45
        // Missing 17:00 - 17:15
        expect_that!(
            pricing_data.missing_timeslots(),
            eq(&vec![
                (
                    Utc.with_ymd_and_hms(2025, 10, 17, 14, 00, 00).unwrap(),
                    Utc.with_ymd_and_hms(2025, 10, 17, 15, 45, 00).unwrap()
                ),
                (
                    Utc.with_ymd_and_hms(2025, 10, 17, 17, 00, 00).unwrap(),
                    Utc.with_ymd_and_hms(2025, 10, 17, 17, 15, 00).unwrap()
                )
            ])
        );
    }
}
