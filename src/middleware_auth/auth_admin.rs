use crate::{
    models::{state::AppState, user::Role},
    token_auth::validate::validate_token,
};

use axum::{
    extract::{Request, State},
    middleware::Next,
    response::{IntoResponse, Redirect, Response},
};

pub async fn admin_middleware(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Response {
    let token = match request.headers().get("cookie") {
        Some(cookie) => {
            let cookie = match cookie.to_str() {
                Ok(cookie) => cookie,
                Err(_) => {
                    return Redirect::to("/my_user").into_response();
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
                    return Redirect::to("/my_user").into_response();
                }
            }
        }

        None => {
            return Redirect::to("/my_user").into_response();
        }
    };

    let is_admin = {
        let conn = state.conn.lock().unwrap();

        match validate_token(&token, &conn) {
            Ok(user) => match user.role {
                Role::Admin => true,
                Role::User => false,
                Role::None => false,
            },
            Err(_) => false,
        }
    };
    if is_admin {
        next.run(request).await
    } else {
        Redirect::to("/my_user").into_response()
    }
}
