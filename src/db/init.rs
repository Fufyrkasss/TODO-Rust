use rusqlite::{
    Connection,
    Result,
};

pub fn init_db(conn: &Connection) -> Result<()> {
    conn.execute(
        "CREATE TABLE IF NOT EXISTS user (
            id       INTEGER PRIMARY KEY,
            name     TEXT UNIQUE,
            email    TEXT UNIQUE,
            password TEXT NOT NULL,
            role     INTEGER
        )",
        (),
    )?;
    conn.execute(
        "CREATE TABLE IF NOT EXISTS role (
            id    INTEGER PRIMARY KEY,
            name  TEXT NOT NULL
        )",
        (),
    )?;
    conn.execute(
        "CREATE TABLE IF NOT EXISTS task (
            id       INTEGER PRIMARY KEY,
            name     TEXT NOT NULL,
            content  TEXT NOT NULL,
            status   INTEGER,
            creator  INTEGER,
            deadline TEXT NOT NULL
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
    conn.execute(
        "INSERT OR IGNORE INTO user (id, name, email, password, role)
        VALUES (1, 'admin', 'Admin@gg.com', 'admin', 1)",
        (),
    )?;
    conn.execute(
        "INSERT OR IGNORE INTO task (id, name, content, status, creator, deadline)
        VALUES (1, 'TestTask', 'testing the tasks', 3, 2, 'inf')",
        (),
    )?;
    Ok(())
}