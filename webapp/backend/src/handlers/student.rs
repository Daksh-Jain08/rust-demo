use axum::{
    extract::{Path, State},
    Extension, Json,
};
use std::sync::Arc;

use crate::{app_state::AppState, models::Class};
use crate::error::AppError;
use crate::handlers::auth::Claims;
use crate::models::{MessageResponse, Student};

// helper: get the student record from the JWT claims
async fn get_student_from_claims(
    db: &sqlx::PgPool,
    claims: &Claims,
) -> Result<Student, AppError> {
    let student = sqlx::query_as::<_, Student>(
        "SELECT * FROM students WHERE user_id = $1"
    )
    .bind(claims.user_id)
    .fetch_optional(db)
    .await
    .map_err(|e| AppError::InternalError(format!("DB error: {}", e)))?;

    match student {
        Some(s) => Ok(s),
        None => Err(AppError::NotFound("Student profile not found".to_string())),
    }
}

// POST /student/class/:id/join - join a class
pub async fn join_class(
    State(state): State<Arc<AppState>>,
    Extension(claims): Extension<Claims>,
    Path(class_id): Path<i32>,
) -> Result<Json<MessageResponse>, AppError> {
    let student = get_student_from_claims(&state.db, &claims).await?;

    // check if the class exists
    let class_exists = sqlx::query("SELECT 1 FROM classes WHERE id = $1")
        .bind(class_id)
        .fetch_optional(&state.db)
        .await
        .map_err(|e| AppError::InternalError(format!("DB error: {}", e)))?;

    if class_exists.is_none() {
        return Err(AppError::NotFound("Class not found".to_string()));
    }

    // check if already in the class
    let already_in = sqlx::query(
        "SELECT 1 FROM student_classes WHERE student_id = $1 AND class_id = $2"
    )
    .bind(student.id)
    .bind(class_id)
    .fetch_optional(&state.db)
    .await
    .map_err(|e| AppError::InternalError(format!("DB error: {}", e)))?;

    if already_in.is_some() {
        return Err(AppError::BadRequest(
            "You are already in this class".to_string(),
        ));
    }

    // join the class
    sqlx::query(
        "INSERT INTO student_classes (student_id, class_id) VALUES ($1, $2)"
    )
    .bind(student.id)
    .bind(class_id)
    .execute(&state.db)
    .await
    .map_err(|e| AppError::InternalError(format!("DB error: {}", e)))?;

    Ok(Json(MessageResponse {
        message: "Joined class successfully!".to_string(),
    }))
}

// POST /student/class/:id/exit - exit a class
pub async fn exit_class(
    State(state): State<Arc<AppState>>,
    Extension(claims): Extension<Claims>,
    Path(class_id): Path<i32>,
) -> Result<Json<MessageResponse>, AppError> {
    let student = get_student_from_claims(&state.db, &claims).await?;

    // check if the student is in this class
    let in_class = sqlx::query(
        "SELECT 1 FROM student_classes WHERE student_id = $1 AND class_id = $2"
    )
    .bind(student.id)
    .bind(class_id)
    .fetch_optional(&state.db)
    .await
    .map_err(|e| AppError::InternalError(format!("DB error: {}", e)))?;

    if in_class.is_none() {
        return Err(AppError::BadRequest(
            "You are not in this class".to_string(),
        ));
    }

    sqlx::query(
        "DELETE FROM student_classes WHERE student_id = $1 AND class_id = $2"
    )
    .bind(student.id)
    .bind(class_id)
    .execute(&state.db)
    .await
    .map_err(|e| AppError::InternalError(format!("DB error: {}", e)))?;

    Ok(Json(MessageResponse {
        message: "Left class successfully!".to_string(),
    }))
}

pub async fn list_all_classes(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<Class>>, AppError> {
    let classes = sqlx::query_as::<_, Class>(
        "SELECT * FROM classes"
    )
    .fetch_all(&state.db)
    .await
    .map_err(|e| AppError::InternalError(format!("DB error: {}", e)))?;

    Ok(Json(classes))
}

pub async fn list_my_classes(
    State(state): State<Arc<AppState>>,
    Extension(claims): Extension<Claims>,
) -> Result<Json<Vec<Class>>, AppError> {
    let student = get_student_from_claims(&state.db, &claims).await?;

    let classes = sqlx::query_as::<_, Class>(
        "SELECT c.* FROM classes c
        JOIN student_classes sc ON c.id = sc.class_id
        WHERE sc.student_id = $1",
    )
    .bind(student.id)
    .fetch_all(&state.db)
    .await
    .map_err(|e| AppError::InternalError(format!("DB error: {}", e)))?;

    Ok(Json(classes))
}