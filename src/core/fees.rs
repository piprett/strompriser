//! Fees and tariffs added on top of the base electricity price.
// Source: https://www.l-nett.no/nettleie/priser-og-vilkar-privat/

use crate::core::{delivery_area::DeliveryArea, pricing_data::PricingData, time::Time};

/// Percentage of VAT on everything, including other fees.
/// Is at 25% and rarely changes. "Moms".
const DEFAULT_VAT_MULTIPLIER: f64 = 1.25;

/// Static tax applied on all datapoints, in the format of NOK/kWh.
/// Without VAT, and usually changes anually. "Forbruksavgift".
const DEFAULT_CONSUMPTION_TAX: f64 = 0.0732;

/// Default energy tax during daytime in the format of NOK/kWh.
/// Without VAT, and usually changes anually. "Energiledd dag".
const DEFAULT_ENERGY_TAX_DAY: f64 = 0.276;

/// Default energy tax during nighttime in the format of NOK/kWh.
/// Without VAT, and usually changes anually. "Energiledd natt".
const DEFAULT_ENERGY_TAX_NIGHT: f64 = 0.156;

pub struct FeeConfig {
    pub vat_multiplier: f64,
    pub consumption_tax: f64,
    pub energy_tax_day: f64,
    pub energy_tax_night: f64,
}

#[derive(Default)]
pub struct FeeConfigOverrides {
    pub vat_multiplier: Option<f64>,
    pub consumption_tax: Option<f64>,
    pub energy_tax_day: Option<f64>,
    pub energy_tax_night: Option<f64>,
}

impl FeeConfig {
    pub fn from_overrides(overrides: FeeConfigOverrides) -> FeeConfig {
        FeeConfig {
            vat_multiplier: overrides.vat_multiplier.unwrap_or(DEFAULT_VAT_MULTIPLIER),
            consumption_tax: overrides.consumption_tax.unwrap_or(DEFAULT_CONSUMPTION_TAX),
            energy_tax_day: overrides.energy_tax_day.unwrap_or(DEFAULT_ENERGY_TAX_DAY),
            energy_tax_night: overrides
                .energy_tax_night
                .unwrap_or(DEFAULT_ENERGY_TAX_NIGHT),
        }
    }
}

impl Default for FeeConfig {
    fn default() -> Self {
        FeeConfig::from_overrides(FeeConfigOverrides::default())
    }
}

impl FeeConfig {
    /// Returns the NOK/kWh price for the passed energy tax level.
    pub fn get_energy_tax_price(&self, energy_tax: EnergyTaxLevel) -> f64 {
        match energy_tax {
            EnergyTaxLevel::Day => self.energy_tax_day,
            EnergyTaxLevel::Night => self.energy_tax_night,
        }
    }

    /// Applies applicable fees to the [PricingData] in-place.
    pub fn add_fees_mut(&self, pricing_data: &mut PricingData, area: DeliveryArea) {
        for entry in pricing_data.entries.iter_mut() {
            entry.price_nok += self.consumption_tax;
            entry.price_nok +=
                self.get_energy_tax_price(EnergyTaxLevel::from_time(entry.start_time));

            if area.has_vat() {
                entry.price_nok *= self.vat_multiplier;
            }
        }
    }
}

/// In Norwegian named "energiledd", the energy tax is a variable tax based on the current day and time.
/// There are two levels: daytime and nighttime. The nighttime tax is usually but not necessarily lower than the daytime tax.
/// Weekends are considered nighttime for the entire day.
#[derive(PartialEq, Debug)]
pub enum EnergyTaxLevel {
    Day,
    Night,
}

impl EnergyTaxLevel {
    /// Selects the correct energy taxation level based on the [Time] supplied.
    /// Checks the current day and current hour. Weekends and between 22:00-05:59 are considered night.
    /// Automatically converts to the Europe/Oslo timezone and DST, as rules are based on local Norwegian time, not UTC.
    pub fn from_time(time: Time) -> Self {
        if time.is_weekend() {
            return EnergyTaxLevel::Night;
        }

        if matches!(time.get_hour(), 6..22) {
            EnergyTaxLevel::Day
        } else {
            EnergyTaxLevel::Night
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::pricing_data::{PriceEntry, PricingData};
    use googletest::prelude::*;

    /// Utility function for testing. Creates a PricingData with the supplied entries.
    /// Assumes the entries are sorted chronologically by start_time.
    fn create_pricing_data(entries: Vec<PriceEntry>) -> PricingData {
        PricingData {
            target_start: entries.first().unwrap().start_time,
            target_end: entries.last().unwrap().end_time,
            delivery_area: DeliveryArea::NO3,
            entries,
        }
    }

    #[gtest]
    fn test_fees_increase_price() {
        let mut periods = create_pricing_data(vec![PriceEntry {
            price_nok: 1.2,
            start_time: Time::date(2025, 10, 17).clock(13, 00, 00),
            end_time: Time::date(2025, 10, 17).clock(14, 00, 00),
        }]);
        let config = FeeConfig::default();
        config.add_fees_mut(&mut periods, DeliveryArea::NO1);

        expect_that!(
            periods.entries[0].price_nok,
            gt(1.2 + DEFAULT_CONSUMPTION_TAX)
        );
    }

    #[gtest]
    fn test_fees_lower_in_only_no4() {
        let config = FeeConfig::default();
        let mut periods_no1 = create_pricing_data(vec![PriceEntry {
            price_nok: 1.2,
            start_time: Time::date(2025, 10, 17).clock(13, 00, 00),
            end_time: Time::date(2025, 10, 17).clock(14, 00, 00),
        }]);
        let mut periods_no2 = periods_no1.clone();
        let mut periods_no3 = periods_no1.clone();
        let mut periods_no4 = periods_no1.clone();
        let mut periods_no5 = periods_no1.clone();

        config.add_fees_mut(&mut periods_no1, DeliveryArea::NO1);
        config.add_fees_mut(&mut periods_no2, DeliveryArea::NO2);
        config.add_fees_mut(&mut periods_no3, DeliveryArea::NO3);
        config.add_fees_mut(&mut periods_no4, DeliveryArea::NO4);
        config.add_fees_mut(&mut periods_no5, DeliveryArea::NO5);

        // NO1 == NO2 == NO3 == NO5
        expect_that!(
            periods_no2.entries[0].price_nok,
            eq(periods_no1.entries[0].price_nok)
        );
        expect_that!(
            periods_no3.entries[0].price_nok,
            eq(periods_no1.entries[0].price_nok)
        );
        expect_that!(
            periods_no5.entries[0].price_nok,
            eq(periods_no1.entries[0].price_nok)
        );

        expect_that!(
            periods_no4.entries[0].price_nok,
            lt(periods_no1.entries[0].price_nok)
        );

        // NO4 < NO1
        expect_that!(
            periods_no4.entries[0].price_nok,
            lt(periods_no1.entries[0].price_nok)
        );
    }

    #[gtest]
    fn test_fees_lower_during_night() {
        let mut day = create_pricing_data(vec![PriceEntry {
            price_nok: 1.2,
            start_time: Time::date(2025, 10, 17).clock(13, 00, 00),
            end_time: Time::date(2025, 10, 17).clock(14, 00, 00),
        }]);
        let mut night = create_pricing_data(vec![PriceEntry {
            price_nok: 1.2,
            start_time: Time::date(2025, 10, 17).clock(03, 00, 00),
            end_time: Time::date(2025, 10, 17).clock(04, 00, 00),
        }]);
        let config = FeeConfig::default();

        config.add_fees_mut(&mut day, DeliveryArea::NO3);
        config.add_fees_mut(&mut night, DeliveryArea::NO3);

        expect_that!(day.entries[0].price_nok, gt(night.entries[0].price_nok));
    }

    #[gtest]
    fn test_fees_low_during_weekend() {
        let mut day = create_pricing_data(vec![PriceEntry {
            price_nok: 1.2,
            start_time: Time::date(2025, 10, 17).clock(13, 00, 00),
            end_time: Time::date(2025, 10, 17).clock(14, 00, 00),
        }]);
        let mut weekend = create_pricing_data(vec![PriceEntry {
            price_nok: 1.2,
            start_time: Time::date(2025, 10, 18).clock(03, 00, 00),
            end_time: Time::date(2025, 10, 18).clock(04, 00, 00),
        }]);
        let config = FeeConfig::default();

        config.add_fees_mut(&mut day, DeliveryArea::NO3);
        config.add_fees_mut(&mut weekend, DeliveryArea::NO3);

        expect_that!(day.entries[0].price_nok, gt(weekend.entries[0].price_nok));
    }

    #[gtest]
    fn test_price_periods_multiple_entries() {
        let night = PriceEntry {
            price_nok: 1.2,
            start_time: Time::date(2025, 10, 17).clock(03, 00, 00),
            end_time: Time::date(2025, 10, 17).clock(04, 00, 00),
        };
        let day = PriceEntry {
            price_nok: 1.2,
            start_time: Time::date(2025, 10, 17).clock(13, 00, 00),
            end_time: Time::date(2025, 10, 17).clock(14, 00, 00),
        };

        let config = FeeConfig::default();
        let mut periods = create_pricing_data(vec![night.clone(), day.clone()]);
        config.add_fees_mut(&mut periods, DeliveryArea::NO5);

        expect_that!(periods.entries[0].price_nok, gt(night.price_nok));
        expect_that!(periods.entries[1].price_nok, gt(day.price_nok));
        expect_that!(
            periods.entries[1].price_nok,
            gt(periods.entries[0].price_nok)
        ); // Day > Night
    }

    #[gtest]
    fn test_price_periods_empty() {
        let mut periods = PricingData {
            entries: vec![],
            delivery_area: DeliveryArea::NO3,
            target_start: Time::date(2025, 10, 17).clock(00, 00, 00),
            target_end: Time::date(2025, 10, 18).clock(00, 00, 00),
        };
        FeeConfig::default().add_fees_mut(&mut periods, DeliveryArea::NO3);
        expect_that!(periods.entries, len(eq(0)));
    }

    #[gtest]
    fn test_default_consumption_tax_realistic() {
        expect_that!(
            DEFAULT_CONSUMPTION_TAX,
            ge(0.0),
            "Consumption tax constant is zero or negative."
        );
        expect_that!(
            DEFAULT_CONSUMPTION_TAX,
            lt(1.0),
            "Consumption tax constant is above 1NOK per kWh. Forgot to convert from cents?"
        );
    }

    #[gtest]
    fn test_default_vat_realistic() {
        expect_that!(
            DEFAULT_VAT_MULTIPLIER,
            gt(1.0),
            "Default VAT multiplier is below 1, meaning negative tax."
        );
        expect_that!(
            DEFAULT_VAT_MULTIPLIER,
            lt(2.0),
            "Default VAT multiplier is above 2, meaning over 100% tax."
        );
    }

    #[gtest]
    fn test_default_energy_tax_realistic() {
        let config = FeeConfig::default();
        expect_that!(
            config.get_energy_tax_price(EnergyTaxLevel::Day),
            ge(0.0),
            "Default energy tax for day is below zero."
        );
        expect_that!(
            config.get_energy_tax_price(EnergyTaxLevel::Night),
            ge(0.0),
            "Default energy tax for night is below zero."
        );
        expect_that!(
            config.get_energy_tax_price(EnergyTaxLevel::Day),
            lt(1.0),
            "Default energy tax for day is above or equals to 1NOK."
        );
        expect_that!(
            config.get_energy_tax_price(EnergyTaxLevel::Night),
            lt(1.0),
            "Default energy tax for night is above or equals to 1NOK."
        );
    }

    #[gtest]
    fn test_custom_fee_config() {
        let mut periods = create_pricing_data(vec![
            PriceEntry {
                price_nok: 1.2,
                start_time: Time::date(2025, 10, 17).clock(03, 00, 00),
                end_time: Time::date(2025, 10, 17).clock(04, 00, 00),
            },
            PriceEntry {
                price_nok: 4.0,
                start_time: Time::date(2025, 10, 17).clock(13, 00, 00),
                end_time: Time::date(2025, 10, 17).clock(14, 00, 00),
            },
        ]);

        let config = FeeConfig::from_overrides(FeeConfigOverrides {
            vat_multiplier: Some(1.0),
            consumption_tax: Some(0.0),
            energy_tax_day: Some(10.4),
            energy_tax_night: Some(12.3),
        });

        config.add_fees_mut(&mut periods, DeliveryArea::NO3);

        expect_that!(periods.entries[0].price_nok, eq(1.2 + 12.3));
        expect_that!(periods.entries[1].price_nok, eq(4.0 + 10.4));
    }

    #[gtest]
    fn test_custom_fee_config_only_vat() {
        let mut periods = create_pricing_data(vec![PriceEntry {
            price_nok: 2.0,
            start_time: Time::date(2025, 10, 17).clock(03, 00, 00),
            end_time: Time::date(2025, 10, 17).clock(04, 00, 00),
        }]);

        let config = FeeConfig::from_overrides(FeeConfigOverrides {
            vat_multiplier: Some(1.5),
            consumption_tax: Some(0.0),
            energy_tax_day: Some(0.0),
            energy_tax_night: Some(0.0),
        });

        config.add_fees_mut(&mut periods, DeliveryArea::NO3);

        expect_that!(periods.entries[0].price_nok, eq(2.0 * 1.5));
    }

    #[gtest]
    fn test_custom_fee_config_only_consumption_tax() {
        let mut periods = create_pricing_data(vec![PriceEntry {
            price_nok: 2.0,
            start_time: Time::date(2025, 10, 17).clock(03, 00, 00),
            end_time: Time::date(2025, 10, 17).clock(04, 00, 00),
        }]);

        let config = FeeConfig::from_overrides(FeeConfigOverrides {
            vat_multiplier: Some(1.0),
            consumption_tax: Some(1.3),
            energy_tax_day: Some(0.0),
            energy_tax_night: Some(0.0),
        });

        config.add_fees_mut(&mut periods, DeliveryArea::NO3);
        expect_that!(periods.entries[0].price_nok, eq(2.0 + 1.3));
    }

    #[gtest]
    fn test_energy_tax_saturday_is_night() {
        expect_that!(
            EnergyTaxLevel::from_time(Time::date(2025, 10, 18).clock(23, 58, 11)),
            eq(&EnergyTaxLevel::Night)
        );
        expect_that!(
            EnergyTaxLevel::from_time(Time::date(2025, 10, 18).clock(13, 58, 11)),
            eq(&EnergyTaxLevel::Night)
        );
    }

    #[gtest]
    fn test_energy_tax_sunday_is_night() {
        expect_that!(
            EnergyTaxLevel::from_time(Time::date(2025, 10, 19).clock(11, 02, 01)),
            eq(&EnergyTaxLevel::Night)
        );
        expect_that!(
            EnergyTaxLevel::from_time(Time::date(2025, 10, 19).clock(23, 02, 01)),
            eq(&EnergyTaxLevel::Night)
        );
    }

    #[gtest]
    fn test_energy_tax_night_is_night() {
        expect_that!(
            EnergyTaxLevel::from_time(Time::date(2025, 10, 17).clock(02, 30, 01)),
            eq(&EnergyTaxLevel::Night)
        );
    }

    #[gtest]
    fn test_energy_tax_midnight_is_night() {
        expect_that!(
            EnergyTaxLevel::from_time(Time::date(2025, 10, 17).clock(23, 59, 59)),
            eq(&EnergyTaxLevel::Night)
        );
    }

    #[gtest]
    fn test_energy_tax_evening_is_day() {
        expect_that!(
            EnergyTaxLevel::from_time(Time::date(2025, 10, 17).clock(21, 59, 59)),
            eq(&EnergyTaxLevel::Day)
        );
    }

    #[gtest]
    fn test_energy_tax_noon_is_day() {
        expect_that!(
            EnergyTaxLevel::from_time(Time::date(2025, 10, 17).clock(12, 23, 23)),
            eq(&EnergyTaxLevel::Day)
        );
    }

    #[gtest]
    fn test_energy_tax_converts_to_norway_tz() {
        // 06:00 Europe/Oslo starts day time

        expect_that!(
            EnergyTaxLevel::from_time(Time::date(2025, 10, 17).clock(05, 00, 00)),
            eq(&EnergyTaxLevel::Night)
        );
        expect_that!(
            EnergyTaxLevel::from_time(Time::date(2025, 10, 17).clock(06, 00, 00)),
            eq(&EnergyTaxLevel::Day)
        );
    }
}
