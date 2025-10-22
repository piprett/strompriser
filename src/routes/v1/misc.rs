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
