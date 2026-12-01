use axum::{
    extract::{Request, State},
    response::IntoResponse,
    Json,
    http::HeaderMap,
};

use crate::{
    db::task::get_tasks_by_creator,
    models::state::AppState,
    token_auth::validate::validate_token,
    models::task::CreateTaskRequest,
    db::task::create_task as create_task_db,
    db::task::get_all_tasks,
    db::task::update_task,
    db::task::take_task,
    db::task::complete_task,
    models::task::TaskIdRequest,
    models::task::EditTaskRequest,
};

pub async fn get_my_tasks_handler(
    State(state): State<AppState>,
    request: Request,
) -> impl IntoResponse {

    let token = match request.headers().get("cookie") {
        Some(cookie) => {
            let cookie = match cookie.to_str() {
                Ok(cookie) => cookie,
                Err(_) => {
                    return Json(serde_json::json!({
                        "error": "Invalid cookie"
                    }));
                }
            };

            let mut token = None;

            for part in cookie.split(';') {
                let part = part.trim();

                if let Some(value) = part.strip_prefix("token=") {
                    token = Some(value.to_string());
                    break;
                }
            }

            match token {
                Some(token) => token,
                None => {
                    return Json(serde_json::json!({
                        "error": "Token not found"
                    }));
                }
            }
        }

        None => {
            return Json(serde_json::json!({
                "error": "Cookie not found"
            }));
        }
    };

    let conn = state.conn.lock().unwrap();

    let user = match validate_token(&token, &conn) {
        Ok(user) => user,
        Err(_) => {
            return Json(serde_json::json!({
                "error": "Invalid token"
            }));
        }
    };

    let tasks = match get_tasks_by_creator(&conn, user.id) {
        Ok(tasks) => tasks,
        Err(_) => {
            return Json(serde_json::json!({
                "error": "Failed to get tasks"
            }));
        }
    };

    Json(serde_json::json!({
        "tasks": tasks
    }))
}

pub async fn create_task_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(data): Json<CreateTaskRequest>,
) -> impl IntoResponse {

    let token = match headers.get("cookie") {
        Some(cookie) => {
            let cookie = match cookie.to_str() {
                Ok(cookie) => cookie,
                Err(_) => {
                    return Json(serde_json::json!({
                        "error": "Invalid cookie"
                    }));
                }
            };

            let mut token = None;

            for part in cookie.split(';') {
                let part = part.trim();

                if let Some(value) = part.strip_prefix("token=") {
                    token = Some(value.to_string());
                    break;
                }
            }

            match token {
                Some(token) => token,
                None => {
                    return Json(serde_json::json!({
                        "error": "Token not found"
                    }));
                }
            }
        }

        None => {
            return Json(serde_json::json!({
                "error": "Cookie not found"
            }));
        }
    };

    let conn = state.conn.lock().unwrap();

    let user = match validate_token(&token, &conn) {
        Ok(user) => user,
        Err(_) => {
            return Json(serde_json::json!({
                "error": "Invalid token"
            }));
        }
    };

    match create_task_db(
        &conn,
        data.name,
        data.content,
        data.status,
        user.id,
        data.deadline,
    ) {
        Ok(_) => {
            Json(serde_json::json!({
                "message": "Task created"
            }))
        }

        Err(_) => {
            Json(serde_json::json!({
                "error": "Failed to create task"
            }))
        }
    }
}
pub async fn get_all_tasks_handler(
    State(state): State<AppState>,
) -> impl IntoResponse {
    let conn = state.conn.lock().unwrap();

    match get_all_tasks(&conn) {

        Ok(tasks) => {
            Json(serde_json::json!({
                "tasks": tasks
            }))
        }

        Err(_) => {
            Json(serde_json::json!({
                "error": "Failed to get tasks"
            }))
        }
    }
}
pub async fn edit_task_handler(
    State(state): State<AppState>,
    Json(data): Json<EditTaskRequest>,
) -> impl IntoResponse {

    let conn = state.conn.lock().unwrap();

    match update_task(
        &conn,
        data.id,
        data.name,
        data.content,
        data.status,
        data.deadline,
    ) {

        Ok(_) => {
            Json(serde_json::json!({
                "message": "Task updated"
            }))
        }

        Err(_) => {
            Json(serde_json::json!({
                "error": "Failed to update task"
            }))
        }
    }
}
pub async fn take_task_handler(
    State(state): State<AppState>,
    Json(data): Json<TaskIdRequest>,
) -> impl IntoResponse {

    let conn = state.conn.lock().unwrap();

    match take_task(&conn, data.id) {

        Ok(_) => {
            Json(serde_json::json!({
                "message": "Task taken"
            }))
        }

        Err(_) => {
            Json(serde_json::json!({
                "error": "Failed to take task"
            }))
        }
    }
}
pub async fn complete_task_handler(
    State(state): State<AppState>,
    Json(data): Json<TaskIdRequest>,
) -> impl IntoResponse {

    let conn = state.conn.lock().unwrap();

    match complete_task(&conn, data.id) {

        Ok(_) => {
            Json(serde_json::json!({
                "message": "Task completed"
            }))
        }

        Err(_) => {
            Json(serde_json::json!({
                "error": "Failed to complete task"
            }))
        }
    }
}