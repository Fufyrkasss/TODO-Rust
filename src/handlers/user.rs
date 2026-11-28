use axum::response::Html;

pub async fn user_handler() -> Html<&'static str> {
    Html(include_str!("../../static/user/user_tasks.html"))
}