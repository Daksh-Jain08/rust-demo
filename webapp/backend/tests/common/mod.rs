// Common helpers used by all tests
// The tests assume the server is running on localhost:3000
// and the database is fresh (or at least has departments seeded)

use reqwest::Client;
use serde_json::{json, Value};

// base URL for the running server
pub const BASE_URL: &str = "http://localhost:3000";

// a simple http client we reuse everywhere
pub fn make_client() -> Client {
    Client::new()
}

// register a user and return the response body as JSON
pub async fn register_user(
    client: &Client,
    username: &str,
    password: &str,
    role: &str,
    name: &str,
    age: i32,
    department_code: &str,
) -> (u16, Value) {
    let res = client
        .post(format!("{}/register", BASE_URL))
        .json(&json!({
            "username": username,
            "password": password,
            "role": role,
            "name": name,
            "age": age,
            "department_code": department_code,
        }))
        .send()
        .await
        .expect("Failed to send register request");

    let status = res.status().as_u16();
    let body: Value = res.json().await.expect("Failed to parse register response");
    (status, body)
}

// login a user and return the JWT token (or error body)
pub async fn login_user(
    client: &Client,
    username: &str,
    password: &str,
) -> (u16, Value) {
    let res = client
        .post(format!("{}/login", BASE_URL))
        .json(&json!({
            "username": username,
            "password": password,
        }))
        .send()
        .await
        .expect("Failed to send login request");

    let status = res.status().as_u16();
    let body: Value = res.json().await.expect("Failed to parse login response");
    (status, body)
}

// helper to get just the token string from a login
pub async fn get_token(client: &Client, username: &str, password: &str) -> String {
    let (status, body) = login_user(client, username, password).await;
    assert_eq!(status, 200, "Login failed: {:?}", body);
    body["token"].as_str().unwrap().to_string()
}

// generate a unique username so tests don't clash
pub fn unique_name(prefix: &str) -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    format!("{}_{}", prefix, ts)
}
