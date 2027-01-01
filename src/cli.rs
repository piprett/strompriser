use crate::core::{
    delivery_area::DeliveryArea,
    fees::{FeeConfig, FeeConfigOverrides},
};
use clap::Parser;
use std::{collections::HashSet, str::FromStr};
use tracing::level_filters::LevelFilter;

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum CliError {
    #[error("unable to parse delivery area: {0}")]
    DeliveryAreaParseError(String),

    #[error("no delivery areas to fetch has been configured")]
    DeliveryAreaNotConfigured,
}

#[derive(clap::ValueEnum, Clone, Debug)]
pub enum LoggingLevel {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
    None,
}

impl From<LoggingLevel> for LevelFilter {
    fn from(value: LoggingLevel) -> Self {
        match value {
            LoggingLevel::Trace => LevelFilter::TRACE,
            LoggingLevel::Debug => LevelFilter::DEBUG,
            LoggingLevel::Info => LevelFilter::INFO,
            LoggingLevel::Warn => LevelFilter::WARN,
            LoggingLevel::Error => LevelFilter::ERROR,
            LoggingLevel::None => LevelFilter::OFF,
        }
    }
}

#[derive(Parser)]
#[command(version, about, author)]
pub struct Cli {
    /// Required option to specify which delivery areas to fetch.
    /// Seperate by comma.
    /// Example: NO2,NO3
    #[arg(long, env = "STROMPRISER_DELIVERY_AREAS")]
    pub delivery_areas: Option<String>,

    /// Optional logging level to use. Default is info.
    #[arg(short, long, env = "STROMPRISER_LOGGING_LEVEL")]
    pub logging: Option<LoggingLevel>,

    /// Optional overwrite for VAT multiplier (default: 1.25, equivalent to 25% VAT).
    #[arg(long, env = "STROMPRISER_VAT_MULTIPLIER")]
    pub vat_multiplier: Option<f64>,

    /// Optional overwrite for consumption tax in NOK/kWh (no VAT).
    #[arg(long, env = "STROMPRISER_CONSUMPTION_TAX")]
    pub consumption_tax: Option<f64>,

    /// Optional overwrite for energy tax during day in NOK/kWh (no VAT).
    #[arg(long, env = "STROMPRISER_ENERGY_TAX_DAY")]
    pub energy_tax_day: Option<f64>,

    /// Optional overwrite for energy tax during night in NOK/kWh (no VAT).
    #[arg(long, env = "STROMPRISER_ENERGY_TAX_NIGHT")]
    pub energy_tax_night: Option<f64>,

    /// Optional API key to use with the ENTSO-E Transparency API price source.
    /// The source will be disabled unless an API key is configured.
    #[arg(long, env = "STROMPRISER_ENTSOE_API_KEY")]
    pub entsoe_api_key: Option<String>,
}

pub struct Settings {
    pub logging: LoggingLevel,
    pub fee_config: FeeConfig,
    pub delivery_areas: HashSet<DeliveryArea>,
    pub entsoe_api_key: Option<String>,
}

pub fn get_settings() -> Result<Settings, CliError> {
    let cli = Cli::parse();
    let fees = FeeConfig::from_overrides(FeeConfigOverrides {
        vat_multiplier: cli.vat_multiplier,
        consumption_tax: cli.consumption_tax,
        energy_tax_day: cli.energy_tax_day,
        energy_tax_night: cli.energy_tax_night,
    });

    let settings = Settings {
        logging: cli.logging.unwrap_or(LoggingLevel::Info),
        delivery_areas: parse_delivery_areas(cli.delivery_areas)?,
        entsoe_api_key: cli.entsoe_api_key,
        fee_config: fees,
    };

    Ok(settings)
}

/// Parses a string of delivery areas seperated by comma.
/// A delivery area must be set, otherwise returns [CliError::DeliveryAreaNotConfigured].
/// Returns [CliError::DeliveryAreaParseError] when failure to parse.
/// Silently removes all spaces and duplicate entries.
/// Useful for parsing [Settings::delivery_areas].
fn parse_delivery_areas(input: Option<String>) -> Result<HashSet<DeliveryArea>, CliError> {
    let base = input
        .ok_or(CliError::DeliveryAreaNotConfigured)?
        .replace(" ", "");

    if base.is_empty() {
        return Err(CliError::DeliveryAreaNotConfigured);
    }

    base.split(",")
        .map(|x| -> Result<DeliveryArea, CliError> {
            DeliveryArea::from_str(x).map_err(|_| CliError::DeliveryAreaParseError(x.to_string()))
        })
        .collect::<Result<HashSet<DeliveryArea>, CliError>>()
}

#[cfg(test)]
mod tests {
    use super::*;
    use googletest::prelude::*;

    #[gtest]
    fn test_log_level_trace_to_trace() {
        expect_that!(
            LevelFilter::from(LoggingLevel::Trace),
            eq(LevelFilter::TRACE)
        );
    }

    #[gtest]
    fn test_log_level_none_to_off() {
        expect_that!(LevelFilter::from(LoggingLevel::None), eq(LevelFilter::OFF));
    }

    #[gtest]
    fn test_parse_delivery_areas_none() {
        expect_that!(
            parse_delivery_areas(None),
            err(eq(&CliError::DeliveryAreaNotConfigured))
        );
    }

    #[gtest]
    fn test_parse_delivery_areas_none_str() {
        expect_that!(
            parse_delivery_areas(Some("".to_string())),
            err(eq(&CliError::DeliveryAreaNotConfigured))
        );
    }

    #[gtest]
    fn test_parse_delivery_areas_all_areas() {
        let mut all = HashSet::new();

        all.insert(DeliveryArea::NO1);
        all.insert(DeliveryArea::NO2);
        all.insert(DeliveryArea::NO3);
        all.insert(DeliveryArea::NO4);
        all.insert(DeliveryArea::NO5);

        expect_that!(
            parse_delivery_areas(Some("NO1,NO2,NO3,NO4,NO5".to_string())),
            ok(eq(&all))
        );
    }

    #[gtest]
    fn test_parse_delivery_areas_single_area() {
        expect_that!(
            parse_delivery_areas(Some("NO3".to_string())),
            ok(eq(&HashSet::from([DeliveryArea::NO3])))
        );
    }

    #[gtest]
    fn test_parse_delivery_areas_two_areas() {
        expect_that!(
            parse_delivery_areas(Some("NO3,NO1".to_string())),
            ok(eq(&HashSet::from([DeliveryArea::NO1, DeliveryArea::NO3])))
        );
    }

    #[gtest]
    fn test_parse_delivery_areas_spaces() {
        expect_that!(
            parse_delivery_areas(Some(" NO3, NO1 ".to_string())),
            ok(eq(&HashSet::from([DeliveryArea::NO1, DeliveryArea::NO3])))
        );
    }

    #[gtest]
    fn test_parse_delivery_areas_duplicates() {
        expect_that!(
            parse_delivery_areas(Some("NO3,NO1,NO3,NO3".to_string())),
            ok(eq(&HashSet::from([DeliveryArea::NO1, DeliveryArea::NO3])))
        );
    }

    #[gtest]
    fn test_parse_delivery_areas_unexpected() {
        expect_that!(
            parse_delivery_areas(Some("hello world".to_string())),
            err(eq(&CliError::DeliveryAreaParseError(
                "helloworld".to_string()
            )))
        );

        expect_that!(
            parse_delivery_areas(Some("NO9".to_string())),
            err(eq(&CliError::DeliveryAreaParseError("NO9".to_string())))
        );
    }

    #[gtest]
    fn test_parse_delivery_areas_correct_and_unexpected() {
        expect_that!(
            parse_delivery_areas(Some("NO2,hello".to_string())),
            err(eq(&CliError::DeliveryAreaParseError("hello".to_string())))
        );
    }
}
