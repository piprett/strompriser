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

    /// Optional password to require for interacting with the API
    #[arg(long, env = "STROMPRISER_AUTH_PASSWORD")]
    pub password: Option<String>,
}

pub struct Settings {
    pub logging: LoggingLevel,
    pub password: Option<String>,
}

pub fn get_settings() -> Settings {
    let cli = Cli::parse();

    Settings {
        logging: cli.logging.unwrap_or(LoggingLevel::Info),
        password: cli.password,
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
