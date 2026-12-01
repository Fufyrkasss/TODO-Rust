use axum::{
    extract::State,
    Json,
    response::IntoResponse,
    http::HeaderMap,
};
use crate::models::register::RegisterRequest;
use crate::models::state::AppState;
use crate::db::user::create_user;
use crate::token_auth::create::create_token;
use crate::hash::password_hashing::hash_password;

pub async fn register_handler(
    State(state): State<AppState>,
    Json(data): Json<RegisterRequest>,
) -> impl IntoResponse {
    let conn = state.conn.lock().unwrap();
    let password = hash_password(&data.password).unwrap();
    let user_id = match create_user(
        &conn,
        &data.name,
        &data.email,
        &password,
    ) {
        Ok(id) => id,

        Err(e) => {
            return Json(serde_json::json!({
                "error": e.to_string()
            })).into_response();
        }
    };
    let token = create_token(
        user_id,
        "user".to_string(),
        24,
    );

    let mut headers = HeaderMap::new();

    headers.insert(
        "Set-Cookie",
        format!("token={}; HttpOnly; Path=/", token)
            .parse()
            .unwrap(),
    );

    return (
        headers,
        Json(serde_json::json!({
            "message": "Registration completed"
        })),
    ).into_response();
}