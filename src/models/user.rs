use serde::Serialize;

#[derive(Serialize)]
pub enum Role {
    Admin,
    User,
    None,
}
#[derive(Serialize)]
pub struct User{
    pub id: i32,
    pub name: String,
    pub email: String,
    #[serde(skip_serializing)]
    pub password: String,
    pub role: Role,
}