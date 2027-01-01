use dotenvy::dotenv;
use std::{
    collections::HashMap,
    sync::{Arc, RwLock},
};
use strompriser::{
    AppState, cli, configure_router,
    core::{http_client::USER_AGENT, price_source::PriceSourceContainer},
    integrations::currency_exchange::CurrencyExchange,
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

    println!("\n{USER_AGENT}\n");

    let mut price_sources: Vec<Arc<PriceSourceContainer>> = vec![Arc::new(
        PriceSourceContainer::new("Nord Pool", Box::new(NordPoolPriceSource::default())),
    )];

    if let Some(key) = settings.entsoe_api_key {
        price_sources.push(Arc::new(PriceSourceContainer::new(
            "ENTSO-E",
            Box::new(EntsoePriceSource::new(&key)),
        )));
    }

    println!("Price sources ({}):", price_sources.len());
    for price_source in &price_sources {
        println!("  → {}", price_source.name);
    }
    println!("\nFees and taxes:");
    println!(
        "  → VAT:\t\t{}\t%",
        (settings.fee_config.vat_multiplier - 1.0) * 100.0
    );
    println!(
        "  → Consumption tax:\t{}\tNOK/kWh",
        settings.fee_config.consumption_tax
    );
    println!(
        "  → Energy tax day:\t{}\tNOK/kWh",
        settings.fee_config.energy_tax_day
    );
    println!(
        "  → Energy tax night:\t{}\tNOK/kWh\n",
        settings.fee_config.energy_tax_night
    );

    let state = AppState {
        sources: price_sources,
        fee_config: Arc::new(settings.fee_config),
        price_data: Arc::new(RwLock::new(HashMap::new())),
        delivery_areas: settings.delivery_areas,
        exchange_rates: CurrencyExchange::default(),
    };

    let http_state = state.clone();

    tokio::spawn(async {
        let router = configure_router(http_state);
        info!("starting HTTP server");
        strompriser::serve(router).await;
    });

    strompriser::scheduler(&state).await;
}
