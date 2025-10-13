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
}

pub struct Settings {
    pub logging: LoggingLevel,
}

pub fn get_settings() -> Settings {
    let cli = Cli::parse();

    Settings {
        logging: cli.logging.unwrap_or(LoggingLevel::Info),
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
