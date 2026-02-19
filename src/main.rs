use dotenvy::dotenv;
use std::{
    collections::HashMap,
    sync::{Arc, RwLock},
};
use strompriser::{
    AppState, cli, configure_router,
    core::{currency::CurrencyExchange, fees::FeeConfig, price_source::PriceSourceContainer},
    sources::{entsoe::EntsoePriceSource, nordpool::NordPoolPriceSource},
};
use tracing::info;

#[tokio::main]
async fn main() {
    let _ = dotenv();
    let settings = match cli::get_settings() {
        Ok(settings) => settings,
        Err(e) => {
            panic!("Failure when parsing configuration: {e}");
        }
    };
    tracing_subscriber::fmt()
        .with_max_level(settings.logging)
        .init();

    info!("Strompriser");
    info!("-----------");
    info!("");

    let mut price_sources: Vec<Arc<PriceSourceContainer>> = vec![Arc::new(
        PriceSourceContainer::new("Nord Pool", Box::new(NordPoolPriceSource::default())),
    )];

    if let Some(key) = settings.entsoe_api_key {
        price_sources.push(Arc::new(PriceSourceContainer::new(
            "ENTSO-E",
            Box::new(EntsoePriceSource::new(&key)),
        )));
    }

    info!("Price sources ({}):", price_sources.len());
    for price_source in &price_sources {
        info!("  → {}", price_source.name);
    }
    info!("");
    info!("Fees and taxes:");
    info!("  → Energy tax day:\t{}\tNOK/kWh", settings.energy_tax_day);
    info!(
        "  → Energy tax night:\t{}\tNOK/kWh",
        settings.energy_tax_night
    );
    info!("");
    info!("-----------");
    info!("");

    let state = AppState {
        sources: price_sources,
        fee_config: Arc::new(FeeConfig {
            energy_tax_day: settings.energy_tax_day,
            energy_tax_night: settings.energy_tax_night,
        }),
        price_data: Arc::new(RwLock::new(HashMap::new())),
        delivery_areas: settings.delivery_areas,
        exchange_rates: CurrencyExchange::default(),
    };

    let http_state = state.clone();

    tokio::spawn(async {
        let router = configure_router(http_state);
        info!("Starting to serve HTTP");
        strompriser::serve(router).await;
    });

    strompriser::scheduler(&state).await;
}
