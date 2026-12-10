use rusqlite::{Connection, Result};
use std::env;

use crate::hash::password_hashing::hash_password;

pub fn init_db(conn: &Connection) -> Result<()> {
    conn.execute(
        "CREATE TABLE IF NOT EXISTS role (
            id    INTEGER PRIMARY KEY,
            name  TEXT NOT NULL
        )",
        (),
    )?;
    conn.execute(
        "CREATE TABLE IF NOT EXISTS status (
            id       INTEGER PRIMARY KEY,
            name     TEXT NOT NULL
        )",
        (),
    )?;
    conn.execute(
        "CREATE TABLE IF NOT EXISTS user (
            id       INTEGER PRIMARY KEY,
            name     TEXT UNIQUE,
            email    TEXT UNIQUE,
            password TEXT NOT NULL,
            role     INTEGER,
            FOREIGN KEY (role) REFERENCES role(id)
        )",
        (),
    )?;
    conn.execute(
        "CREATE TABLE IF NOT EXISTS task (
            id       INTEGER PRIMARY KEY,
            name     TEXT NOT NULL,
            content  TEXT NOT NULL,
            status   INTEGER NOT NULL,
            creator  INTEGER NOT NULL,
            deadline TEXT NOT NULL,
            FOREIGN KEY (status) REFERENCES status(id),
            FOREIGN KEY (creator) REFERENCES user(id)
        )",
        (),
    )?;
    conn.execute(
        "INSERT OR IGNORE INTO status(id, name)
        VALUES (1, 'done')",
        (),
    )?;
    conn.execute(
        "INSERT OR IGNORE INTO status(id, name)
        VALUES (2, 'undone')",
        (),
    )?;
    conn.execute(
        "INSERT OR IGNORE INTO status(id, name)
        VALUES (3, 'in progress')",
        (),
    )?;
    conn.execute(
        "INSERT OR IGNORE INTO role(id, name)
        VALUES (1, 'admin')",
        (),
    )?;
    conn.execute(
        "INSERT OR IGNORE INTO role(id, name)
        VALUES (2, 'user')",
        (),
    )?;
    let password_from_env = env::var("ADMIN_PASSWORD").expect("ADMIN_PASSWORD not founded");
    let admin_password = hash_password(&password_from_env).unwrap();
    let admin_login = env::var("ADMIN_LOGIN").expect("ADMIN_LOGIN not founded");
    conn.execute(
        "INSERT OR IGNORE INTO user (id, name, email, password, role)
        VALUES (1, ?1, 'Admin@gg.com', ?2, 1)",
        [&admin_login ,&admin_password],
    )?;
    Ok(())
}
