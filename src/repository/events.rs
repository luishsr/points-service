use chrono::{DateTime, Utc};
use sqlx::PgPool;

use crate::error::AppError;
use crate::models::{Event, UserPointsResponse};

pub struct EventsRepository;

impl EventsRepository {
    /// Insert a new event, handling duplicates via idempotency key or natural key.
    /// Returns the event (existing if duplicate, new if created).
    pub async fn insert_event(
        pool: &PgPool,
        user_id: &str,
        event_type: &str,
        points: i32,
        timestamp: DateTime<Utc>,
        idempotency_key: Option<&str>,
    ) -> Result<(Event, bool), AppError> {
        // First, check for existing event by idempotency key
        if let Some(key) = idempotency_key {
            if let Some(existing) = Self::find_by_idempotency_key(pool, key).await? {
                return Ok((existing, false)); // false = not newly created
            }
        }

        // Check for existing event by natural key (user_id, event_type, timestamp)
        if let Some(existing) =
            Self::find_by_natural_key(pool, user_id, event_type, timestamp).await?
        {
            return Ok((existing, false));
        }

        // Insert new event
        let event = sqlx::query_as::<_, Event>(
            r#"
            INSERT INTO events (user_id, event_type, points, timestamp, idempotency_key)
            VALUES ($1, $2, $3, $4, $5)
            RETURNING id, user_id, event_type, points, timestamp, idempotency_key, created_at
            "#,
        )
        .bind(user_id)
        .bind(event_type)
        .bind(points)
        .bind(timestamp)
        .bind(idempotency_key)
        .fetch_one(pool)
        .await?;

        Ok((event, true)) // true = newly created
    }

    /// Find an event by its idempotency key.
    pub async fn find_by_idempotency_key(
        pool: &PgPool,
        idempotency_key: &str,
    ) -> Result<Option<Event>, AppError> {
        let event = sqlx::query_as::<_, Event>(
            r#"
            SELECT id, user_id, event_type, points, timestamp, idempotency_key, created_at
            FROM events
            WHERE idempotency_key = $1
            "#,
        )
        .bind(idempotency_key)
        .fetch_optional(pool)
        .await?;

        Ok(event)
    }

    /// Find an event by its natural key (user_id, event_type, timestamp).
    pub async fn find_by_natural_key(
        pool: &PgPool,
        user_id: &str,
        event_type: &str,
        timestamp: DateTime<Utc>,
    ) -> Result<Option<Event>, AppError> {
        let event = sqlx::query_as::<_, Event>(
            r#"
            SELECT id, user_id, event_type, points, timestamp, idempotency_key, created_at
            FROM events
            WHERE user_id = $1 AND event_type = $2 AND timestamp = $3
            "#,
        )
        .bind(user_id)
        .bind(event_type)
        .bind(timestamp)
        .fetch_optional(pool)
        .await?;

        Ok(event)
    }

    /// Get total points and event count for a user.
    pub async fn get_user_points(
        pool: &PgPool,
        user_id: &str,
    ) -> Result<UserPointsResponse, AppError> {
        let result = sqlx::query_as::<_, (Option<i64>, i64)>(
            r#"
            SELECT COALESCE(SUM(points), 0) as total_points, COUNT(*) as event_count
            FROM events
            WHERE user_id = $1
            "#,
        )
        .bind(user_id)
        .fetch_one(pool)
        .await?;

        Ok(UserPointsResponse {
            user_id: user_id.to_string(),
            total_points: result.0.unwrap_or(0),
            event_count: result.1,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_user_points_response_defaults() {
        let response = UserPointsResponse {
            user_id: "test".to_string(),
            total_points: 0,
            event_count: 0,
        };
        assert_eq!(response.total_points, 0);
        assert_eq!(response.event_count, 0);
    }
}
