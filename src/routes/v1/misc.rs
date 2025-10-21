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
