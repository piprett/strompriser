use crate::core::delivery_area::DeliveryArea;
use chrono::{DateTime, Datelike, Timelike, Utc, Weekday};
use chrono_tz::Europe::Oslo;

// As of 2026, 0,0713NOK/kWh (7,13 cents)
const CONSUMPTION_TAX: f64 = 0.0713;
// 25% VAT on everything including other fees → 1.25 × price
const VAT_MULTIPLIER: f64 = 1.25;

// "Energiledd"
#[derive(PartialEq, Debug)]
pub enum EnergyTax {
    Day,
    Night,
}

impl EnergyTax {
    pub fn get_price(self) -> f64 {
        // As of 2026, without VAT
        match self {
            EnergyTax::Day => 0.256,
            EnergyTax::Night => 0.136,
        }
    }

    pub fn from_datetime(datetime_utc: DateTime<Utc>) -> Self {
        // Convert from UTC to Europe/Oslo since the energy tax is based on local time
        let datetime_oslo = datetime_utc.with_timezone(&Oslo);

        // Weekends are always considered "night"
        let weekday = datetime_oslo.weekday();
        if weekday == Weekday::Sat || weekday == Weekday::Sun {
            return EnergyTax::Night;
        }

        // TODO: Holidays (piprett/strompriser#2)

        // 06.00 → 22.00
        if datetime_oslo.hour() >= 6 && datetime_oslo.hour() <= 21 {
            EnergyTax::Day
        } else {
            EnergyTax::Night
        }
    }
}

impl crate::sources::PriceEntry {
    pub fn add_fees_mut(&mut self, delivery_area: &DeliveryArea) {
        self.price_nok += CONSUMPTION_TAX;
        self.price_nok += EnergyTax::from_datetime(self.start_time).get_price();

        // NO4 is exempt VAT
        if *delivery_area != DeliveryArea::NO4 {
            self.price_nok *= VAT_MULTIPLIER;
        }
    }
}

impl crate::sources::PricePeriods {
    pub fn add_fees_mut(&mut self, delivery_area: &DeliveryArea) {
        self.0
            .iter_mut()
            .for_each(|v| v.add_fees_mut(delivery_area));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sources::{PriceEntry, PricePeriods};
    use chrono::TimeZone;
    use googletest::prelude::*;

    #[gtest]
    fn test_fees_increase_price() {
        let mut entry = PriceEntry {
            price_nok: 1.2,
            start_time: Utc.with_ymd_and_hms(2025, 10, 17, 13, 00, 00).unwrap(),
            end_time: Utc.with_ymd_and_hms(2025, 10, 17, 14, 00, 00).unwrap(),
        };

        entry.add_fees_mut(&DeliveryArea::NO2);

        expect_that!(entry.price_nok, gt(1.2 + CONSUMPTION_TAX));
    }

    #[gtest]
    fn test_fees_lower_in_only_no4() {
        let mut entry_no1 = PriceEntry {
            price_nok: 1.2,
            start_time: Utc.with_ymd_and_hms(2025, 10, 17, 13, 00, 00).unwrap(),
            end_time: Utc.with_ymd_and_hms(2025, 10, 17, 14, 00, 00).unwrap(),
        };
        let mut entry_no2 = entry_no1.clone();
        let mut entry_no3 = entry_no1.clone();
        let mut entry_no4 = entry_no1.clone();
        let mut entry_no5 = entry_no1.clone();

        entry_no1.add_fees_mut(&DeliveryArea::NO1);
        entry_no2.add_fees_mut(&DeliveryArea::NO2);
        entry_no3.add_fees_mut(&DeliveryArea::NO3);
        entry_no4.add_fees_mut(&DeliveryArea::NO4);
        entry_no5.add_fees_mut(&DeliveryArea::NO5);

        // NO1 == NO2 == NO3 == NO5
        expect_that!(entry_no2.price_nok, eq(entry_no1.price_nok));
        expect_that!(entry_no3.price_nok, eq(entry_no1.price_nok));
        expect_that!(entry_no5.price_nok, eq(entry_no1.price_nok));

        expect_that!(entry_no4.price_nok, lt(entry_no1.price_nok));
        expect_that!(entry_no4.price_nok, gt(1.2 + CONSUMPTION_TAX));
    }

    #[gtest]
    fn test_fees_lower_during_night() {
        let mut day = PriceEntry {
            price_nok: 1.2,
            start_time: Utc.with_ymd_and_hms(2025, 10, 17, 13, 00, 00).unwrap(),
            end_time: Utc.with_ymd_and_hms(2025, 10, 17, 14, 00, 00).unwrap(),
        };
        let mut night = PriceEntry {
            price_nok: 1.2,
            start_time: Utc.with_ymd_and_hms(2025, 10, 17, 03, 00, 00).unwrap(),
            end_time: Utc.with_ymd_and_hms(2025, 10, 17, 04, 00, 00).unwrap(),
        };

        day.add_fees_mut(&DeliveryArea::NO3);
        night.add_fees_mut(&DeliveryArea::NO3);

        expect_that!(day.price_nok, gt(night.price_nok));
    }

    #[gtest]
    fn test_fees_low_during_weekend() {
        let mut day = PriceEntry {
            price_nok: 1.2,
            start_time: Utc.with_ymd_and_hms(2025, 10, 18, 13, 00, 00).unwrap(),
            end_time: Utc.with_ymd_and_hms(2025, 10, 18, 14, 00, 00).unwrap(),
        };
        let mut night = PriceEntry {
            price_nok: 1.2,
            start_time: Utc.with_ymd_and_hms(2025, 10, 18, 3, 00, 00).unwrap(),
            end_time: Utc.with_ymd_and_hms(2025, 10, 18, 4, 00, 00).unwrap(),
        };

        day.add_fees_mut(&DeliveryArea::NO3);
        night.add_fees_mut(&DeliveryArea::NO3);

        expect_that!(day.price_nok, eq(night.price_nok));
    }

    #[gtest]
    fn test_price_periods_updates() {
        let day = PriceEntry {
            price_nok: 1.2,
            start_time: Utc.with_ymd_and_hms(2025, 10, 17, 13, 00, 00).unwrap(),
            end_time: Utc.with_ymd_and_hms(2025, 10, 17, 14, 00, 00).unwrap(),
        };
        let night = PriceEntry {
            price_nok: 1.2,
            start_time: Utc.with_ymd_and_hms(2025, 10, 18, 3, 00, 00).unwrap(),
            end_time: Utc.with_ymd_and_hms(2025, 10, 18, 4, 00, 00).unwrap(),
        };
        let mut periods = PricePeriods(vec![day.clone(), night.clone()]);

        periods.add_fees_mut(&DeliveryArea::NO5);

        expect_that!(periods.0[0].price_nok, gt(day.price_nok));
        expect_that!(periods.0[0].price_nok, gt(periods.0[1].price_nok));
        expect_that!(periods.0[1].price_nok, gt(night.price_nok));
    }

    #[gtest]
    fn test_price_periods_no4_cheaper() {
        let mut periods_no1 = PricePeriods(vec![PriceEntry {
            price_nok: 1.2,
            start_time: Utc.with_ymd_and_hms(2025, 10, 17, 13, 00, 00).unwrap(),
            end_time: Utc.with_ymd_and_hms(2025, 10, 17, 14, 00, 00).unwrap(),
        }]);
        let mut periods_no4 = periods_no1.clone();

        periods_no1.add_fees_mut(&DeliveryArea::NO1);
        periods_no4.add_fees_mut(&DeliveryArea::NO4);

        expect_that!(periods_no1.0[0].price_nok, gt(periods_no4.0[0].price_nok));
    }

    #[gtest]
    fn test_price_periods_vs_price_entry() {
        let mut entry = PriceEntry {
            price_nok: 1.2,
            start_time: Utc.with_ymd_and_hms(2025, 10, 17, 13, 00, 00).unwrap(),
            end_time: Utc.with_ymd_and_hms(2025, 10, 17, 14, 00, 00).unwrap(),
        };
        let mut periods = PricePeriods(vec![entry.clone()]);

        periods.add_fees_mut(&DeliveryArea::NO1);
        entry.add_fees_mut(&DeliveryArea::NO1);

        expect_that!(periods.0[0].price_nok, eq(entry.price_nok));
    }

    #[gtest]
    fn test_price_periods_empty() {
        let mut periods = PricePeriods(vec![]);
        periods.add_fees_mut(&DeliveryArea::NO3);
        expect_that!(periods.0, len(eq(0)));
    }

    #[gtest]
    fn test_consumption_tax_realistic() {
        expect_that!(
            CONSUMPTION_TAX,
            ge(0.0),
            "Consumption tax constant is zero or negative."
        );
        expect_that!(
            CONSUMPTION_TAX,
            lt(1.0),
            "Consumption tax constant is above 1NOK per kWh. Forgot to convert from cents?"
        );
    }

    #[gtest]
    fn test_vat_realistic() {
        expect_that!(
            VAT_MULTIPLIER,
            gt(1.0),
            "VAT multiplier is below 1, meaning negative tax."
        );
        expect_that!(
            VAT_MULTIPLIER,
            lt(2.0),
            "VAT multiplier is above 2, meaning over 100% tax."
        );
    }

    #[gtest]
    fn test_energy_tax_realistic() {
        expect_that!(
            EnergyTax::get_price(EnergyTax::Day),
            ge(0.0),
            "Energy tax for day is below zero."
        );
        expect_that!(
            EnergyTax::get_price(EnergyTax::Night),
            ge(0.0),
            "Energy tax for night is below zero."
        );
        expect_that!(
            EnergyTax::get_price(EnergyTax::Day),
            lt(1.0),
            "Energy tax for day is above or equals to 1NOK."
        );
        expect_that!(
            EnergyTax::get_price(EnergyTax::Night),
            lt(1.0),
            "Energy tax for night is above or equals to 1NOK."
        );
    }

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
