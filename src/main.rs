use axum::{
    Router,
    middleware::from_fn_with_state,
    routing::{get, patch, post},
};
use std::sync::{Arc, Mutex};
use tower_http::services::ServeDir;

mod api;
mod db;
mod handlers;
mod hash;
mod middleware_auth;
mod models;
mod token_auth;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let state = models::state::AppState {
        conn: Arc::new(Mutex::new(db::connect().unwrap())),
    };
    db::init::init_db(&state.conn.lock().unwrap()).unwrap();

    let public_api_routes = Router::new()
        .route("/register", post(api::register::register_handler))
        .route("/login", post(api::login::login_handler))
        .route("/logout", post(api::logout::logout_handler));

    let user_api_routes = Router::new()
        .route("/me", get(api::user::get_current_user))
        .route("/my_tasks", get(api::tasks::get_my_tasks_handler))
        .route("/create_task", post(api::tasks::create_task_handler))
        .route("/get_all_tasks", get(api::tasks::get_all_tasks_handler))
        .layer(from_fn_with_state(
            state.clone(),
            middleware_auth::auth_user::user_middleware,
        ));

    let admin_api_routes = Router::new()
        .route("/edit_task", patch(api::tasks::edit_task_handler))
        .route("/get_all_users", get(api::user::get_all_users_handler))
        .route("/edit_user", patch(api::user::edit_user_handler))
        .layer(from_fn_with_state(
            state.clone(),
            middleware_auth::auth_admin::admin_middleware,
        ));

    let public_routes = Router::new()
        .route("/sign_up", get(handlers::signup::sign_up_handler))
        .route("/log_in", get(handlers::login::login_handler));

    let admin_routes = Router::new()
        .route("/admin", get(handlers::admin::admin_handler))
        .layer(from_fn_with_state(
            state.clone(),
            middleware_auth::auth_admin::admin_middleware,
        ));

    let user_routes = Router::new()
        .route("/all_tasks", get(handlers::all_tasks::all_tasks_handler))
        .route("/my_user", get(handlers::user::user_handler))
        .route("/take_task", post(api::tasks::take_task_handler))
        .route("/complete_task", post(api::tasks::complete_task_handler))
        .layer(from_fn_with_state(
            state.clone(),
            middleware_auth::auth_user::user_middleware,
        ));

    let app = public_routes
        .merge(user_routes)
        .merge(admin_routes)
        .merge(public_api_routes)
        .merge(user_api_routes)
        .merge(admin_api_routes)
        .nest_service("/static", ServeDir::new("static"))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    axum::serve(listener, app).await.unwrap();
}
