pub mod cli;
pub mod energiledd;
pub mod sources;
pub mod utils;

use chrono::{DateTime, Utc};
use dotenvy::dotenv;
use energiledd::Energiledd;
use sources::nordpool::NordpoolPriceSource;
use rumqttc::{MqttOptions, QoS};
use serde::Serialize;
use std::time::Duration;
use tokio::time;
use tracing::{info, warn};

#[tokio::main]
async fn main() {
    let _ = dotenv();
    let settings = cli::get_settings();
    tracing_subscriber::fmt()
        .with_max_level(settings.logging.unwrap_or(cli::LoggingLevel::Info))
        .init();

    info!("Fetching prices");
    let prices = fetch_prices(settings.area_code.unwrap_or("NO2".into())).await;
    let serialized_data = serde_json::to_string(&prices).unwrap();
    info!("Prices: {prices:#?}");
    info!("Serialized: {serialized_data}");

    info!("Connecting to MQTT on host {}:1883", settings.mqtt_host);
    let mut mqtt_options = MqttOptions::new("strompriser", settings.mqtt_host, 1883);
    mqtt_options.set_keep_alive(Duration::from_secs(5));
    let (client, mut connection) = rumqttc::AsyncClient::new(mqtt_options, 10);

    tokio::spawn(async move {
        info!("Starting event propagation");

        while let Ok(event) = connection.poll().await {
            info!("MQTT: {:?}", event);
        }
    });

    info!("Queued data to topic {}", settings.mqtt_topic);
    client
        .publish(settings.mqtt_topic, QoS::AtLeastOnce, true, serialized_data)
        .await
        .unwrap();

    time::sleep(Duration::from_secs(2)).await;
    info!("Exiting");
}

#[derive(Debug, Serialize)]
struct MqttPricesOutput {
    /// Starting date of format YYYY-MM-DD.
    /// First hour of the day is the first hour in prices vector.
    #[serde(rename = "timestamp1")]
    pub day1: String,

    /// Ending date of format YYYY-MM-DD.
    /// Last hour of the day in UTC is the last element in the prices vector.
    #[serde(rename = "timestamp2")]
    pub day2: String,

    /// Vector containing exactly 48 floats representing NOK price of the hear.
    /// First entry is 00:00 → 01:00 during UTC based on day1
    pub prices: Vec<f64>,
}

/// Fetches prices from the price sources.
/// In the case of both datasources missing an hour, take the average between previous and next filled hour.
/// If unable to get data, return None.
async fn fetch_prices(area: String) -> Option<MqttPricesOutput> {
    let price_sources = vec![NordpoolPriceSource { area_code: area }];

    info!(
        "Loaded {} price sources: {price_sources:#?}",
        &price_sources.len()
    );

    let (today_date, tomorrow_date) = utils::get_dates();
    let mut prices = vec![];

    for (day_index, day) in vec![today_date, tomorrow_date].iter().enumerate() {
        for price_source in &price_sources {
            let day = match price_source.fetch_24hr_prices(*day).await {
                Ok(today) => today,
                Err(err) => {
                    warn!("Nordpool failed with error: {err}. Continuing with next price source");
                    continue;
                }
            };

            for datapoint in day {
                // todo: check is index matches datapoint.hour
                let hour_index = datapoint.hour_index as usize + 24 * day_index;

                match datapoint.price_nok {
                    None => warn!("Missing hour {} on day {}", datapoint.hour_index, day_index),
                    Some(price) => match prices.get(hour_index) {
                        None => {
                            prices.insert(
                                hour_index,
                                utils::round_to_decimals(
                                    price * 1.25
                                        + Energiledd::from_datetime(DateTime::from(
                                            datapoint.start_time,
                                        ))
                                        .get_price(),
                                    3,
                                ),
                            );
                        }
                        Some(old_price) => {
                            if *old_price != price {
                                warn!("Found price which didn't match with previous price sources at hour {}. Using old price", datapoint.hour_index);
                            }
                        }
                    },
                };
            }

            if prices.len() >= 48 {
                break;
            }
        }
    }

    // todo: average out missing hours
    // todo: return none if missing >= 2 consecutive hours

    Some(MqttPricesOutput {
        day1: utils::datetime_to_yyyy_mm_dd(today_date),
        day2: utils::datetime_to_yyyy_mm_dd(tomorrow_date),
        prices,
    })
}

#[derive(Debug)]
pub struct HourPriceOutput {
    pub hour_index: u32,
    pub start_time: DateTime<Utc>,
    pub price_nok: Option<f64>,
}

pub trait PriceSource {
    /// Fetches prices for starting hour + 24 hours.
    /// Should return an error if an unrecoverable error occoured.
    /// An error should not be return if hour(s) are missing, instead use Option::None.
    fn fetch_24hr_prices(
        &self,
        start: DateTime<Utc>,
    ) -> impl std::future::Future<
        Output = Result<Vec<HourPriceOutput>, Box<dyn std::error::Error + Send + Sync>>,
    > + Send;
}
