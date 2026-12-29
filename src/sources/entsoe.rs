// Make sure CurveType is correct
// https://eepublicdownloads.entsoe.eu/clean-documents/EDI/Library/cim_based/Introduction_of_different_Timeseries_possibilities__curvetypes__with_ENTSO-E_electronic_document_v1.4.pdf
// https://transparencyplatform.zendesk.com/hc/en-us/articles/30262342482961-CurveType-A01-vs-CurveType-A03

use crate::{
    core::{
        delivery_area::DeliveryArea,
        http_client::HTTP_CLIENT,
        price_source::{PriceSource, SourceFetchError},
        pricing_data::{PriceEntry, PricingData},
        time::{DURATION_15MIN, DURATION_24HOUR, Time},
    },
    integrations::currency_exchange::{CurrencyExchange, ForeignCurrency},
};
use serde::Deserialize;
use tracing::debug;

#[derive(Debug)]
pub struct EntsoePriceSource {
    api_key: String,
    base_url: String,
}

impl EntsoePriceSource {
    /// Creates a new instance of the ENTSO-E price source, with a custom base URL.
    /// See [EntsoePriceSource::new] to use the default base URL.
    // Useful for integration testing.
    pub fn new_with_base_url(api_key: &str, base_url: &str) -> Self {
        EntsoePriceSource {
            api_key: api_key.into(),
            base_url: base_url.into(),
        }
    }

    /// Creates a new instance of the ENTSO-E price source.
    /// See [EntsoePriceSource::new_with_base_url] to use a custom base URL.
    pub fn new(api_key: &str) -> Self {
        EntsoePriceSource::new_with_base_url(api_key, "https://web-api.tp.entsoe.eu/")
    }

    /// Gets the API URL used to fetch day-ahead price data from ENTSO-E.
    // https://documenter.getpostman.com/view/7009892/2s93JtP3F6#3b383df0-ada2-49fe-9a50-98b1bb201c6b
    // Beware of awkward time format used by ENTOS-E.
    fn get_api_url(&self, area: DeliveryArea, start: Time, end: Time) -> String {
        format!(
            "{base}api?documentType=A44&out_Domain={eic}&in_Domain={eic}&periodStart={start}&periodEnd={end}&securityToken={key}",
            base = self.base_url,
            eic = area.to_eic(),
            start = start.format_utc("%Y%m%d%H%M"),
            end = end.format_utc("%Y%m%d%H%M"),
            key = self.api_key
        )
    }
}

#[async_trait::async_trait]
impl PriceSource for EntsoePriceSource {
    async fn pricing_data_24h(
        &self,
        start_day: Time,
        area_code: DeliveryArea,
        exchange_rates: &CurrencyExchange,
    ) -> Result<PricingData, SourceFetchError> {
        let url = self.get_api_url(area_code, start_day, start_day.plus(DURATION_24HOUR));
        // debug!("ENTSO-E url is {url}"); // TODO: Add logging without leaking API-key (#9)

        // Off-spec authentication method, header `SECURITY_TOKEN`.
        // https://transparencyplatform.zendesk.com/hc/en-us/articles/15854497223188-Post-Method.
        let request = HTTP_CLIENT.get(url).send().await?;

        // ENTSO-E nearly always returns 200 OK, even if it finds no data.
        if request.status() == 401 {
            Err(SourceFetchError::ServerError)?
        }

        let text_contents = &request
            .text()
            .await?
            .replace("Z</start>", ":00Z</start>") // ENTSO-E start and end timestamp is off-spec
            .replace("Z</end>", ":00Z</end>");

        let parsed: ApiResponseDocument = quick_xml::de::from_str(text_contents)
            .map_err(SourceFetchError::XmlDeserializationError)?;

        let data = match parsed {
            ApiResponseDocument::Ack(reason) => {
                // Most reliable way to detect error type unfortunately.
                if reason
                    .reason
                    .text
                    .contains("No matching data found for Data item ENERGY_PRICES")
                {
                    Err(SourceFetchError::MissingForDate)?;
                };

                Err(SourceFetchError::ServerError)?
            }

            ApiResponseDocument::Data(data) => data,
        };

        let start = Time::parse_datetime_iso(&data.time_interval.start)?;

        let mut periods = PricingData {
            delivery_area: area_code,
            entries: vec![],
            target_start: start,
            target_end: start.plus(DURATION_24HOUR),
        };

        let exchange_rate: f32 = exchange_rates
            .get_or_fetch(ForeignCurrency::Euro)
            .await
            .ok_or(SourceFetchError::MissingExchangeRate)?;

        // ENTSO-E's API skips positions when the price is the same.
        let mut last_position = 0;

        for point in data.time_series.period.points {
            // Checks is one or more positions has been skipped between the previous and current.
            if point.position - 1 > last_position {
                let period = periods
                    .entries
                    .last_mut()
                    .expect("price entry should exist when position is >1");

                let skipped_count = point.position - last_position - 1;
                period.end_time = period.end_time.plus(DURATION_15MIN * skipped_count as i32);
                debug!(
                    "increasing end time of period starting at {:?} due to {skipped_count} skipped entries. New end is {:?}",
                    period.start_time, period.end_time
                );
            }
            last_position = point.position;

            // Prices are in EUR per megawatt-hour, divide by 1000 for EUR per kilowatt-hour.
            let price_eur = point.price / 1000f64;
            // point.position is the index in 15 minute intervals, 1-based indexing
            // TODO: 15min is included in the XML somewhere
            let point_start = start.plus(DURATION_15MIN * (point.position - 1) as i32);
            let point_end = point_start.plus(DURATION_15MIN);

            debug!("pushing {price_eur}€ for {point_start:?}—{point_end:?}");
            periods.entries.push(PriceEntry {
                start_time: point_start,
                end_time: point_end,
                price_nok: price_eur * f64::from(exchange_rate),
            });
        }

        Ok(periods)
    }

    fn check_config(&self) -> bool {
        // TODO: Consider checking if the API key works.
        // TODO: Check if UUID
        true
    }
}

#[derive(Deserialize, Debug)]
enum ApiResponseDocument {
    #[serde(rename = "Acknowledgement_MarketDocument")]
    Ack(ApiAck),
    #[serde(rename = "Publication_MarketDocument")]
    Data(ApiData),
}

#[derive(Deserialize, Debug)]
struct ApiAck {
    #[serde(rename = "Reason")]
    reason: ApiFailureReason,
}

#[derive(Deserialize, Debug)]
struct ApiData {
    #[serde(rename = "period.timeInterval")]
    time_interval: ApiTimeInterval,
    #[serde(rename = "TimeSeries")]
    time_series: ApiTimeSeries,
}

#[derive(Deserialize, Debug)]
struct ApiFailureReason {
    text: String,
}

#[derive(Deserialize, Debug)]
struct ApiTimeInterval {
    start: String,
    // end: String, // TODO: use
}

#[derive(Deserialize, Debug)]
struct ApiTimeSeries {
    #[serde(rename = "Period")]
    period: ApiPeriod,
}

#[derive(Deserialize, Debug)]
struct ApiPeriod {
    #[serde(rename = "Point")]
    points: Vec<ApiPoint>,
}

#[derive(Deserialize, Debug)]
struct ApiPoint {
    position: u32,
    #[serde(rename = "price.amount")]
    price: f64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use googletest::prelude::*;

    #[gtest]
    fn test_get_api_url_first_day() {
        let url = EntsoePriceSource::new("fake-api-key").get_api_url(
            DeliveryArea::NO1,
            Time::date(2027, 01, 01).clock(00, 00, 00),
            Time::date(2027, 01, 02).clock(00, 00, 00),
        );
        expect_that!(
            url,
            eq(
                "https://web-api.tp.entsoe.eu/api?documentType=A44&out_Domain=10YNO-1--------2&in_Domain=10YNO-1--------2&periodStart=202612312300&periodEnd=202701012300&securityToken=fake-api-key"
            )
        );
    }

    #[gtest]
    fn test_get_api_url_last_day() {
        let url = EntsoePriceSource::new("fake-api-key").get_api_url(
            DeliveryArea::NO1,
            Time::date(2025, 12, 29).clock(00, 00, 00),
            Time::date(2025, 12, 30).clock(00, 00, 00),
        );
        expect_that!(
            url,
            eq(
                "https://web-api.tp.entsoe.eu/api?documentType=A44&out_Domain=10YNO-1--------2&in_Domain=10YNO-1--------2&periodStart=202512282300&periodEnd=202512292300&securityToken=fake-api-key"
            )
        );
    }

    #[gtest]
    fn test_get_api_url_custom_base() {
        let url = EntsoePriceSource::new_with_base_url("fake-api-key", "https://example.com/")
            .get_api_url(
                DeliveryArea::NO1,
                Time::date(2025, 12, 29).clock(00, 00, 00),
                Time::date(2025, 12, 30).clock(00, 00, 00),
            );
        expect_that!(
            url,
            eq(
                "https://example.com/api?documentType=A44&out_Domain=10YNO-1--------2&in_Domain=10YNO-1--------2&periodStart=202512282300&periodEnd=202512292300&securityToken=fake-api-key"
            )
        );
    }
}
