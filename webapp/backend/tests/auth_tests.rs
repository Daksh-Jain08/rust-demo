// Tests for authentication: register and login
// Run with: cargo test --test auth_tests

mod common;
use common::*;

// ---- Registration Tests ----

#[tokio::test]
async fn test_register_teacher_success() {
    let client = make_client();
    let username = unique_name("teacher");

    let (status, body) = register_user(
        &client, &username, "password123", "teacher", "Test Teacher", 30, "CS",
    )
    .await;

    assert_eq!(status, 200);
    assert_eq!(body["message"], "User registered successfully!");
}

#[tokio::test]
async fn test_register_student_success() {
    let client = make_client();
    let username = unique_name("student");

    let (status, body) = register_user(
        &client, &username, "password123", "student", "Test Student", 20, "ME",
    )
    .await;

    assert_eq!(status, 200);
    assert_eq!(body["message"], "User registered successfully!");
}

#[tokio::test]
async fn test_register_duplicate_username() {
    let client = make_client();
    let username = unique_name("dupuser");

    // register first time - should work
    let (status, _) = register_user(
        &client, &username, "pass123", "student", "Dup User", 22, "CS",
    )
    .await;
    assert_eq!(status, 200);

    // register again with same username - should fail
    let (status, body) = register_user(
        &client, &username, "pass123", "student", "Dup User", 22, "CS",
    )
    .await;

    assert_eq!(status, 400);
    assert!(body["error"]
        .as_str()
        .unwrap()
        .contains("already taken"));
}

#[tokio::test]
async fn test_register_invalid_role() {
    let client = make_client();
    let username = unique_name("badrole");

    let (status, body) = register_user(
        &client, &username, "pass123", "admin", "Bad Role", 25, "CS",
    )
    .await;

    assert_eq!(status, 400);
    assert!(body["error"]
        .as_str()
        .unwrap()
        .contains("teacher"));
}

#[tokio::test]
async fn test_register_invalid_department() {
    let client = make_client();
    let username = unique_name("baddept");

    let (status, body) = register_user(
        &client, &username, "pass123", "student", "Bad Dept", 20, "FAKE",
    )
    .await;

    assert_eq!(status, 400);
    assert!(body["error"]
        .as_str()
        .unwrap()
        .contains("not found"));
}

// ---- Login Tests ----

#[tokio::test]
async fn test_login_success() {
    let client = make_client();
    let username = unique_name("loginok");

    // register first
    register_user(
        &client, &username, "mypassword", "teacher", "Login User", 28, "EE",
    )
    .await;

    // login
    let (status, body) = login_user(&client, &username, "mypassword").await;

    assert_eq!(status, 200);
    assert!(body["token"].is_string());
    // token should not be empty
    assert!(!body["token"].as_str().unwrap().is_empty());
}

#[tokio::test]
async fn test_login_wrong_password() {
    let client = make_client();
    let username = unique_name("loginbad");

    // register
    register_user(
        &client, &username, "correctpass", "student", "Login Bad", 21, "CS",
    )
    .await;

    // try wrong password
    let (status, body) = login_user(&client, &username, "wrongpass").await;

    assert_eq!(status, 401);
    assert!(body["error"].is_string());
}

#[tokio::test]
async fn test_login_nonexistent_user() {
    let client = make_client();

    let (status, body) = login_user(&client, "nobody_exists_12345", "whatever").await;

    assert_eq!(status, 401);
    assert!(body["error"].is_string());
}

// ---- Token Tests ----

#[tokio::test]
async fn test_token_can_access_protected_route() {
    let client = make_client();
    let username = unique_name("tokenok");

    register_user(
        &client, &username, "pass", "teacher", "Token Teacher", 40, "CS",
    )
    .await;

    let token = get_token(&client, &username, "pass").await;

    // use token to hit a protected teacher route (list classes)
    let res = client
        .get(format!("{}/teacher/class", BASE_URL))
        .header("Authorization", format!("Bearer {}", token))
        .send()
        .await
        .unwrap();

    assert_eq!(res.status().as_u16(), 200);
}

#[tokio::test]
async fn test_invalid_token_rejected() {
    let client = make_client();

    let res = client
        .get(format!("{}/teacher/class", BASE_URL))
        .header("Authorization", "Bearer fake.token.here")
        .send()
        .await
        .unwrap();

    assert_eq!(res.status().as_u16(), 401);
}

#[tokio::test]
async fn test_no_token_rejected() {
    let client = make_client();

    // no Authorization header at all
    let res = client
        .get(format!("{}/teacher/class", BASE_URL))
        .send()
        .await
        .unwrap();

    assert_eq!(res.status().as_u16(), 401);
}
