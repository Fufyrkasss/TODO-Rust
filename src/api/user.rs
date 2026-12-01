use axum::{
    extract::{Request, State},
    response::IntoResponse,
    Json,
};

use crate::{
    models::state::AppState,
    models::user::EditUserRequest,
    token_auth::validate::validate_token,
    db::user::get_all_users,
    db::user::update_user,
};

pub async fn get_current_user(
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

    Json(serde_json::json!({
        "id": user.id,
        "name": user.name,
        "email": user.email,
        "role": match user.role {
            crate::models::user::Role::Admin => "admin",
            crate::models::user::Role::User => "user",
            crate::models::user::Role::None => "none",
        }
    }))
}
pub async fn get_all_users_handler(
    State(state): State<AppState>,
) -> impl IntoResponse {

    let conn = state.conn.lock().unwrap();

    match get_all_users(&conn) {

        Ok(users) => {
            Json(serde_json::json!({
                "users": users
            }))
        }

        Err(_) => {
            Json(serde_json::json!({
                "error": "Failed to get users"
            }))
        }
    }
}
pub async fn edit_user_handler(
    State(state): State<AppState>,
    Json(data): Json<EditUserRequest>,
) -> impl IntoResponse {

    let conn = state.conn.lock().unwrap();

    match update_user(
        &conn,
        data.id,
        data.name,
        data.email,
        data.role,
    ) {

        Ok(_) => {

            Json(serde_json::json!({
                "message": "User updated"
            }))

        }

        Err(_) => {

            Json(serde_json::json!({
                "error": "Failed to update user"
            }))

        }
    }
}