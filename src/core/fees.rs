use chrono::{DateTime, Datelike, Timelike, Utc};
use chrono_tz::Europe::Oslo;

#[derive(PartialEq, Debug)]
pub enum EnergyTax {
    Day,
    Night,
}

impl EnergyTax {
    pub fn get_price(self) -> f64 {
        match self {
            EnergyTax::Day => 0.54,
            EnergyTax::Night => 0.39,
        }
    }

    pub fn from_datetime(datetime_utc: DateTime<Utc>) -> Self {
        // Convert from UTC to Europe/Oslo since the energy tax is based on local time
        let datetime_oslo = datetime_utc.with_timezone(&Oslo);

        match datetime_oslo.weekday() {
            chrono::Weekday::Sat | chrono::Weekday::Sun => EnergyTax::Night,
            _ => {
                // 06.00 → 22.00
                if datetime_oslo.hour() >= 6 && datetime_oslo.hour() <= 21 {
                    EnergyTax::Day
                } else {
                    EnergyTax::Night
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;
    use googletest::prelude::*;

    #[gtest]
    fn test_energy_tax_saturday_is_night() {
        expect_that!(
            EnergyTax::from_datetime(
                Oslo.with_ymd_and_hms(2025, 10, 18, 23, 58, 11)
                    .unwrap()
                    .to_utc()
            ),
            eq(&EnergyTax::Night)
        );
        expect_that!(
            EnergyTax::from_datetime(
                Oslo.with_ymd_and_hms(2025, 10, 18, 13, 58, 11)
                    .unwrap()
                    .to_utc()
            ),
            eq(&EnergyTax::Night)
        );
    }

    #[gtest]
    fn test_energy_tax_sunday_is_night() {
        expect_that!(
            EnergyTax::from_datetime(
                Oslo.with_ymd_and_hms(2025, 10, 19, 11, 2, 1)
                    .unwrap()
                    .to_utc()
            ),
            eq(&EnergyTax::Night)
        );
        expect_that!(
            EnergyTax::from_datetime(
                Oslo.with_ymd_and_hms(2025, 10, 19, 23, 2, 1)
                    .unwrap()
                    .to_utc()
            ),
            eq(&EnergyTax::Night)
        );
    }

    #[gtest]
    fn test_energy_tax_night_is_night() {
        expect_that!(
            EnergyTax::from_datetime(
                Oslo.with_ymd_and_hms(2025, 10, 17, 2, 30, 1)
                    .unwrap()
                    .to_utc()
            ),
            eq(&EnergyTax::Night)
        );
    }

    #[gtest]
    fn test_energy_tax_midnight_is_night() {
        expect_that!(
            EnergyTax::from_datetime(
                Oslo.with_ymd_and_hms(2025, 10, 17, 23, 59, 59)
                    .unwrap()
                    .to_utc()
            ),
            eq(&EnergyTax::Night)
        );
    }

    #[gtest]
    fn test_energy_tax_evening_is_day() {
        expect_that!(
            EnergyTax::from_datetime(
                Oslo.with_ymd_and_hms(2025, 10, 17, 21, 59, 59)
                    .unwrap()
                    .to_utc()
            ),
            eq(&EnergyTax::Day)
        );
    }

    #[gtest]
    fn test_energy_tax_noon_is_day() {
        expect_that!(
            EnergyTax::from_datetime(
                Oslo.with_ymd_and_hms(2025, 10, 17, 12, 23, 23)
                    .unwrap()
                    .to_utc()
            ),
            eq(&EnergyTax::Day)
        );
    }

    #[gtest]
    fn test_energy_tax_converts_to_norway_tz() {
        // 06:00 Europe/Oslo starts day time

        expect_that!(
            EnergyTax::from_datetime(Utc.with_ymd_and_hms(2025, 10, 17, 05, 00, 00).unwrap()),
            eq(&EnergyTax::Day)
        );
        expect_that!(
            EnergyTax::from_datetime(
                Oslo.with_ymd_and_hms(2025, 10, 17, 06, 00, 00)
                    .unwrap()
                    .to_utc()
            ),
            eq(&EnergyTax::Day)
        );
    }
}
