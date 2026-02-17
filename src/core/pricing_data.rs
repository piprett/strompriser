use crate::{
    core::{delivery_area::DeliveryArea, price_source::SourceFetchError, time::Time},
    utils,
};
use std::collections::HashMap;
use tracing::{debug, warn};

/// A time slot with a defined price.
#[derive(Debug, Clone)]
pub struct PriceEntry {
    pub start_time: Time,
    pub end_time: Time,
    pub price_nok: f64,
}

/// Datastructure to store data returned by price sources.
#[derive(Debug, Clone)]
pub struct PricingData {
    pub entries: Vec<PriceEntry>,
    pub target_start: Time,
    pub target_end: Time,
    pub delivery_area: DeliveryArea,
}

impl PricingData {
    /// Returns a Vec of missing timeslots in the period starting from `target_start` and ending at `target_end`.
    pub fn missing_timeslots(&self) -> Vec<(Time, Time)> {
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

    pub fn to_price_by_hour(&self) -> Result<Vec<f64>, SourceFetchError> {
        // Hashmap of hours, starting at 0 meaning 00:00.
        // Value is a Vec of the price entries for that hour
        let mut prices_by_hour: HashMap<u32, Vec<f64>> = HashMap::new();
        for period in &self.entries {
            let between = period.start_time.hours_between(&period.end_time);

            for hour in between {
                // TODO: this looks sketchy
                let day = (hour.diff(&self.target_start).as_secs_f32() / 60.0 / 60.0 / 24.0).floor()
                    as u32;
                let index = hour.get_hour() + 24 * day;

                debug!(
                    "Pushing price {} for source hour {}, index {index}",
                    period.price_nok,
                    hour.get_hour()
                );

                prices_by_hour
                    .entry(index)
                    .or_default()
                    .push(period.price_nok);
            }
        }

        let mut hours: Vec<f64> = vec![];

        if prices_by_hour.len() != 24 {
            // TODO: No longer relevant
            warn!(
                "Unexpected: prices grouped by hour has incorrect length (expected 24, got {})",
                prices_by_hour.len()
            );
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
        let start = Time::date(2025, 10, 17).clock(00, 00, 00);
        let end = Time::date(2025, 10, 18).clock(00, 00, 00);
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
                start_time: Time::date(2025, 10, 17).clock(13, 00, 00),
                end_time: Time::date(2025, 10, 17).clock(14, 40, 00),
            },
            PriceEntry {
                price_nok: 1.2,
                start_time: Time::date(2025, 10, 17).clock(15, 00, 00),
                end_time: Time::date(2025, 10, 17).clock(16, 00, 00),
            },
        ]);

        expect_that!(
            pricing_data.missing_timeslots(),
            eq(&vec![(
                Time::date(2025, 10, 17).clock(14, 40, 00),
                Time::date(2025, 10, 17).clock(15, 00, 00)
            )])
        );
    }

    #[gtest]
    fn test_missing_timeslots_missing_start() {
        let pricing_data = PricingData {
            entries: vec![PriceEntry {
                price_nok: 1.2,
                start_time: Time::date(2025, 10, 17).clock(13, 15, 00),
                end_time: Time::date(2025, 10, 17).clock(14, 40, 00),
            }],
            target_start: Time::date(2025, 10, 17).clock(12, 00, 00),
            target_end: Time::date(2025, 10, 17).clock(14, 40, 00),
            delivery_area: DeliveryArea::NO5,
        };

        expect_that!(
            pricing_data.missing_timeslots(),
            eq(&vec![(
                Time::date(2025, 10, 17).clock(12, 00, 00),
                Time::date(2025, 10, 17).clock(13, 15, 00)
            )])
        );
    }

    #[gtest]
    fn test_missing_timeslots_missing_start_and_end() {
        let pricing_data = PricingData {
            entries: vec![PriceEntry {
                price_nok: 1.2,
                start_time: Time::date(2025, 10, 17).clock(13, 15, 00),
                end_time: Time::date(2025, 10, 17).clock(14, 40, 00),
            }],
            target_start: Time::date(2025, 10, 17).clock(12, 00, 00),
            target_end: Time::date(2025, 10, 17).clock(15, 00, 00),
            delivery_area: DeliveryArea::NO5,
        };

        expect_that!(
            pricing_data.missing_timeslots(),
            eq(&vec![
                (
                    Time::date(2025, 10, 17).clock(12, 00, 00),
                    Time::date(2025, 10, 17).clock(13, 15, 00)
                ),
                (
                    Time::date(2025, 10, 17).clock(14, 40, 00),
                    Time::date(2025, 10, 17).clock(15, 00, 00)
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
                start_time: Time::date(2025, 10, 17).clock(13, 00, 00),
                end_time: Time::date(2025, 10, 17).clock(14, 00, 00),
            },
            PriceEntry {
                price_nok: 0.9,
                start_time: Time::date(2025, 10, 17).clock(15, 45, 00),
                end_time: Time::date(2025, 10, 17).clock(17, 00, 00),
            },
            PriceEntry {
                price_nok: 0.75,
                start_time: Time::date(2025, 10, 17).clock(17, 15, 00),
                end_time: Time::date(2025, 10, 17).clock(18, 00, 00),
            },
        ]);

        // Missing 14:00 - 15:45
        // Missing 17:00 - 17:15
        expect_that!(
            pricing_data.missing_timeslots(),
            eq(&vec![
                (
                    Time::date(2025, 10, 17).clock(14, 00, 00),
                    Time::date(2025, 10, 17).clock(15, 45, 00)
                ),
                (
                    Time::date(2025, 10, 17).clock(17, 00, 00),
                    Time::date(2025, 10, 17).clock(17, 15, 00)
                )
            ])
        );
    }
}
