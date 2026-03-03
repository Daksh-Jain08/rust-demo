use serde::{Deserialize, Serialize};
use sqlx::FromRow;

// ---- User ----

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct User {
    pub id: i32,
    pub username: String,
    pub password: String,
    pub role: String, // "teacher" or "student"
}

// ---- Department ----

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Department {
    pub id: i32,
    pub department_code: String,
    pub department_name: String,
}

// ---- Teacher ----

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Teacher {
    pub id: i32,
    pub name: String,
    pub age: i32,
    pub department_id: i32,
    pub user_id: i32,
}

// ---- Student ----

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Student {
    pub id: i32,
    pub name: String,
    pub age: i32,
    pub department_id: i32,
    pub user_id: i32,
}

// ---- Class ----

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Class {
    pub id: i32,
    pub name: String,
    pub description: Option<String>,
}

// ---- Request / Response structs ----

#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    pub username: String,
    pub password: String,
    pub role: String, // "teacher" or "student"
    pub name: String,
    pub age: i32,
    pub department_code: String,
}

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct LoginResponse {
    pub token: String,
}

#[derive(Debug, Serialize)]
pub struct MessageResponse {
    pub message: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateClassRequest {
    pub name: String,
    pub description: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateClassRequest {
    pub name: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct StudentIdRequest {
    pub student_id: i32,
}

#[derive(Debug, Deserialize)]
pub struct TeacherIdRequest {
    pub teacher_id: i32,
}

#[derive(Debug, Deserialize)]
pub struct ClassIdRequest {
    pub class_id: i32,
}
