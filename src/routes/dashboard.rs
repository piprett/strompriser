use axum::response::Html;

pub async fn get_dashboard() -> Html<&'static str> {
    Html(include_str!("../../templates/index.html"))
}
