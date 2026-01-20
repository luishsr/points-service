use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Deserialize, Validate)]
pub struct CreateEventRequest {
    #[validate(length(min = 1, message = "user_id cannot be empty"))]
    pub user_id: String,

    #[validate(length(min = 1, message = "event_type cannot be empty"))]
    pub event_type: String,

    pub timestamp: DateTime<Utc>,

    pub idempotency_key: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct EventResponse {
    pub id: Uuid,
    pub user_id: String,
    pub event_type: String,
    pub points: i32,
    pub timestamp: DateTime<Utc>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idempotency_key: Option<String>,
    pub created_at: DateTime<Utc>,
}

impl From<crate::models::Event> for EventResponse {
    fn from(event: crate::models::Event) -> Self {
        Self {
            id: event.id,
            user_id: event.user_id,
            event_type: event.event_type,
            points: event.points,
            timestamp: event.timestamp,
            idempotency_key: event.idempotency_key,
            created_at: event.created_at,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct UserPointsResponse {
    pub user_id: String,
    pub total_points: i64,
    pub event_count: i64,
}
