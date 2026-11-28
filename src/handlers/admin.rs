use axum::response::Html;

pub async fn admin_handler() -> Html<&'static str> {
    Html(include_str!("../../static/admin/admin.html"))
}