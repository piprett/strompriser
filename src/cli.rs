use std::str::FromStr;

use crate::core::{
    delivery_area::DeliveryArea,
    fees::{DEFAULT_ENERGY_TAX_DAY, DEFAULT_ENERGY_TAX_NIGHT},
};
use clap::Parser;
use tracing::level_filters::LevelFilter;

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
    /// Optional logging level to use. Default is info.
    #[arg(short, long, env = "STROMPRISER_LOGGING_LEVEL")]
    pub logging: Option<LoggingLevel>,

    /// Optional overwrite for energy tax during day in NOK/kWh.
    #[arg(long, env = "STROMPRISER_ENERGY_TAX_DAY")]
    pub energy_tax_day: Option<f64>,

    /// Optional overwrite for energy tax during night in NOK/kWh.
    #[arg(long, env = "STROMPRISER_ENERGY_TAX_NIGHT")]
    pub energy_tax_night: Option<f64>,

    /// Optional overwrite of which delivery areas to fetch.
    /// Seperate by comma. Defaults to all areas.
    /// Example: NO2,NO3
    #[arg(long, env = "STROMPRISER_DELIVERY_AREAS")]
    pub delivery_areas: Option<String>,
}

pub struct Settings {
    pub logging: LoggingLevel,
    pub energy_tax_day: f64,
    pub energy_tax_night: f64,
    pub delivery_areas: Vec<DeliveryArea>,
}

pub fn get_settings() -> Settings {
    let cli = Cli::parse();
    Settings {
        logging: cli.logging.unwrap_or(LoggingLevel::Info),
        energy_tax_day: cli.energy_tax_day.unwrap_or(DEFAULT_ENERGY_TAX_DAY),
        energy_tax_night: cli.energy_tax_night.unwrap_or(DEFAULT_ENERGY_TAX_NIGHT),
        delivery_areas: cli
            .delivery_areas
            .unwrap_or("NO1,NO2,NO3,NO4,NO5".to_string())
            .split(",")
            .map(|x| DeliveryArea::from_str(x).unwrap())
            .collect(),
    }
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
}
