use axum::{
    Json,
    extract::{Request, State},
    response::IntoResponse,
};

use crate::{
    db::user::{get_all_users, update_user},
    models::{state::AppState, user::EditUserRequest, user::Role},
    token_auth::{extract::get_token_from_header, validate::validate_token},
};

pub async fn get_current_user(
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

    Json(serde_json::json!({
        "id": user.id,
        "name": user.name,
        "email": user.email,
        "role": match user.role {
            Role::Admin => "admin",
            Role::User => "user",
            Role::None => "none",
        }
    }))
}
pub async fn get_all_users_handler(State(state): State<AppState>) -> impl IntoResponse {
    let conn = state.conn.lock().unwrap();

    match get_all_users(&conn) {
        Ok(users) => Json(serde_json::json!({
            "users": users
        })),

        Err(_) => Json(serde_json::json!({
            "error": "Failed to get users"
        })),
    }
}
pub async fn edit_user_handler(
    State(state): State<AppState>,
    Json(data): Json<EditUserRequest>,
) -> impl IntoResponse {
    let conn = state.conn.lock().unwrap();

    match update_user(&conn, data.id, data.name, data.email, data.role) {
        Ok(_) => Json(serde_json::json!({
            "message": "User updated"
        })),

        Err(_) => Json(serde_json::json!({
            "error": "Failed to update user"
        })),
    }
}
