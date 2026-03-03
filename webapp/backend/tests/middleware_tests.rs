// Tests for middleware: auth check and role-based access
// Run with: cargo test --test middleware_tests

mod common;
use common::*;

// ---- Auth Middleware Tests ----

#[tokio::test]
async fn test_no_auth_header_returns_401() {
    let client = make_client();

    let res = client
        .get(format!("{}/teacher/class", BASE_URL))
        .send()
        .await
        .unwrap();

    assert_eq!(res.status().as_u16(), 401);
    let body: serde_json::Value = res.json().await.unwrap();
    assert!(body["error"].as_str().unwrap().len() > 0);
}

#[tokio::test]
async fn test_bad_bearer_format_returns_401() {
    let client = make_client();

    // send "Authorization: NotBearer something"
    let res = client
        .get(format!("{}/teacher/class", BASE_URL))
        .header("Authorization", "NotBearer something")
        .send()
        .await
        .unwrap();

    assert_eq!(res.status().as_u16(), 401);
}

#[tokio::test]
async fn test_expired_or_garbage_token_returns_401() {
    let client = make_client();

    let res = client
        .get(format!("{}/teacher/class", BASE_URL))
        .header("Authorization", "Bearer this.is.garbage")
        .send()
        .await
        .unwrap();

    assert_eq!(res.status().as_u16(), 401);
}

#[tokio::test]
async fn test_valid_token_passes_auth() {
    let client = make_client();
    let username = unique_name("mw_auth");

    register_user(
        &client, &username, "pass", "teacher", "MW Teacher", 30, "CS",
    )
    .await;

    let token = get_token(&client, &username, "pass").await;

    let res = client
        .get(format!("{}/teacher/class", BASE_URL))
        .header("Authorization", format!("Bearer {}", token))
        .send()
        .await
        .unwrap();

    assert_eq!(res.status().as_u16(), 200);
}

// ---- Role Middleware Tests ----

#[tokio::test]
async fn test_student_cannot_access_teacher_routes() {
    let client = make_client();
    let username = unique_name("mw_stu");

    register_user(
        &client, &username, "pass", "student", "Student MW", 21, "CS",
    )
    .await;

    let token = get_token(&client, &username, "pass").await;

    // try to hit teacher route
    let res = client
        .get(format!("{}/teacher/class", BASE_URL))
        .header("Authorization", format!("Bearer {}", token))
        .send()
        .await
        .unwrap();

    assert_eq!(res.status().as_u16(), 403);
    let body: serde_json::Value = res.json().await.unwrap();
    assert!(body["error"]
        .as_str()
        .unwrap()
        .to_lowercase()
        .contains("teacher"));
}

#[tokio::test]
async fn test_teacher_cannot_access_student_routes() {
    let client = make_client();
    let username = unique_name("mw_tch");

    register_user(
        &client, &username, "pass", "teacher", "Teacher MW", 35, "CS",
    )
    .await;

    let token = get_token(&client, &username, "pass").await;

    // try to hit student route (join class 1, doesn't matter if class doesn't exist)
    let res = client
        .post(format!("{}/student/class/1/join", BASE_URL))
        .header("Authorization", format!("Bearer {}", token))
        .send()
        .await
        .unwrap();

    // teacher should not get a 200 on student routes
    // might be 403 (role check) or 404 (no student profile for this teacher)
    let status = res.status().as_u16();
    assert!(
        status == 403 || status == 404,
        "Expected 403 or 404, got {}",
        status
    );
}

#[tokio::test]
async fn test_student_can_access_student_routes() {
    let client = make_client();
    let username = unique_name("mw_stuok");

    register_user(
        &client, &username, "pass", "student", "Student OK", 19, "EE",
    )
    .await;

    let token = get_token(&client, &username, "pass").await;

    // try to join a non-existent class - should get 404 (not 401/403)
    // the point is that the middleware lets us through
    let res = client
        .post(format!("{}/student/class/99999/join", BASE_URL))
        .header("Authorization", format!("Bearer {}", token))
        .send()
        .await
        .unwrap();

    // 404 means we passed auth + role check, just class doesn't exist
    assert_eq!(res.status().as_u16(), 404);
}

#[tokio::test]
async fn test_teacher_can_access_teacher_routes() {
    let client = make_client();
    let username = unique_name("mw_tchok");

    register_user(
        &client, &username, "pass", "teacher", "Teacher OK", 45, "ME",
    )
    .await;

    let token = get_token(&client, &username, "pass").await;

    // list classes - should return 200 with empty list
    let res = client
        .get(format!("{}/teacher/class", BASE_URL))
        .header("Authorization", format!("Bearer {}", token))
        .send()
        .await
        .unwrap();

    assert_eq!(res.status().as_u16(), 200);
}

// ---- Public Routes Don't Need Auth ----

#[tokio::test]
async fn test_register_needs_no_auth() {
    let client = make_client();
    let username = unique_name("mw_pub");

    let (status, _) = register_user(
        &client, &username, "pass", "student", "Public", 20, "CS",
    )
    .await;

    // should work without any auth header
    assert_eq!(status, 200);
}

#[tokio::test]
async fn test_login_needs_no_auth() {
    let client = make_client();
    let username = unique_name("mw_publog");

    register_user(
        &client, &username, "pass", "student", "Public Login", 20, "CS",
    )
    .await;

    let (status, body) = login_user(&client, &username, "pass").await;

    assert_eq!(status, 200);
    assert!(body["token"].is_string());
}
