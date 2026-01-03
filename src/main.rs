use dotenvy::dotenv;
use std::sync::Arc;
use strompriser::{
    AppState, cli, configure_router,
    core::fees::FeeConfig,
    sources::{PriceSourceContainer, nordpool::NordPoolPriceSource},
};
use tracing::info;

#[tokio::main]
async fn main() {
    let _ = dotenv();
    let settings = cli::get_settings();
    tracing_subscriber::fmt()
        .with_max_level(settings.logging)
        .init();

    info!("Strompriser");
    info!("-----------");
    info!("");

    let price_sources: Vec<Arc<PriceSourceContainer>> = vec![Arc::new(PriceSourceContainer::new(
        "Nord Pool",
        Box::new(NordPoolPriceSource {}),
    ))];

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
    };

    let router = configure_router(state);
    strompriser::serve(router).await;
}
