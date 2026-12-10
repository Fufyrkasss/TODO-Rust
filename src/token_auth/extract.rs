use axum::http::HeaderMap;

pub fn get_token_from_header(headers: &HeaderMap) -> Result<String, &'static str> {
    let cookie = headers.get("cookie").ok_or("Cookie not found")?;

    let cookie = cookie.to_str().map_err(|_| "Invalid cookie")?;

    for part in cookie.split(';') {
        let part = part.trim();

        if let Some(value) = part.strip_prefix("token=") {
            return Ok(value.to_string());
        }
    }

    Err("Token not found")
}
