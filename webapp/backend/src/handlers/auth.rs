use axum::{extract::State, Json};
use std::sync::Arc;

use crate::app_state::AppState;
use crate::error::AppError;
use crate::models::{
    LoginRequest, LoginResponse, MessageResponse, RegisterRequest, User,
};

use bcrypt::{hash, verify, DEFAULT_COST};
use jsonwebtoken::{encode, EncodingKey, Header};
use serde::{Deserialize, Serialize};

// This is what we store inside the JWT token
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub user_id: i32,
    pub username: String,
    pub role: String,
    pub exp: usize, // expiry time
}

// POST /register
pub async fn register(
    State(state): State<Arc<AppState>>,
    Json(body): Json<RegisterRequest>,
) -> Result<Json<MessageResponse>, AppError> {
    // check role is valid
    if body.role != "teacher" && body.role != "student" {
        return Err(AppError::BadRequest(
            "Role must be 'teacher' or 'student'".to_string(),
        ));
    }

    // check if username already exists
    let existing = sqlx::query_as::<_, User>(
        "SELECT * FROM users WHERE username = $1"
    )
    .bind(&body.username)
    .fetch_optional(&state.db)
    .await;

    match existing {
        Ok(Some(_)) => {
            return Err(AppError::BadRequest("Username already taken".to_string()));
        }
        Ok(None) => {} // good, user doesn't exist
        Err(e) => {
            return Err(AppError::InternalError(format!("DB error: {}", e)));
        }
    }

    // find the department by code
    let dept = sqlx::query_as::<_, crate::models::Department>(
        "SELECT * FROM departments WHERE department_code = $1"
    )
    .bind(&body.department_code)
    .fetch_optional(&state.db)
    .await;

    let dept = match dept {
        Ok(Some(d)) => d,
        Ok(None) => {
            return Err(AppError::BadRequest(
                format!("Department '{}' not found", body.department_code),
            ));
        }
        Err(e) => {
            return Err(AppError::InternalError(format!("DB error: {}", e)));
        }
    };

    // hash the password
    let hashed_password = hash(&body.password, DEFAULT_COST)
        .map_err(|e| AppError::InternalError(format!("Hash error: {}", e)))?;

    // insert the user
    let user_row = sqlx::query_as::<_, User>(
        "INSERT INTO users (username, password, role) VALUES ($1, $2, $3) RETURNING *"
    )
    .bind(&body.username)
    .bind(&hashed_password)
    .bind(&body.role)
    .fetch_one(&state.db)
    .await
    .map_err(|e| AppError::InternalError(format!("DB error: {}", e)))?;

    // depending on role, insert teacher or student
    if body.role == "teacher" {
        sqlx::query(
            "INSERT INTO teachers (name, age, department_id, user_id) VALUES ($1, $2, $3, $4)"
        )
        .bind(&body.name)
        .bind(body.age)
        .bind(dept.id)
        .bind(user_row.id)
        .execute(&state.db)
        .await
        .map_err(|e| AppError::InternalError(format!("DB error: {}", e)))?;
    } else {
        sqlx::query(
            "INSERT INTO students (name, age, department_id, user_id) VALUES ($1, $2, $3, $4)"
        )
        .bind(&body.name)
        .bind(body.age)
        .bind(dept.id)
        .bind(user_row.id)
        .execute(&state.db)
        .await
        .map_err(|e| AppError::InternalError(format!("DB error: {}", e)))?;
    }

    Ok(Json(MessageResponse {
        message: "User registered successfully!".to_string(),
    }))
}

// POST /login
pub async fn login(
    State(state): State<Arc<AppState>>,
    Json(body): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, AppError> {
    // find user by username
    let user = sqlx::query_as::<_, User>(
        "SELECT * FROM users WHERE username = $1"
    )
    .bind(&body.username)
    .fetch_optional(&state.db)
    .await
    .map_err(|e| AppError::InternalError(format!("DB error: {}", e)))?;

    let user = match user {
        Some(u) => u,
        None => {
            return Err(AppError::Unauthorized("Invalid username or password".to_string()));
        }
    };

    // check password
    let password_ok = verify(&body.password, &user.password)
        .map_err(|e| AppError::InternalError(format!("Hash error: {}", e)))?;

    if !password_ok {
        return Err(AppError::Unauthorized("Invalid username or password".to_string()));
    }

    // create JWT token
    let claims = Claims {
        user_id: user.id,
        username: user.username.clone(),
        role: user.role.clone(),
        exp: (chrono::Utc::now() + chrono::Duration::hours(24)).timestamp() as usize,
    };

    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(state.jwt_secret.as_bytes()),
    )
    .map_err(|e| AppError::InternalError(format!("JWT error: {}", e)))?;

    Ok(Json(LoginResponse { token }))
}
