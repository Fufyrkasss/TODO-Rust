use serde::{Deserialize, Serialize};
use hmac::{Hmac};
use sha2::Sha256;

#[derive(Serialize, Deserialize)]
pub struct Header {
    pub alg: String,
    pub typ: String,
}
#[derive(Serialize, Deserialize)]
pub struct Payload {
    pub user_id: i32,
    pub role: String,
    pub exp: u64,
}

pub type HmacSha256 = Hmac<Sha256>;