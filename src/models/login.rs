use serde::Deserialize;

#[derive(Deserialize)]
pub struct LoginRequest {
    pub name: String,
    pub password: String,
}
