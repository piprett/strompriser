#![forbid(unsafe_code)]

pub mod cli;
pub mod energy_tax;
pub mod sources;
pub mod utils;

use crate::sources::PriceSource;
use dotenvy::dotenv;
use rumqttc::{MqttOptions, QoS};
use serde::Serialize;
use sources::nordpool::NordpoolPriceSource;
use std::time::Duration;
use tokio::time;
use tracing::{info, warn};

#[tokio::main]
async fn main() {
    let _ = dotenv();
    let settings = cli::get_settings();
    tracing_subscriber::fmt()
        .with_max_level(settings.logging)
        .init();

    info!("Strompriser");
    info!(" |> Price area:  {}", &settings.area_code);
    if let Some(mqtt_url) = &settings.mqtt_url {
        info!(" |> MQTT:  {}/{}", mqtt_url, settings.mqtt_topic);
    } else {
        info!(" |> MQTT:  Disabled");
    }

    let prices = fetch_prices(&settings.area_code).await;
    let serialized_data = serde_json::to_string(&prices).unwrap();
    info!("Prices: {prices:#?}");
    info!("Serialized: {serialized_data}");

    if let Some(mqtt_url) = settings.mqtt_url {
        info!("Connecting to MQTT");
        let mut mqtt_options = MqttOptions::parse_url(mqtt_url + "?client_id=strompriser")
            .expect("Unable to parse MQTT URL");
        mqtt_options.set_keep_alive(Duration::from_secs(5));
        let (client, mut connection) = rumqttc::AsyncClient::new(mqtt_options, 10);

        tokio::spawn(async move {
            info!("Starting MQTT event propagation");

            while let Ok(event) = connection.poll().await {
                info!("[MQTT] {:?}", event);
            }
        });

        info!("Queued data to topic {}", settings.mqtt_topic);
        client
            .publish(settings.mqtt_topic, QoS::AtLeastOnce, true, serialized_data)
            .await
            .unwrap();

        time::sleep(Duration::from_secs(2)).await;
    } else {
        info!("Missing MQTT host header, not broadcasting data");
    }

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
    /// The first entry is 00:00 → 01:00 during UTC based on day1
    pub prices: Vec<f64>,
}

/// Fetches prices from the price sources.
/// In the case of both data sources missing an hour, take the average between previous and next filled hour.
/// If unable to get data, return None.
/// TODO: Return Result not Option
async fn fetch_prices(area: &str) -> Option<MqttPricesOutput> {
    let price_sources = vec![NordpoolPriceSource {
        area_code: area.to_string(),
    }];

    info!(
        "Loaded {} price sources: {price_sources:#?}",
        &price_sources.len()
    );

    let (today_date, tomorrow_date) = utils::get_dates();
    let mut prices = vec![];

    for (_, day) in [today_date, tomorrow_date].iter().enumerate() {
        for price_source in &price_sources {
            let mut day = match price_source.price_periods_24h(*day).await {
                Ok(today) => today,
                Err(err) => {
                    warn!("Nordpool failed with error: {err}. Continuing with next price source");
                    continue;
                }
            };

            if !day.is_complete(today_date) {
                warn!("Incorrect amount of datapoints received. Continuing with next price source");
                continue;
            }

            day.taxify_mut();

            // Should never error due to `day.is_complete()`.
            prices.append(&mut day.to_price_by_hour().unwrap());
            break;
        }
    }

    Some(MqttPricesOutput {
        day1: utils::datetime_to_yyyy_mm_dd(today_date),
        day2: utils::datetime_to_yyyy_mm_dd(tomorrow_date),
        prices,
    })
}
