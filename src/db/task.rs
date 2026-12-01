use rusqlite::{
    Connection,
    Result,
};

use crate::models::task::{Status, Task};
use super::status::get_status_by_id;
use super::user::get_user_by_id;

pub fn get_tasks_by_creator(
    conn: &Connection,
    creator_id: i32,
) -> Result<Vec<Task>, rusqlite::Error> {
    
    let mut stmt = conn.prepare(
        "SELECT id, name, content, status, creator, deadline
         FROM task
         WHERE creator = ?1"
    )?;

    let rows = stmt.query_map([creator_id], |row| {
        let status_id: i32 = row.get(3)?;
        let creator_id: i32 = row.get(4)?;

        let status = get_status_by_id(conn, status_id);

        let creator = get_user_by_id(conn, creator_id)
            .map_err(|e| {
                rusqlite::Error::ToSqlConversionFailure(Box::new(e))
            })?;

        Ok(Task {
            id: row.get(0)?,
            name: row.get(1)?,
            content: row.get(2)?,
            creator,
            status,
            deadline: row.get(5)?,
        })
    })?;

    let mut tasks = Vec::new();

    for row in rows {
        tasks.push(row?);
    }

    Ok(tasks)
}

pub fn get_task_by_id(conn: &Connection, id: i32) -> Result<Task> {
    let task = conn.query_row(
        "SELECT * FROM task WHERE id = ?1",
        [id],
        |row| {
            Ok(Task{
                id: row.get(0)?,
                name: row.get(1)?,
                content: row.get(2)?,
                status: get_status_by_id(conn, row.get(3)?),
                creator: get_user_by_id(conn, row.get(4)?).unwrap(),
                deadline: row.get(5)?
            })
        }
    );
    task
}
pub fn create_task(
    conn: &Connection,
    name: String,
    content: String,
    status: i32,
    creator: i32,
    deadline: String,
) -> Result<(), rusqlite::Error> {
    conn.execute(
        "INSERT INTO task (name, content, status, creator, deadline)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        (&name, &content, status, creator, &deadline),
    )?;

    Ok(())
}
pub fn get_all_tasks(
    conn: &Connection,
) -> Result<Vec<Task>, rusqlite::Error> {

    let mut stmt = conn.prepare(
        "SELECT id, name, content, status, creator, deadline
         FROM task"
    )?;

    let rows = stmt.query_map([], |row| {

        let status_id: i32 = row.get(3)?;

        let status = match status_id {
            1 => Status::Done,
            2 => Status::UnDone,
            3 => Status::InProgress,
            _ => Status::None,
        };

        let creator_id: i32 = row.get(4)?;

        let creator = get_user_by_id(conn, creator_id)
            .map_err(|e| {
                rusqlite::Error::ToSqlConversionFailure(Box::new(e))
            })?;

        Ok(Task {
            id: row.get(0)?,
            name: row.get(1)?,
            content: row.get(2)?,
            creator,
            status,
            deadline: row.get(5)?,
        })
    })?;

    let mut tasks = Vec::new();

    for row in rows {
        tasks.push(row?);
    }

    Ok(tasks)
}
pub fn update_task(
    conn: &Connection,
    id: i32,
    name: String,
    content: String,
    status: i32,
    deadline: String,
) -> Result<(), rusqlite::Error> {

    conn.execute(
        "UPDATE task
         SET name = ?1,
             content = ?2,
             status = ?3,
             deadline = ?4
         WHERE id = ?5",
        (&name, &content, status, &deadline, id),
    )?;

    Ok(())
}
pub fn take_task(
    conn: &Connection,
    id: i32,
) -> Result<(), rusqlite::Error> {
    conn.execute(
        "UPDATE task
         SET status = 3
         WHERE id = ?1
           AND status = 2",
        [id],
    )?;

    Ok(())
}
pub fn complete_task(
    conn: &Connection,
    id: i32,
) -> Result<(), rusqlite::Error> {
    conn.execute(
        "UPDATE task
         SET status = 1
         WHERE id = ?1
           AND status = 3",
        [id],
    )?;

    Ok(())
}