use rusqlite::Connection;

use crate::models::user::User;

use std::time::{
    SystemTime,
    UNIX_EPOCH
};

use std::env;

use super::model::{
    Payload,
    HmacSha256
};

use base64::{
    engine::general_purpose::URL_SAFE_NO_PAD,
    Engine
};

use hmac::Mac;

use crate::db::user::get_user_by_id;

pub fn validate_token(
    token: &str,
    conn: &Connection,
) -> Result<User, Box<dyn std::error::Error>> {
    let parts: Vec<&str> = token.split('.').collect();

    if parts.len() != 3 {
        return Err("Invalid token format".into());
    }

    let header = parts[0];
    let payload = parts[1];
    let signature = parts[2];

    let message = format!("{}.{}", header, payload);

    let secret = env::var("JWT_SECRET")?;

    let mut mac = <HmacSha256 as Mac>::new_from_slice(secret.as_bytes())
        .map_err(|_| "Hmac failed to create")?;

    mac.update(message.as_bytes());

    let signature = URL_SAFE_NO_PAD.decode(signature)?;

    mac.verify_slice(&signature)
        .map_err(|_| "Invalid token signature")?;

    let payload_bytes = URL_SAFE_NO_PAD.decode(payload)?;

    let payload: Payload =
        serde_json::from_slice(&payload_bytes)?;

    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)?
        .as_secs();

    if payload.exp < now {
        return Err("Token expired".into());
    }

    let user = get_user_by_id(conn, payload.user_id)?;

    Ok(user)
}