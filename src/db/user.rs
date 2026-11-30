use rusqlite::{
    Connection,
    Result,
};
use crate::models::user::User;
use super::role::get_role_by_id;

pub fn get_user_by_id(conn: &Connection, id: i32) -> Result<User> {
    let user = conn.query_row(
        "SELECT * FROM user WHERE id = ?1",
        [id],
        |row| {
            Ok(User{
                id: row.get(0)?,
                name: row.get(1)?,
                email: row.get(2)?,
                password: row.get(3)?,
                role: get_role_by_id(conn, row.get(4)?)
            })
        }
    );
    user
}

pub fn create_user(conn: &Connection, name: &str, email: &str, password: &str) -> Result<i32, Box<dyn std::error::Error>> {
    
    let exists: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM user WHERE email = ?1)",
        [&email],
        |row| row.get(0),
    )?;

    if exists {
        return Err("Пользователь с таким email уже существует".into());
    }
    
    conn.execute("INSERT INTO user (name, email, password, role)
    VALUES (?1, ?2, ?3, ?4)",
    (
        name,
        email,
        password,
        2,
    ),
    )?;

    let user_id = conn.last_insert_rowid() as i32;

    Ok(user_id)
}

pub fn get_user_by_name(
    conn: &Connection,
    name: &str,
) -> Result<User, Box<dyn std::error::Error>> {
    let user = conn.query_row(
        "SELECT id, name, email, password, role
         FROM user
         WHERE name = ?1",
        [name],
        |row| {
            Ok(User {
                id: row.get(0)?,
                name: row.get(1)?,
                email: row.get(2)?,
                password: row.get(3)?,
                role: get_role_by_id(conn, row.get(4)?),
            })
        },
    )?;

    Ok(user)
}