use rusqlite::{
    Connection,
};
use crate::models::task::Status;

pub fn get_status_by_id(conn: &Connection, id: i32) -> Result<Status, rusqlite::Error> {
    let status_name: String = conn.query_row(
            "SELECT name FROM status WHERE id = ?1",
            [id],
            |row| row.get(0),
    )?;
    let status = match status_name.as_str() {
        "done" => Status::Done,
        "undone" => Status::UnDone,
        "in progress" => Status::InProgress,
        _ => Status::None,
    };
    Ok(status)
}