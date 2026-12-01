use argon2::{
    Argon2,
    password_hash::{
        PasswordHash,
        PasswordVerifier,
    },
};
pub fn verify_password(
    password: &str,
    hash: &str,
) -> bool {

    let parsed_hash =
        match PasswordHash::new(hash) {
            Ok(hash) => hash,
            Err(_) => return false,
        };

    Argon2::default()
        .verify_password(
            password.as_bytes(),
            &parsed_hash,
        )
        .is_ok()
}