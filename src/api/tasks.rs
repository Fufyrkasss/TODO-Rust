use axum::{
    Json,
    extract::{Request, State},
    http::HeaderMap,
    response::IntoResponse,
};

use crate::{
    db::task::{
        complete_task, create_task as create_task_db, get_all_tasks, get_tasks_by_creator,
        take_task, update_task,
    },
    models::{
        state::AppState,
        task::{CreateTaskRequest, EditTaskRequest, TaskIdRequest},
    },
    token_auth::{extract::get_token_from_header, validate::validate_token},
};

pub async fn get_my_tasks_handler(
    State(state): State<AppState>,
    request: Request,
) -> impl IntoResponse {
    let token = match get_token_from_header(request.headers()) {
        Ok(token) => token,
        Err(err) => {
            return Json(serde_json::json!({
                "error": err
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
    let token = match get_token_from_header(&headers) {
        Ok(token) => token,
        Err(err) => {
            return Json(serde_json::json!({
                "error": err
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
        Ok(_) => Json(serde_json::json!({
            "message": "Task created"
        })),

        Err(_) => Json(serde_json::json!({
            "error": "Failed to create task"
        })),
    }
}
pub async fn get_all_tasks_handler(State(state): State<AppState>) -> impl IntoResponse {
    let conn = state.conn.lock().unwrap();

    match get_all_tasks(&conn) {
        Ok(tasks) => Json(serde_json::json!({
            "tasks": tasks
        })),

        Err(_) => Json(serde_json::json!({
            "error": "Failed to get tasks"
        })),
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
        Ok(_) => Json(serde_json::json!({
            "message": "Task updated"
        })),

        Err(_) => Json(serde_json::json!({
            "error": "Failed to update task"
        })),
    }
}
pub async fn take_task_handler(
    State(state): State<AppState>,
    Json(data): Json<TaskIdRequest>,
) -> impl IntoResponse {
    let conn = state.conn.lock().unwrap();

    match take_task(&conn, data.id) {
        Ok(_) => Json(serde_json::json!({
            "message": "Task taken"
        })),

        Err(_) => Json(serde_json::json!({
            "error": "Failed to take task"
        })),
    }
}
pub async fn complete_task_handler(
    State(state): State<AppState>,
    Json(data): Json<TaskIdRequest>,
) -> impl IntoResponse {
    let conn = state.conn.lock().unwrap();

    match complete_task(&conn, data.id) {
        Ok(_) => Json(serde_json::json!({
            "message": "Task completed"
        })),

        Err(_) => Json(serde_json::json!({
            "error": "Failed to complete task"
        })),
    }
}
