use crate::{
    core::delivery_area::DeliveryArea,
    sources::{PriceEntry, PricePeriods},
};
use chrono::{DateTime, Datelike, Timelike, Utc, Weekday};
use chrono_tz::Europe::Oslo;

/// Percentage of VAT on everything, including other fees.
/// Is at 25% and rarely changes.
const VAT_MULTIPLIER: f64 = 1.25;

/// Static tax applied on all datapoints, in the format of NOK/kWh.
/// Usually changes anually.
const CONSUMPTION_TAX: f64 = 0.0713;

/// Default energy tax during daytime in the format of NOK/kWh.
/// Usually changes anually.
pub const DEFAULT_ENERGY_TAX_DAY: f64 = 0.256;

/// Default energy tax during nighttime in the format of NOK/kWh.
/// Usually changes anually.
pub const DEFAULT_ENERGY_TAX_NIGHT: f64 = 0.136;

/// Holds the NOK/kWh price for the energy tax levels.
// Necessary to allow custom overrides.
pub struct FeeConfig {
    pub energy_tax_day: f64,
    pub energy_tax_night: f64,
}

impl Default for FeeConfig {
    fn default() -> Self {
        Self {
            energy_tax_day: DEFAULT_ENERGY_TAX_DAY,
            energy_tax_night: DEFAULT_ENERGY_TAX_NIGHT,
        }
    }
}

impl FeeConfig {
    /// Gets the NOK/kWh price for the requested energy tax level, based on the fee config.
    pub fn get_energy_tax_price(&self, energy_tax: EnergyTax) -> f64 {
        match energy_tax {
            EnergyTax::Day => self.energy_tax_day,
            EnergyTax::Night => self.energy_tax_night,
        }
    }

    /// Applies applicable fees to the PricePeriods.
    /// Main taxes are consumption tax, energy tax, and VAT.
    /// Returns a new PricePeriods with updated pricing.
    pub fn add_fees(&self, period: &PricePeriods, area: DeliveryArea) -> PricePeriods {
        period
            .0
            .iter()
            .map(|v| {
                let mut price = v.price_nok;
                price += CONSUMPTION_TAX;
                price += self.get_energy_tax_price(EnergyTax::from_datetime(v.start_time));

                if area.has_vat() {
                    price *= VAT_MULTIPLIER;
                }

                PriceEntry {
                    price_nok: price,
                    ..*v
                }
            })
            .collect()
    }
}

/// In Norwegian named "energiledd", the energy tax is a variable tax based on the current day and time.
/// There are two levels: daytime and nighttime. The nighttime tax is usually but not necessarily lower than the daytime tax.
/// Weekends are considered nighttime for the entire day.
#[derive(PartialEq, Debug)]
pub enum EnergyTax {
    Day,
    Night,
}

impl EnergyTax {
    /// Selects the correct energy taxation level based on the DateTime supplied.
    /// Checks the current day and current hour. Weekends and between 22:00-05:59 are considered night.
    /// Automatically converts to the Europe/Oslo timezone and DST, as rules are based on local Norwegian time, not UTC.
    pub fn from_datetime(datetime_utc: DateTime<Utc>) -> Self {
        let datetime_oslo = datetime_utc.with_timezone(&Oslo);

        if matches!(datetime_oslo.weekday(), Weekday::Sat | Weekday::Sun) {
            return EnergyTax::Night;
        }

        if matches!(datetime_oslo.hour(), 6..22) {
            EnergyTax::Day
        } else {
            EnergyTax::Night
        }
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
        let periods = PricePeriods(vec![PriceEntry {
            price_nok: 1.2,
            start_time: Utc.with_ymd_and_hms(2025, 10, 17, 13, 00, 00).unwrap(),
            end_time: Utc.with_ymd_and_hms(2025, 10, 17, 14, 00, 00).unwrap(),
        }]);
        let config = FeeConfig::default();
        let with_tax = config.add_fees(&periods, DeliveryArea::NO1);

        expect_that!(with_tax.0[0].price_nok, gt(1.2 + CONSUMPTION_TAX));
    }

    #[gtest]
    fn test_fees_lower_in_only_no4() {
        let periods_no1 = PricePeriods(vec![PriceEntry {
            price_nok: 1.2,
            start_time: Utc.with_ymd_and_hms(2025, 10, 17, 13, 00, 00).unwrap(),
            end_time: Utc.with_ymd_and_hms(2025, 10, 17, 14, 00, 00).unwrap(),
        }]);
        let config = FeeConfig::default();
        let periods_no2 = periods_no1.clone();
        let periods_no3 = periods_no1.clone();
        let periods_no4 = periods_no1.clone();
        let periods_no5 = periods_no1.clone();

        let taxed_no1 = config.add_fees(&periods_no1, DeliveryArea::NO1);
        let taxed_no2 = config.add_fees(&periods_no2, DeliveryArea::NO2);
        let taxed_no3 = config.add_fees(&periods_no3, DeliveryArea::NO3);
        let taxed_no4 = config.add_fees(&periods_no4, DeliveryArea::NO4);
        let taxed_no5 = config.add_fees(&periods_no5, DeliveryArea::NO5);

        // NO1 == NO2 == NO3 == NO5
        expect_that!(taxed_no2.0[0].price_nok, eq(taxed_no1.0[0].price_nok));
        expect_that!(taxed_no3.0[0].price_nok, eq(taxed_no1.0[0].price_nok));
        expect_that!(taxed_no5.0[0].price_nok, eq(taxed_no1.0[0].price_nok));

        expect_that!(taxed_no4.0[0].price_nok, lt(taxed_no1.0[0].price_nok));
        expect_that!(taxed_no4.0[0].price_nok, gt(1.2 + CONSUMPTION_TAX));
    }

    #[gtest]
    fn test_fees_lower_during_night() {
        let day = PricePeriods(vec![PriceEntry {
            price_nok: 1.2,
            start_time: Utc.with_ymd_and_hms(2025, 10, 17, 13, 00, 00).unwrap(),
            end_time: Utc.with_ymd_and_hms(2025, 10, 17, 14, 00, 00).unwrap(),
        }]);
        let night = PricePeriods(vec![PriceEntry {
            price_nok: 1.2,
            start_time: Utc.with_ymd_and_hms(2025, 10, 17, 03, 00, 00).unwrap(),
            end_time: Utc.with_ymd_and_hms(2025, 10, 17, 04, 00, 00).unwrap(),
        }]);
        let config = FeeConfig::default();

        let day_taxed = config.add_fees(&day, DeliveryArea::NO3);
        let night_taxed = config.add_fees(&night, DeliveryArea::NO3);

        expect_that!(day_taxed.0[0].price_nok, gt(night_taxed.0[0].price_nok));
    }

    #[gtest]
    fn test_fees_low_during_weekend() {
        let day = PricePeriods(vec![PriceEntry {
            price_nok: 1.2,
            start_time: Utc.with_ymd_and_hms(2025, 10, 17, 13, 00, 00).unwrap(),
            end_time: Utc.with_ymd_and_hms(2025, 10, 17, 14, 00, 00).unwrap(),
        }]);
        let weekend = PricePeriods(vec![PriceEntry {
            price_nok: 1.2,
            start_time: Utc.with_ymd_and_hms(2025, 10, 18, 03, 00, 00).unwrap(),
            end_time: Utc.with_ymd_and_hms(2025, 10, 18, 04, 00, 00).unwrap(),
        }]);
        let config = FeeConfig::default();

        let day_taxed = config.add_fees(&day, DeliveryArea::NO3);
        let weekend_taxed = config.add_fees(&weekend, DeliveryArea::NO3);

        expect_that!(day_taxed.0[0].price_nok, gt(weekend_taxed.0[0].price_nok));
    }

    #[gtest]
    fn test_price_periods_multiple_entries() {
        let day = PriceEntry {
            price_nok: 1.2,
            start_time: Utc.with_ymd_and_hms(2025, 10, 17, 13, 00, 00).unwrap(),
            end_time: Utc.with_ymd_and_hms(2025, 10, 17, 14, 00, 00).unwrap(),
        };
        let night = PriceEntry {
            price_nok: 1.2,
            start_time: Utc.with_ymd_and_hms(2025, 10, 17, 3, 00, 00).unwrap(),
            end_time: Utc.with_ymd_and_hms(2025, 10, 17, 4, 00, 00).unwrap(),
        };

        let config = FeeConfig::default();
        let periods = PricePeriods(vec![day.clone(), night.clone()]);
        let periods_taxed = config.add_fees(&periods, DeliveryArea::NO5);

        expect_that!(periods_taxed.0[0].price_nok, gt(day.price_nok));
        expect_that!(periods_taxed.0[1].price_nok, gt(night.price_nok));
        expect_that!(periods_taxed.0[0].price_nok, gt(periods.0[1].price_nok));
    }

    #[gtest]
    fn test_price_periods_empty() {
        let periods = PricePeriods(vec![]);
        let taxed = FeeConfig::default().add_fees(&periods, DeliveryArea::NO3);
        expect_that!(taxed.0, len(eq(0)));
    }

    #[gtest]
    fn test_default_consumption_tax_realistic() {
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
    fn test_default_vat_realistic() {
        expect_that!(
            VAT_MULTIPLIER,
            gt(1.0),
            "Default VAT multiplier is below 1, meaning negative tax."
        );
        expect_that!(
            VAT_MULTIPLIER,
            lt(2.0),
            "Default VAT multiplier is above 2, meaning over 100% tax."
        );
    }

    #[gtest]
    fn test_default_energy_tax_realistic() {
        let config = FeeConfig::default();
        expect_that!(
            config.get_energy_tax_price(EnergyTax::Day),
            ge(0.0),
            "Default energy tax for day is below zero."
        );
        expect_that!(
            config.get_energy_tax_price(EnergyTax::Night),
            ge(0.0),
            "Default energy tax for night is below zero."
        );
        expect_that!(
            config.get_energy_tax_price(EnergyTax::Day),
            lt(1.0),
            "Default energy tax for day is above or equals to 1NOK."
        );
        expect_that!(
            config.get_energy_tax_price(EnergyTax::Night),
            lt(1.0),
            "Default energy tax for night is above or equals to 1NOK."
        );
    }

    #[gtest]
    fn test_default_fee_config_nonzero() {
        let default_config = FeeConfig::default();
        expect_that!(default_config.energy_tax_day, not(eq(0.0)));
        expect_that!(default_config.energy_tax_night, not(eq(0.0)));
    }

    #[gtest]
    fn test_custom_fee_config() {
        let periods = PricePeriods(vec![
            PriceEntry {
                price_nok: 1.2,
                start_time: Utc.with_ymd_and_hms(2025, 10, 17, 13, 00, 00).unwrap(),
                end_time: Utc.with_ymd_and_hms(2025, 10, 17, 14, 00, 00).unwrap(),
            },
            PriceEntry {
                price_nok: 1.2,
                start_time: Utc.with_ymd_and_hms(2025, 10, 17, 03, 00, 00).unwrap(),
                end_time: Utc.with_ymd_and_hms(2025, 10, 17, 04, 00, 00).unwrap(),
            },
        ]);

        // Daytime is much higher, nighttime is lower.
        let config = FeeConfig {
            energy_tax_day: 1.0,
            energy_tax_night: 0.0,
        };

        let taxed_default = FeeConfig::default().add_fees(&periods, DeliveryArea::NO3);
        let taxed_custom = config.add_fees(&periods, DeliveryArea::NO3);

        expect_that!(
            taxed_custom.0[0].price_nok,
            gt(taxed_default.0[0].price_nok)
        );
        expect_that!(
            taxed_custom.0[1].price_nok,
            lt(taxed_default.0[1].price_nok)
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
