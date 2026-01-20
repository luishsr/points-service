use axum::{
    extract::{Path, State},
    Json,
};

use crate::error::AppError;
use crate::models::UserPointsResponse;
use crate::repository::EventsRepository;
use crate::state::AppState;

pub async fn get_user_points(
    State(state): State<AppState>,
    Path(user_id): Path<String>,
) -> Result<Json<UserPointsResponse>, AppError> {
    let response = EventsRepository::get_user_points(&state.pool, &user_id).await?;
    Ok(Json(response))
}
