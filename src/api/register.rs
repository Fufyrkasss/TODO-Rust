use crate::{
    db::user::create_user,
    hash::password_hashing::hash_password,
    models::{register::RegisterRequest, state::AppState},
    token_auth::create::create_token,
};

use axum::{Json, extract::State, http::HeaderMap, response::IntoResponse};

pub async fn register_handler(
    State(state): State<AppState>,
    Json(data): Json<RegisterRequest>,
) -> impl IntoResponse {
    let password = hash_password(&data.password).unwrap();
    let conn = state.conn.lock().unwrap();
    
    let user_id = match create_user(&conn, &data.name, &data.email, &password) {
        Ok(id) => id,

        Err(e) => {
            return Json(serde_json::json!({
                "error": e.to_string()
            }))
            .into_response();
        }
    };
    let token = create_token(user_id, "user".to_string(), 24);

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
    )
        .into_response();
}
