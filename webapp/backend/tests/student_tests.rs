// Tests for student routes: join/exit class
// Run with: cargo test --test student_tests

mod common;
use common::*;
use serde_json::json;

// helper: register a teacher, login, create a class, return (teacher_token, class_id)
async fn setup_teacher_with_class(
    client: &reqwest::Client,
    prefix: &str,
) -> (String, i32) {
    let username = unique_name(prefix);
    register_user(
        client, &username, "pass123", "teacher", "Teacher", 40, "CS",
    )
    .await;
    let token = get_token(client, &username, "pass123").await;

    // create a class
    let res = client
        .post(format!("{}/teacher/class", BASE_URL))
        .header("Authorization", format!("Bearer {}", token))
        .json(&json!({
            "name": format!("Class by {}", prefix),
            "description": "A test class"
        }))
        .send()
        .await
        .unwrap();

    let body: serde_json::Value = res.json().await.unwrap();
    let class_id = body["id"].as_i64().unwrap() as i32;

    (token, class_id)
}

// helper: register a student, login, return token
async fn setup_student(client: &reqwest::Client, prefix: &str) -> String {
    let username = unique_name(prefix);
    register_user(
        client, &username, "pass123", "student", "Student", 20, "CS",
    )
    .await;
    get_token(client, &username, "pass123").await
}

// ---- Join Class Tests ----

#[tokio::test]
async fn test_student_join_class() {
    let client = make_client();

    let (_teacher_token, class_id) =
        setup_teacher_with_class(&client, "tch_join").await;
    let student_token = setup_student(&client, "stu_join").await;

    let res = client
        .post(format!("{}/student/class/{}/join", BASE_URL, class_id))
        .header("Authorization", format!("Bearer {}", student_token))
        .send()
        .await
        .unwrap();

    assert_eq!(res.status().as_u16(), 200);
    let body: serde_json::Value = res.json().await.unwrap();
    assert_eq!(body["message"], "Joined class successfully!");
}

#[tokio::test]
async fn test_student_join_class_twice() {
    let client = make_client();

    let (_teacher_token, class_id) =
        setup_teacher_with_class(&client, "tch_join2").await;
    let student_token = setup_student(&client, "stu_join2").await;

    // join first time
    client
        .post(format!("{}/student/class/{}/join", BASE_URL, class_id))
        .header("Authorization", format!("Bearer {}", student_token))
        .send()
        .await
        .unwrap();

    // join again - should fail
    let res = client
        .post(format!("{}/student/class/{}/join", BASE_URL, class_id))
        .header("Authorization", format!("Bearer {}", student_token))
        .send()
        .await
        .unwrap();

    assert_eq!(res.status().as_u16(), 400);
    let body: serde_json::Value = res.json().await.unwrap();
    assert!(body["error"]
        .as_str()
        .unwrap()
        .contains("already"));
}

#[tokio::test]
async fn test_student_join_nonexistent_class() {
    let client = make_client();
    let student_token = setup_student(&client, "stu_joinbad").await;

    let res = client
        .post(format!("{}/student/class/{}/join", BASE_URL, 99999))
        .header("Authorization", format!("Bearer {}", student_token))
        .send()
        .await
        .unwrap();

    assert_eq!(res.status().as_u16(), 404);
}

// ---- Exit Class Tests ----

#[tokio::test]
async fn test_student_exit_class() {
    let client = make_client();

    let (_teacher_token, class_id) =
        setup_teacher_with_class(&client, "tch_exit").await;
    let student_token = setup_student(&client, "stu_exit").await;

    // join first
    client
        .post(format!("{}/student/class/{}/join", BASE_URL, class_id))
        .header("Authorization", format!("Bearer {}", student_token))
        .send()
        .await
        .unwrap();

    // now exit
    let res = client
        .post(format!("{}/student/class/{}/exit", BASE_URL, class_id))
        .header("Authorization", format!("Bearer {}", student_token))
        .send()
        .await
        .unwrap();

    assert_eq!(res.status().as_u16(), 200);
    let body: serde_json::Value = res.json().await.unwrap();
    assert_eq!(body["message"], "Left class successfully!");
}

#[tokio::test]
async fn test_student_exit_class_not_in() {
    let client = make_client();

    let (_teacher_token, class_id) =
        setup_teacher_with_class(&client, "tch_exitbad").await;
    let student_token = setup_student(&client, "stu_exitbad").await;

    // try to exit a class we never joined
    let res = client
        .post(format!("{}/student/class/{}/exit", BASE_URL, class_id))
        .header("Authorization", format!("Bearer {}", student_token))
        .send()
        .await
        .unwrap();

    assert_eq!(res.status().as_u16(), 400);
    let body: serde_json::Value = res.json().await.unwrap();
    assert!(body["error"]
        .as_str()
        .unwrap()
        .contains("not in this class"));
}

// ---- Join then Exit then Rejoin ----

#[tokio::test]
async fn test_student_join_exit_rejoin() {
    let client = make_client();

    let (_teacher_token, class_id) =
        setup_teacher_with_class(&client, "tch_rejoin").await;
    let student_token = setup_student(&client, "stu_rejoin").await;

    // join
    let res = client
        .post(format!("{}/student/class/{}/join", BASE_URL, class_id))
        .header("Authorization", format!("Bearer {}", student_token))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status().as_u16(), 200);

    // exit
    let res = client
        .post(format!("{}/student/class/{}/exit", BASE_URL, class_id))
        .header("Authorization", format!("Bearer {}", student_token))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status().as_u16(), 200);

    // rejoin - should work again
    let res = client
        .post(format!("{}/student/class/{}/join", BASE_URL, class_id))
        .header("Authorization", format!("Bearer {}", student_token))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status().as_u16(), 200);
}
