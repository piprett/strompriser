use crate::AppState;
use axum::{Json, extract::State};
use serde::Serialize;

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct StrompriserInstanceMetadata {
    version: &'static str,
    enabled_sources: Vec<&'static str>,
}

pub async fn instance_metadata(State(state): State<AppState>) -> Json<StrompriserInstanceMetadata> {
    Json(StrompriserInstanceMetadata {
        version: env!("CARGO_PKG_VERSION"),
        enabled_sources: state.sources.iter().map(|v| v.name).collect(),
    })
}

pub async fn security_txt() -> &'static str {
    "Contact: https://github.com/piprett/strompriser/security
Expires: 2027-06-14T00:00:00.000Z
Acknowledgments: https://github.com/piprett/strompriser/security
Preferred-Languages: en
Policy: https://github.com/piprett/strompriser/security"
}

#[cfg(test)]
mod tests {
    use super::*;
    use googletest::prelude::*;
    use jiff::{Span, Timestamp, ZonedDateTime};
    use std::collections::HashMap;

    #[gtest]
    #[tokio::test]
    async fn security_txt_expiry() {
        let mut entries = HashMap::new();

        for line in security_txt().await.lines() {
            let (key, value) = line.split_once(": ").unwrap();
            entries.insert(key, value);
        }

        let expiry_str = entries.get("Expires").unwrap();
        let expiry = expiry_str
            .parse::<Timestamp>()
            .unwrap()
            .in_tz("UTC")
            .unwrap();
        expect_that!(expiry, gt(ZonedDateTime::now() + Span::new().days(14)));
    }
}
