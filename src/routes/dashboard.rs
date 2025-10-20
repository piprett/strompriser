use crate::AppState;
use askama::Template;
use axum::{extract::State, response::Html};
use std::fmt::Display;

#[derive(PartialEq)]
pub enum SourceStatus {
    OK,
    ERR,
    CONFIG,
}

impl Display for SourceStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            SourceStatus::OK => "OK",
            SourceStatus::ERR => "Error",
            SourceStatus::CONFIG => "Missing config",
        })
    }
}

pub struct AnonymizedSource {
    pub name: String,
    pub status: SourceStatus,
}

#[derive(Template)]
#[template(path = "index.html")]
struct IndexTemplate {
    sources: Vec<AnonymizedSource>,
}

pub async fn get_dashboard(State(state): State<AppState>) -> Html<String> {
    let mut sources: Vec<AnonymizedSource> = vec![];

    for source in state.sources {
        sources.push(AnonymizedSource {
            name: source.name.to_string(),
            status: if source.failed_at.is_some() {
                SourceStatus::ERR
            } else if !source.source.check_config() {
                SourceStatus::CONFIG
            } else {
                SourceStatus::OK
            },
        });
    }

    Html(IndexTemplate { sources }.render().unwrap())
}
