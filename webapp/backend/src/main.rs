use std::sync::Arc;

use axum::{
    middleware,
    routing::{delete, get, post, put},
    Router,
};

mod app_state;
mod db;
mod error;
mod handlers;
mod models;

use app_state::AppState;
use db::connect_db;
use handlers::auth;
use handlers::middleware::{auth_middleware, require_student, require_teacher};
use handlers::student;
use handlers::teacher;

#[tokio::main]
async fn main() {
    // load .env file
    dotenvy::dotenv().ok();

    // connect to database
    let pool = connect_db().await;

    // jwt secret - just a simple string for now
    let jwt_secret = std::env::var("JWT_SECRET")
        .unwrap_or_else(|_| "super_secret_key_change_me".to_string());

    // create shared state
    let state = Arc::new(AppState {
        db: pool,
        jwt_secret,
    });

    // public routes (no auth needed)
    let public_routes = Router::new()
        .route("/register", post(auth::register))
        .route("/login", post(auth::login))
        .with_state(state.clone());

    // teacher routes (need auth + teacher role)
    let teacher_routes = Router::new()
        .route("/class", post(teacher::create_class))
        .route("/class", get(teacher::list_my_classes))
        .route("/class/:id", get(teacher::get_class))
        .route("/class/:id", put(teacher::update_class))
        .route("/class/:id", delete(teacher::delete_class))
        .route("/class/:id/add-student", post(teacher::add_student_to_class))
        .route("/class/:id/remove-student", post(teacher::remove_student_from_class))
        .route("/class/:id/add-teacher", post(teacher::add_teacher_to_class))
        .route("/class/:id/remove-teacher", post(teacher::remove_teacher_from_class))
        .layer(middleware::from_fn(require_teacher));

    // student routes (need auth + student role)
    let student_routes = Router::new()
        .route("/class/:id/join", post(student::join_class))
        .route("/class/:id/exit", post(student::exit_class))
        .route("/classes", get(student::list_all_classes))
        .route("/my-classes", get(student::list_my_classes))
        .layer(middleware::from_fn(require_student));

    // protected routes (need auth)
    let protected_routes = Router::new()
        .nest("/teacher", teacher_routes)
        .nest("/student", student_routes)
        .layer(middleware::from_fn_with_state(state.clone(), auth_middleware))
        .with_state(state.clone());

    // combine all routes
    let app = Router::new()
        .merge(public_routes)
        .merge(protected_routes);

    // start the server
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Server running on http://localhost:3000");
    axum::serve(listener, app).await.unwrap();
}
