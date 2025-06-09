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
    /// Optional logging level to use. Default is info
    #[arg(short, long, env = "STROMPRISER_LOGGING_LEVEL")]
    pub logging: Option<LoggingLevel>,

    /// Area code / Delivery area.
    /// For example, `NO1` for Eastern Norway or `NO2` for Southern Norway.
    #[arg(long, env = "STROMPRISER_AREA_CODE")]
    pub area_code: String,

    /// URL for MQTT connection.
    /// Example: mqtt://192.168.1.100:1883
    /// Example with SSL: mqtts://192.168.1.100:8883
    /// Leave empty to disable MQTT.
    #[arg(long, env = "STROMPRISER_MQTT")]
    pub mqtt: Option<String>,

    /// Topic for MQTT broadcast.
    /// Defaults to `strompriser/{{area_code}}`.
    /// To disable MQTT, set `mqtt` to empty.
    #[arg(long, env = "STROMPRISER_MQTT_TOPIC")]
    pub mqtt_topic: Option<String>,
}

pub struct Settings {
    pub logging: LoggingLevel,
    pub area_code: String,
    pub mqtt_url: Option<String>,
    pub mqtt_topic: String,
}

pub fn get_settings() -> Settings {
    let cli = Cli::parse();

    Settings {
        area_code: cli.area_code.clone(),
        logging: cli.logging.unwrap_or(LoggingLevel::Info),
        mqtt_url: cli.mqtt,
        mqtt_topic: cli
            .mqtt_topic
            .unwrap_or(format!("strompriser/{}", cli.area_code)),
    }
}

#[cfg(test)]
mod tests {
	use super::*;
	use googletest::prelude::*;

	#[gtest]
    fn test_into_level_filter() {
        expect_that!(
            LevelFilter::from(LoggingLevel::Trace),
            eq(LevelFilter::TRACE)
        );
        expect_that!(LevelFilter::from(LoggingLevel::None), eq(LevelFilter::OFF));
    }
}
