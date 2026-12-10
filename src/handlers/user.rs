use axum::response::Html;

pub async fn user_handler() -> Html<&'static str> {
    Html(include_str!("../private_html/user/user_tasks.html"))
}
