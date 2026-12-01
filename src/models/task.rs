use super::user::User;
use serde::{
    Serialize,
    Deserialize,
};

#[derive(Serialize)]
pub enum Status {
    Done,
    UnDone,
    InProgress,
    None,
}

#[derive(Serialize)]
pub struct Task{
    pub id: i32,
    pub name: String,
    pub content: String,
    pub creator: User,
    pub status: Status,
    pub deadline: String,
}

#[derive(Deserialize)]
pub struct CreateTaskRequest {
    pub name: String,
    pub content: String,
    pub status: i32,
    pub deadline: String,
}

#[derive(Deserialize)]
pub struct EditTaskRequest {
    pub id: i32,
    pub name: String,
    pub content: String,
    pub status: i32,
    pub deadline: String,
}
#[derive(Deserialize)]
pub struct TaskIdRequest {
    pub id: i32,
}