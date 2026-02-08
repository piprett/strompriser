use serde::Deserialize;
use std::{fmt::Display, str::FromStr};

/// The Norwegian bidding zones named by their display names.
/// Prices vary between the different zones.
// Updating this enum? Remember to update DELIVERY_AREAS too!
#[derive(Deserialize, Copy, Clone, PartialEq, Eq, Debug, Hash)]
pub enum DeliveryArea {
    NO1,
    NO2,
    NO3,
    NO4,
    NO5,
}

impl DeliveryArea {
    /// Converts the DeliveryArea to an Energy Identification Code (EIC) string.
    // Useful for interacting with the ENTSO-E API.
    // Mapped from https://www.entsoe.eu/data/energy-identification-codes-eic/eic-approved-codes/.
    pub fn to_eic(&self) -> String {
        match self {
            DeliveryArea::NO1 => "10YNO-1--------2",
            DeliveryArea::NO2 => "10YNO-2--------T",
            DeliveryArea::NO3 => "10YNO-3--------J",
            DeliveryArea::NO4 => "10YNO-4--------9",
            DeliveryArea::NO5 => "10Y1001A1001A48H",
        }
        .to_string()
    }

    /// Determines if Value-Added-Tax (VAT) must be paid in the delivery area.
    pub fn has_vat(&self) -> bool {
        // Only NO4 is excluded VAT.
        *self != DeliveryArea::NO4
    }
}

// Implements fmt::Display which displays the display name, which is also the enum key.
// Automatically implements ToString.
// Used for interactions with the Nord Pool APIs.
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

// Used to parse CLI arguments.
impl FromStr for DeliveryArea {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "NO1" => Ok(DeliveryArea::NO1),
            "NO2" => Ok(DeliveryArea::NO2),
            "NO3" => Ok(DeliveryArea::NO3),
            "NO4" => Ok(DeliveryArea::NO4),
            "NO5" => Ok(DeliveryArea::NO5),
            _ => Err(format!("Unable to parse delivery area '{s}'")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use googletest::prelude::*;
    use std::collections::HashSet;

    // Rust has no simple way to loop enums without additional deps/macros.
    // std::mem::variant_count can be used to test if this is updated, but it is nightly and stale.
    // See https://github.com/rust-lang/rust/issues/73662
    const DELIVERY_AREAS: [DeliveryArea; 5] = [
        DeliveryArea::NO1,
        DeliveryArea::NO2,
        DeliveryArea::NO3,
        DeliveryArea::NO4,
        DeliveryArea::NO5,
    ];

    // Tests the display name against the expected structures from the reference manual.
    // See page 16: https://eepublicdownloads.entsoe.eu/clean-documents/EDI/Library/EIC_Reference_Manual_Release_5_5.pdf
    #[gtest]
    fn test_delivery_area_display_name_structure() {
        for delivery_area in DELIVERY_AREAS {
            // Between 1..16 characters of A-Z, 0-9, +-_
            expect_that!(
                delivery_area.to_string(),
                matches_regex("[A-Z0-9+_-]{1,16}")
            );
        }
    }

    // Tests EIC against the expected structures from the reference manual.
    #[gtest]
    fn test_delivery_area_eic_structure() {
        for delivery_area in DELIVERY_AREAS {
            // ENTSO-E LIO number (10), object type area (Y)
            // 16 chars of A-Z, 0-9, - (this includes the checksum)
            expect_that!(delivery_area.to_eic(), matches_regex("10Y[A-Z0-9-]{13}"));

            // TODO? Checksum (last character) could be calculated
        }
    }

    #[gtest]
    fn test_delivery_area_eic_unique() {
        let unique_count = DELIVERY_AREAS
            .into_iter()
            .map(|v| v.to_eic())
            .collect::<HashSet<_>>()
            .len();

        expect_that!(unique_count, eq(DELIVERY_AREAS.len()));
    }

    // Only NO4 is excluded VAT
    #[gtest]
    fn test_has_vat_all_except_no4() {
        expect_that!(DeliveryArea::NO1.has_vat(), eq(true));
        expect_that!(DeliveryArea::NO2.has_vat(), eq(true));
        expect_that!(DeliveryArea::NO3.has_vat(), eq(true));
        expect_that!(DeliveryArea::NO4.has_vat(), eq(false));
        expect_that!(DeliveryArea::NO5.has_vat(), eq(true));
    }
}
