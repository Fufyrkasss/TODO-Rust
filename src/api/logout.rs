use axum::{
    response::{IntoResponse, Redirect},
};

pub async fn logout_handler() -> impl IntoResponse {

    let cookie = "token=; Path=/; HttpOnly; Max-Age=0";

    (
        [
            ("Set-Cookie", cookie),
        ],
        Redirect::to("/log_in"),
    )
}