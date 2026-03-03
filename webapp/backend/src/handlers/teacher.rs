use axum::{
    extract::{Path, State},
    Extension, Json,
};
use std::sync::Arc;

use crate::app_state::AppState;
use crate::error::AppError;
use crate::handlers::auth::Claims;
use crate::models::{
    Class, CreateClassRequest, MessageResponse, StudentIdRequest, Teacher,
    TeacherIdRequest, UpdateClassRequest,
};

// helper: get the teacher record from the JWT claims
async fn get_teacher_from_claims(
    db: &sqlx::PgPool,
    claims: &Claims,
) -> Result<Teacher, AppError> {
    let teacher = sqlx::query_as::<_, Teacher>(
        "SELECT * FROM teachers WHERE user_id = $1"
    )
    .bind(claims.user_id)
    .fetch_optional(db)
    .await
    .map_err(|e| AppError::InternalError(format!("DB error: {}", e)))?;

    match teacher {
        Some(t) => Ok(t),
        None => Err(AppError::NotFound("Teacher profile not found".to_string())),
    }
}

// helper: check if teacher is part of a class
async fn teacher_is_in_class(
    db: &sqlx::PgPool,
    teacher_id: i32,
    class_id: i32,
) -> Result<bool, AppError> {
    let row = sqlx::query(
        "SELECT 1 FROM teacher_classes WHERE teacher_id = $1 AND class_id = $2"
    )
    .bind(teacher_id)
    .bind(class_id)
    .fetch_optional(db)
    .await
    .map_err(|e| AppError::InternalError(format!("DB error: {}", e)))?;

    Ok(row.is_some())
}

// POST /teacher/class - create a new class
pub async fn create_class(
    State(state): State<Arc<AppState>>,
    Extension(claims): Extension<Claims>,
    Json(body): Json<CreateClassRequest>,
) -> Result<Json<Class>, AppError> {
    let teacher = get_teacher_from_claims(&state.db, &claims).await?;

    // create the class
    let new_class = sqlx::query_as::<_, Class>(
        "INSERT INTO classes (name, description) VALUES ($1, $2) RETURNING *"
    )
    .bind(&body.name)
    .bind(&body.description)
    .fetch_one(&state.db)
    .await
    .map_err(|e| AppError::InternalError(format!("DB error: {}", e)))?;

    // add the teacher to the class automatically
    sqlx::query(
        "INSERT INTO teacher_classes (teacher_id, class_id) VALUES ($1, $2)"
    )
    .bind(teacher.id)
    .bind(new_class.id)
    .execute(&state.db)
    .await
    .map_err(|e| AppError::InternalError(format!("DB error: {}", e)))?;

    Ok(Json(new_class))
}

// GET /teacher/class - list classes that this teacher is part of
pub async fn list_my_classes(
    State(state): State<Arc<AppState>>,
    Extension(claims): Extension<Claims>,
) -> Result<Json<Vec<Class>>, AppError> {
    let teacher = get_teacher_from_claims(&state.db, &claims).await?;

    let classes = sqlx::query_as::<_, Class>(
        "SELECT c.* FROM classes c
         JOIN teacher_classes tc ON c.id = tc.class_id
         WHERE tc.teacher_id = $1"
    )
    .bind(teacher.id)
    .fetch_all(&state.db)
    .await
    .map_err(|e| AppError::InternalError(format!("DB error: {}", e)))?;

    Ok(Json(classes))
}

// GET /teacher/class/:id - get a single class (only if teacher is part of it)
pub async fn get_class(
    State(state): State<Arc<AppState>>,
    Extension(claims): Extension<Claims>,
    Path(class_id): Path<i32>,
) -> Result<Json<Class>, AppError> {
    let teacher = get_teacher_from_claims(&state.db, &claims).await?;

    if !teacher_is_in_class(&state.db, teacher.id, class_id).await? {
        return Err(AppError::Forbidden(
            "You are not part of this class".to_string(),
        ));
    }

    let class = sqlx::query_as::<_, Class>(
        "SELECT * FROM classes WHERE id = $1"
    )
    .bind(class_id)
    .fetch_optional(&state.db)
    .await
    .map_err(|e| AppError::InternalError(format!("DB error: {}", e)))?;

    match class {
        Some(c) => Ok(Json(c)),
        None => Err(AppError::NotFound("Class not found".to_string())),
    }
}

// PUT /teacher/class/:id - update a class (only if teacher is part of it)
pub async fn update_class(
    State(state): State<Arc<AppState>>,
    Extension(claims): Extension<Claims>,
    Path(class_id): Path<i32>,
    Json(body): Json<UpdateClassRequest>,
) -> Result<Json<Class>, AppError> {
    let teacher = get_teacher_from_claims(&state.db, &claims).await?;

    if !teacher_is_in_class(&state.db, teacher.id, class_id).await? {
        return Err(AppError::Forbidden(
            "You are not part of this class".to_string(),
        ));
    }

    // get current class first
    let current = sqlx::query_as::<_, Class>(
        "SELECT * FROM classes WHERE id = $1"
    )
    .bind(class_id)
    .fetch_optional(&state.db)
    .await
    .map_err(|e| AppError::InternalError(format!("DB error: {}", e)))?;

    let current = match current {
        Some(c) => c,
        None => return Err(AppError::NotFound("Class not found".to_string())),
    };

    // use new values or keep old ones
    let new_name = body.name.unwrap_or(current.name);
    let new_desc = body.description.or(current.description);

    let updated = sqlx::query_as::<_, Class>(
        "UPDATE classes SET name = $1, description = $2 WHERE id = $3 RETURNING *"
    )
    .bind(&new_name)
    .bind(&new_desc)
    .bind(class_id)
    .fetch_one(&state.db)
    .await
    .map_err(|e| AppError::InternalError(format!("DB error: {}", e)))?;

    Ok(Json(updated))
}

// DELETE /teacher/class/:id - delete a class (only if teacher is part of it)
pub async fn delete_class(
    State(state): State<Arc<AppState>>,
    Extension(claims): Extension<Claims>,
    Path(class_id): Path<i32>,
) -> Result<Json<MessageResponse>, AppError> {
    let teacher = get_teacher_from_claims(&state.db, &claims).await?;

    if !teacher_is_in_class(&state.db, teacher.id, class_id).await? {
        return Err(AppError::Forbidden(
            "You are not part of this class".to_string(),
        ));
    }

    // first remove all teacher_classes and student_classes entries
    sqlx::query("DELETE FROM teacher_classes WHERE class_id = $1")
        .bind(class_id)
        .execute(&state.db)
        .await
        .map_err(|e| AppError::InternalError(format!("DB error: {}", e)))?;

    sqlx::query("DELETE FROM student_classes WHERE class_id = $1")
        .bind(class_id)
        .execute(&state.db)
        .await
        .map_err(|e| AppError::InternalError(format!("DB error: {}", e)))?;

    sqlx::query("DELETE FROM classes WHERE id = $1")
        .bind(class_id)
        .execute(&state.db)
        .await
        .map_err(|e| AppError::InternalError(format!("DB error: {}", e)))?;

    Ok(Json(MessageResponse {
        message: "Class deleted".to_string(),
    }))
}

// POST /teacher/class/:id/add-student - add a student to a class
pub async fn add_student_to_class(
    State(state): State<Arc<AppState>>,
    Extension(claims): Extension<Claims>,
    Path(class_id): Path<i32>,
    Json(body): Json<StudentIdRequest>,
) -> Result<Json<MessageResponse>, AppError> {
    let teacher = get_teacher_from_claims(&state.db, &claims).await?;

    if !teacher_is_in_class(&state.db, teacher.id, class_id).await? {
        return Err(AppError::Forbidden(
            "You are not part of this class".to_string(),
        ));
    }

    // check if student exists
    let student_exists = sqlx::query("SELECT 1 FROM students WHERE id = $1")
        .bind(body.student_id)
        .fetch_optional(&state.db)
        .await
        .map_err(|e| AppError::InternalError(format!("DB error: {}", e)))?;

    if student_exists.is_none() {
        return Err(AppError::NotFound("Student not found".to_string()));
    }

    // add student to class (ignore if already in)
    sqlx::query(
        "INSERT INTO student_classes (student_id, class_id) VALUES ($1, $2) ON CONFLICT DO NOTHING"
    )
    .bind(body.student_id)
    .bind(class_id)
    .execute(&state.db)
    .await
    .map_err(|e| AppError::InternalError(format!("DB error: {}", e)))?;

    Ok(Json(MessageResponse {
        message: "Student added to class".to_string(),
    }))
}

// POST /teacher/class/:id/remove-student - remove a student from a class
pub async fn remove_student_from_class(
    State(state): State<Arc<AppState>>,
    Extension(claims): Extension<Claims>,
    Path(class_id): Path<i32>,
    Json(body): Json<StudentIdRequest>,
) -> Result<Json<MessageResponse>, AppError> {
    let teacher = get_teacher_from_claims(&state.db, &claims).await?;

    if !teacher_is_in_class(&state.db, teacher.id, class_id).await? {
        return Err(AppError::Forbidden(
            "You are not part of this class".to_string(),
        ));
    }

    sqlx::query(
        "DELETE FROM student_classes WHERE student_id = $1 AND class_id = $2"
    )
    .bind(body.student_id)
    .bind(class_id)
    .execute(&state.db)
    .await
    .map_err(|e| AppError::InternalError(format!("DB error: {}", e)))?;

    Ok(Json(MessageResponse {
        message: "Student removed from class".to_string(),
    }))
}

// POST /teacher/class/:id/add-teacher - add another teacher to a class
pub async fn add_teacher_to_class(
    State(state): State<Arc<AppState>>,
    Extension(claims): Extension<Claims>,
    Path(class_id): Path<i32>,
    Json(body): Json<TeacherIdRequest>,
) -> Result<Json<MessageResponse>, AppError> {
    let teacher = get_teacher_from_claims(&state.db, &claims).await?;

    if !teacher_is_in_class(&state.db, teacher.id, class_id).await? {
        return Err(AppError::Forbidden(
            "You are not part of this class".to_string(),
        ));
    }

    // check if target teacher exists
    let target_exists = sqlx::query("SELECT 1 FROM teachers WHERE id = $1")
        .bind(body.teacher_id)
        .fetch_optional(&state.db)
        .await
        .map_err(|e| AppError::InternalError(format!("DB error: {}", e)))?;

    if target_exists.is_none() {
        return Err(AppError::NotFound("Teacher not found".to_string()));
    }

    sqlx::query(
        "INSERT INTO teacher_classes (teacher_id, class_id) VALUES ($1, $2) ON CONFLICT DO NOTHING"
    )
    .bind(body.teacher_id)
    .bind(class_id)
    .execute(&state.db)
    .await
    .map_err(|e| AppError::InternalError(format!("DB error: {}", e)))?;

    Ok(Json(MessageResponse {
        message: "Teacher added to class".to_string(),
    }))
}

// POST /teacher/class/:id/remove-teacher - remove a teacher from a class
pub async fn remove_teacher_from_class(
    State(state): State<Arc<AppState>>,
    Extension(claims): Extension<Claims>,
    Path(class_id): Path<i32>,
    Json(body): Json<TeacherIdRequest>,
) -> Result<Json<MessageResponse>, AppError> {
    let teacher = get_teacher_from_claims(&state.db, &claims).await?;

    if !teacher_is_in_class(&state.db, teacher.id, class_id).await? {
        return Err(AppError::Forbidden(
            "You are not part of this class".to_string(),
        ));
    }

    sqlx::query(
        "DELETE FROM teacher_classes WHERE teacher_id = $1 AND class_id = $2"
    )
    .bind(body.teacher_id)
    .bind(class_id)
    .execute(&state.db)
    .await
    .map_err(|e| AppError::InternalError(format!("DB error: {}", e)))?;

    Ok(Json(MessageResponse {
        message: "Teacher removed from class".to_string(),
    }))
}
