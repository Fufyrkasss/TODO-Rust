use axum::response::Html;

pub async fn admin_handler() -> Html<&'static str> {
    Html(include_str!("../private_html/admin/admin.html"))
}
