use axum::response::Html;

const CONTENTS_RAW: &str = include_str!("../../templates/index.html");
const HTML: Html<&'static str> = Html(CONTENTS_RAW);

/// Serves a basic, static, homepage showing that Strompriser is running on the port.
pub async fn index() -> Html<&'static str> {
    HTML
}
