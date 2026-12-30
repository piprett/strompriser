pub mod common;

use googletest::prelude::*;
use strompriser::{
    core::http_client::DISABLE_HTTP_PROTECTIONS,
    integrations::currency_exchange::{CurrencyExchange, ForeignCurrency},
};
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{header_exists, method, path, query_param},
};

#[gtest]
#[tokio::test]
async fn fetch_norges_bank_euro_rate() {
    DISABLE_HTTP_PROTECTIONS.set(true).unwrap();
    let mock_server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/api/data/EXR/B.EUR.NOK.SP"))
        .and(query_param("format", "sdmx-json"))
        .and(query_param("lastNObservations", "1"))
        .and(header_exists("User-Agent"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(
            include_str!("./mock/norgesbank-upstream-response.json"),
            "application/json",
        ))
        .expect(1)
        .named("Norges Bank Mock EUR Exchange Rate")
        .mount(&mock_server)
        .await;

    let exchange = CurrencyExchange::new_with_base_url(&format!("{}/", &mock_server.uri()));
    let response = exchange.get_or_fetch(ForeignCurrency::Euro).await.unwrap();

    expect_that!(response, eq(10.6435));
}
