use axum::http::StatusCode;
use axum_test::TestServer;
use serde_json::json;

mod common {
    include!("common/mod.rs");
}

#[tokio::test]
async fn test_get_user_points_no_events() {
    let (router, pool) = common::setup_test_app().await;
    common::cleanup_test_data(&pool).await;

    let server = TestServer::new(router).unwrap();

    let response = server.get("/users/nonexistent_user/points").await;

    assert_eq!(response.status_code(), StatusCode::OK);

    let body: serde_json::Value = response.json();
    assert_eq!(body["user_id"], "nonexistent_user");
    assert_eq!(body["total_points"], 0);
    assert_eq!(body["event_count"], 0);
}

#[tokio::test]
async fn test_get_user_points_single_event() {
    let (router, pool) = common::setup_test_app().await;
    common::cleanup_test_data(&pool).await;

    let server = TestServer::new(router).unwrap();

    // Create an event
    server
        .post("/events")
        .json(&json!({
            "user_id": "test_user_1",
            "event_type": "purchase",
            "timestamp": "2024-01-15T10:30:00Z"
        }))
        .await;

    // Get points
    let response = server.get("/users/test_user_1/points").await;

    assert_eq!(response.status_code(), StatusCode::OK);

    let body: serde_json::Value = response.json();
    assert_eq!(body["user_id"], "test_user_1");
    assert_eq!(body["total_points"], 100);
    assert_eq!(body["event_count"], 1);
}

#[tokio::test]
async fn test_get_user_points_multiple_events() {
    let (router, pool) = common::setup_test_app().await;
    common::cleanup_test_data(&pool).await;

    let server = TestServer::new(router).unwrap();

    // Create multiple events for the same user
    server
        .post("/events")
        .json(&json!({
            "user_id": "test_user_2",
            "event_type": "purchase",
            "timestamp": "2024-01-15T10:00:00Z"
        }))
        .await;

    server
        .post("/events")
        .json(&json!({
            "user_id": "test_user_2",
            "event_type": "referral",
            "timestamp": "2024-01-15T11:00:00Z"
        }))
        .await;

    server
        .post("/events")
        .json(&json!({
            "user_id": "test_user_2",
            "event_type": "review",
            "timestamp": "2024-01-15T12:00:00Z"
        }))
        .await;

    // Get points: purchase(100) + referral(250) + review(50) = 400
    let response = server.get("/users/test_user_2/points").await;

    assert_eq!(response.status_code(), StatusCode::OK);

    let body: serde_json::Value = response.json();
    assert_eq!(body["user_id"], "test_user_2");
    assert_eq!(body["total_points"], 400);
    assert_eq!(body["event_count"], 3);
}

#[tokio::test]
async fn test_user_points_isolated_between_users() {
    let (router, pool) = common::setup_test_app().await;
    common::cleanup_test_data(&pool).await;

    let server = TestServer::new(router).unwrap();

    // Create events for user A
    server
        .post("/events")
        .json(&json!({
            "user_id": "user_a",
            "event_type": "purchase",
            "timestamp": "2024-01-15T10:00:00Z"
        }))
        .await;

    // Create events for user B
    server
        .post("/events")
        .json(&json!({
            "user_id": "user_b",
            "event_type": "referral",
            "timestamp": "2024-01-15T10:00:00Z"
        }))
        .await;

    // Check user A has only their own points
    let response_a = server.get("/users/user_a/points").await;
    let body_a: serde_json::Value = response_a.json();
    assert_eq!(body_a["total_points"], 100);
    assert_eq!(body_a["event_count"], 1);

    // Check user B has only their own points
    let response_b = server.get("/users/user_b/points").await;
    let body_b: serde_json::Value = response_b.json();
    assert_eq!(body_b["total_points"], 250);
    assert_eq!(body_b["event_count"], 1);
}
