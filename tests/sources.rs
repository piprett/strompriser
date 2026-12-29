pub mod common;

use googletest::prelude::*;
use strompriser::{
    core::{
        delivery_area::DeliveryArea, http_client::DISABLE_HTTP_PROTECTIONS,
        price_source::PriceSource, time::Time,
    },
    integrations::currency_exchange::CurrencyExchange,
    sources::nordpool::NordPoolPriceSource,
};
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{header_exists, method, path, query_param},
};

#[gtest]
#[tokio::test]
async fn nordpool_fetcher() {
    DISABLE_HTTP_PROTECTIONS.set(true).unwrap();
    let mock_server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/api/DayAheadPrices"))
        .and(query_param("currency", "NOK"))
        .and(query_param("market", "DayAhead"))
        .and(query_param("deliveryArea", "NO2"))
        .and(query_param("date", "2026-02-20"))
        .and(header_exists("User-Agent"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(
            include_str!("./common/nordpool-upstream-response.json"),
            "application/json",
        ))
        .expect(1)
        .named("Nord Pool Mock DayAheadPrices")
        .mount(&mock_server)
        .await;

    let base_url = format!(
        "{}/api/DayAheadPrices?currency=NOK&market=DayAhead&deliveryArea=NO2&date=2026-02-20",
        mock_server.uri()
    );

    let source = NordPoolPriceSource::new_with_base_url(&base_url);

    let response = source
        .pricing_data_24h(
            Time::date(2026, 02, 20),
            DeliveryArea::NO2,
            &CurrencyExchange::default(),
        )
        .await
        .unwrap();

    expect_that!(response.delivery_area, eq(DeliveryArea::NO2));
    expect_that!(response.target_start, eq(Time::date(2026, 02, 20)));
    expect_that!(response.target_end, eq(Time::date(2026, 02, 21)));
    expect_that!(response.missing_timeslots(), is_empty());

    let hourly = response.to_price_by_hour().unwrap();
    let target_hourly: Vec<f64> = vec![
        1.0, 0.99, 0.99, 0.98, 0.97, 0.99, 1.08, 1.22, 1.26, 1.18, 1.04, 1.0, 0.98, 0.97, 0.96,
        0.99, 1.02, 1.06, 1.05, 1.03, 1.01, 0.96, 0.92, 0.86,
    ];
    expect_that!(*hourly, eq(target_hourly));
}
