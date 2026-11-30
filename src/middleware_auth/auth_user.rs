use crate::models::state::AppState;
use crate::token_auth::validate::validate_token;

use axum::{
    extract::{Request, State},
    middleware::Next,
    response::{IntoResponse, Redirect, Response},
};

pub async fn user_middleware(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Response {
    let token = match request.headers().get("cookie") {
        Some(cookie) => {
            let cookie = match cookie.to_str() {
                Ok(cookie) => cookie,
                Err(_) => {
                    return Redirect::to("/sign_up").into_response();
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
                    return Redirect::to("/sign_up").into_response();
                }
            }
        }

        None => {
            return Redirect::to("/sign_up").into_response();
        }
    };

    let is_valid = {
        let conn = state.conn.lock().unwrap();
        validate_token(&token, &conn).is_ok()
    };
    if is_valid {
        next.run(request).await
    } else {
        Redirect::to("/sign_up").into_response()
    }
}