use axum::response::Html;

pub async fn all_tasks_handler() -> Html<&'static str> {
    Html(include_str!("../../static/all_tasks/tasks.html"))
}