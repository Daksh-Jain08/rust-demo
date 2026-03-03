use axum::{
    extract::{Request, State},
    http::StatusCode,
    middleware::Next,
    response::Response,
    Json,
};
use jsonwebtoken::{decode, DecodingKey, Validation};
use serde_json::json;
use std::sync::Arc;

use crate::app_state::AppState;
use crate::handlers::auth::Claims;

pub async fn auth_middleware(
    State(state): State<Arc<AppState>>,
    mut request: Request,
    next: Next,
) -> Result<Response, (StatusCode, Json<serde_json::Value>)> {
    // get the Authorization header
    let auth_header = request
        .headers()
        .get("Authorization")
        .and_then(|value| value.to_str().ok());

    let token = match auth_header {
        Some(header) if header.starts_with("Bearer ") => &header[7..],
        _ => {
            return Err((
                StatusCode::UNAUTHORIZED,
                Json(json!({"error": "Missing or invalid Authorization header"})),
            ));
        }
    };

    // try to decode the token
    let token_data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(state.jwt_secret.as_bytes()),
        &Validation::default(),
    );

    match token_data {
        Ok(data) => {
            // put the claims in request extensions
            request.extensions_mut().insert(data.claims);
            Ok(next.run(request).await)
        }
        Err(_) => {
            Err((
                StatusCode::UNAUTHORIZED,
                Json(json!({"error": "Invalid or expired token"})),
            ))
        }
    }
}

// Middleware: checks if the user has the "teacher" role
pub async fn require_teacher(
    request: Request,
    next: Next,
) -> Result<Response, (StatusCode, Json<serde_json::Value>)> {
    let claims = request.extensions().get::<Claims>();

    match claims {
        Some(c) if c.role == "teacher" => Ok(next.run(request).await),
        Some(_) => Err((
            StatusCode::FORBIDDEN,
            Json(json!({"error": "Only teachers can access this route"})),
        )),
        None => Err((
            StatusCode::UNAUTHORIZED,
            Json(json!({"error": "Not authenticated"})),
        )),
    }
}

// Middleware: checks if the user has the "student" role
pub async fn require_student(
    request: Request,
    next: Next,
) -> Result<Response, (StatusCode, Json<serde_json::Value>)> {
    let claims = request.extensions().get::<Claims>();

    match claims {
        Some(c) if c.role == "student" => Ok(next.run(request).await),
        Some(_) => Err((
            StatusCode::FORBIDDEN,
            Json(json!({"error": "Only students can access this route"})),
        )),
        None => Err((
            StatusCode::UNAUTHORIZED,
            Json(json!({"error": "Not authenticated"})),
        )),
    }
}
