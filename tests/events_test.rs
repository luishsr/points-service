use axum::http::StatusCode;
use axum_test::TestServer;
use serde_json::json;

mod common {
    include!("common/mod.rs");
}

#[tokio::test]
async fn test_create_event_success() {
    let (router, pool) = common::setup_test_app().await;
    common::cleanup_test_data(&pool).await;

    let server = TestServer::new(router).unwrap();

    let response = server
        .post("/events")
        .json(&json!({
            "user_id": "user_123",
            "event_type": "purchase",
            "timestamp": "2024-01-15T10:30:00Z"
        }))
        .await;

    assert_eq!(response.status_code(), StatusCode::CREATED);

    let body: serde_json::Value = response.json();
    assert_eq!(body["user_id"], "user_123");
    assert_eq!(body["event_type"], "purchase");
    assert_eq!(body["points"], 100);
}

#[tokio::test]
async fn test_create_event_with_idempotency_key() {
    let (router, pool) = common::setup_test_app().await;
    common::cleanup_test_data(&pool).await;

    let server = TestServer::new(router).unwrap();

    // First request
    let response1 = server
        .post("/events")
        .json(&json!({
            "user_id": "user_456",
            "event_type": "referral",
            "timestamp": "2024-01-15T11:00:00Z",
            "idempotency_key": "idem_key_123"
        }))
        .await;

    assert_eq!(response1.status_code(), StatusCode::CREATED);
    let body1: serde_json::Value = response1.json();
    let event_id = body1["id"].as_str().unwrap();

    // Duplicate request with same idempotency key
    let response2 = server
        .post("/events")
        .json(&json!({
            "user_id": "user_456",
            "event_type": "referral",
            "timestamp": "2024-01-15T11:00:00Z",
            "idempotency_key": "idem_key_123"
        }))
        .await;

    assert_eq!(response2.status_code(), StatusCode::OK);
    let body2: serde_json::Value = response2.json();

    // Should return the same event
    assert_eq!(body2["id"].as_str().unwrap(), event_id);
}

#[tokio::test]
async fn test_create_event_duplicate_natural_key() {
    let (router, pool) = common::setup_test_app().await;
    common::cleanup_test_data(&pool).await;

    let server = TestServer::new(router).unwrap();

    // First request without idempotency key
    let response1 = server
        .post("/events")
        .json(&json!({
            "user_id": "user_789",
            "event_type": "review",
            "timestamp": "2024-01-15T12:00:00Z"
        }))
        .await;

    assert_eq!(response1.status_code(), StatusCode::CREATED);
    let body1: serde_json::Value = response1.json();
    let event_id = body1["id"].as_str().unwrap();

    // Duplicate request with same natural key
    let response2 = server
        .post("/events")
        .json(&json!({
            "user_id": "user_789",
            "event_type": "review",
            "timestamp": "2024-01-15T12:00:00Z"
        }))
        .await;

    assert_eq!(response2.status_code(), StatusCode::OK);
    let body2: serde_json::Value = response2.json();
    assert_eq!(body2["id"].as_str().unwrap(), event_id);
}

#[tokio::test]
async fn test_create_event_unknown_event_type() {
    let (router, pool) = common::setup_test_app().await;
    common::cleanup_test_data(&pool).await;

    let server = TestServer::new(router).unwrap();

    let response = server
        .post("/events")
        .json(&json!({
            "user_id": "user_123",
            "event_type": "unknown_type",
            "timestamp": "2024-01-15T10:30:00Z"
        }))
        .await;

    assert_eq!(response.status_code(), StatusCode::UNPROCESSABLE_ENTITY);
    let body: serde_json::Value = response.json();
    assert!(body["error"]
        .as_str()
        .unwrap()
        .contains("Unknown event type"));
}

#[tokio::test]
async fn test_create_event_empty_user_id() {
    let (router, pool) = common::setup_test_app().await;
    common::cleanup_test_data(&pool).await;

    let server = TestServer::new(router).unwrap();

    let response = server
        .post("/events")
        .json(&json!({
            "user_id": "",
            "event_type": "purchase",
            "timestamp": "2024-01-15T10:30:00Z"
        }))
        .await;

    assert_eq!(response.status_code(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn test_create_event_all_event_types() {
    let (router, pool) = common::setup_test_app().await;
    common::cleanup_test_data(&pool).await;

    let server = TestServer::new(router).unwrap();

    let test_cases = vec![
        ("purchase", 100),
        ("referral", 250),
        ("review", 50),
        ("signup", 10),
        ("login", 1),
    ];

    for (event_type, expected_points) in test_cases {
        let response = server
            .post("/events")
            .json(&json!({
                "user_id": format!("user_{}", event_type),
                "event_type": event_type,
                "timestamp": "2024-01-15T10:30:00Z"
            }))
            .await;

        assert_eq!(
            response.status_code(),
            StatusCode::CREATED,
            "Failed for event type: {}",
            event_type
        );

        let body: serde_json::Value = response.json();
        assert_eq!(
            body["points"], expected_points,
            "Wrong points for event type: {}",
            event_type
        );
    }
}
