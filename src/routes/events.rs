use axum::{extract::State, http::StatusCode, Json};
use validator::Validate;

use crate::error::AppError;
use crate::models::{CreateEventRequest, EventResponse};
use crate::repository::EventsRepository;
use crate::state::AppState;

pub async fn create_event(
    State(state): State<AppState>,
    Json(payload): Json<CreateEventRequest>,
) -> Result<(StatusCode, Json<EventResponse>), AppError> {
    // Validate request
    payload
        .validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    // Look up points for event type
    let points = state
        .config
        .get_points(&payload.event_type)
        .ok_or_else(|| AppError::UnknownEventType(payload.event_type.clone()))?;

    // Insert event
    let (event, is_new) = EventsRepository::insert_event(
        &state.pool,
        &payload.user_id,
        &payload.event_type,
        points,
        payload.timestamp,
        payload.idempotency_key.as_deref(),
    )
    .await?;

    // Return 201 for new events, 200 for duplicates (idempotent)
    let status = if is_new {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    };

    Ok((status, Json(EventResponse::from(event))))
}
