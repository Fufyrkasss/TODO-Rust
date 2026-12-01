use argon2::{
    Argon2,
    password_hash::{
        PasswordHasher,
        SaltString,
    },
};

use rand::rngs::OsRng;

pub fn hash_password(
    password: &str
) -> Result<String, Box<dyn std::error::Error>> {

    let salt = SaltString::generate(&mut OsRng);

    let hash = Argon2::default()
        .hash_password(
            password.as_bytes(),
            &salt
        ).unwrap()
        .to_string();

    Ok(hash)
}