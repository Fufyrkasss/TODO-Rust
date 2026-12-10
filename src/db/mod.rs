pub mod init;
pub mod role;
pub mod status;
pub mod task;
pub mod user;

use rusqlite::{Connection, Result};

pub fn connect() -> Result<Connection> {
    let conn = Connection::open("todo.db")?;
    conn.execute("PRAGMA foreign_keys = ON", [])?;
    Ok(conn)
}
