use axum::response::Html;

pub async fn all_tasks_handler() -> Html<&'static str> {
    Html(include_str!("../private_html/all_tasks/tasks.html"))
}
