// Make sure CurveType is correct
// https://eepublicdownloads.entsoe.eu/clean-documents/EDI/Library/cim_based/Introduction_of_different_Timeseries_possibilities__curvetypes__with_ENTSO-E_electronic_document_v1.4.pdf
// https://transparencyplatform.zendesk.com/hc/en-us/articles/30262342482961-CurveType-A01-vs-CurveType-A03

use crate::sources::{PricePeriods, PriceSource, SourceError};
use chrono::{DateTime, Utc};

#[derive(Debug)]
pub struct EntsoePriceSource {
    // pub api_key: String,
}

// TODO: Create enum of PriceAreas. https://transparencyplatform.zendesk.com/hc/en-us/articles/15885757676308-Area-List-with-Energy-Identification-Code-EIC

#[async_trait::async_trait]
impl PriceSource for EntsoePriceSource {
    async fn price_periods_24h(
        &self,
        start_day: DateTime<Utc>,
        area: &str,
    ) -> Result<PricePeriods, SourceError> {
        todo!()
    }

    fn name(&self) -> String {
        "ENTSO-E".to_string()
    }

    fn check_config(&self) -> bool {
        true
    }
}
