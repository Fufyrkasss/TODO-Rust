use crate::models::login::LoginRequest;
use crate::models::state::AppState;
use crate::models::user::Role;

use axum::{
    extract::State,
    Json,
    response::IntoResponse,
    http::HeaderMap,
};

use crate::db::user::get_user_by_name;
use crate::token_auth::create::create_token;

pub async fn login_handler(
    State(state): State<AppState>,
    Json(data): Json<LoginRequest>,
) -> impl IntoResponse {

    let user = {
        let conn = state.conn.lock().unwrap();

        match get_user_by_name(&conn, &data.name) {
            Ok(user) => user,

            Err(_) => {
                return Json(serde_json::json!({
                    "error": "User not found"
                })).into_response();
            }
        }
    };

    if user.password != data.password {
        return Json(serde_json::json!({
            "error": "Incorrect password"
        })).into_response();
    }

    let token = create_token(
        user.id,
        match user.role {
            Role::Admin => "admin".to_string(),
            Role::User => "user".to_string(),
            Role::None => "none".to_string(),
        },
        24,
    );
    let mut headers = HeaderMap::new();

    headers.insert(
        "Set-Cookie",
        format!("token={}; HttpOnly; Path=/", token)
            .parse()
            .unwrap(),
    );
    (
        headers,
        Json(serde_json::json!({
            "message": "Login completed"
        })),
    ).into_response()
}