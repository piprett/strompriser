use dotenvy::dotenv;
use std::sync::Arc;
use strompriser::{
    cli, configure_router,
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
    info!("-----------");
    info!("");

    let router = configure_router(price_sources, settings.password.as_deref());
    strompriser::serve(router).await;
}
