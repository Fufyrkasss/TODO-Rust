use axum::{
    extract::{Request, State},
    response::IntoResponse,
    Json,
};

use crate::{
    models::state::AppState,
    token_auth::validate::validate_token,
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