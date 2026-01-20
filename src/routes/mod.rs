pub mod events;
pub mod health;
pub mod users;

use axum::{routing::get, routing::post, Router};

use crate::state::AppState;

pub fn create_router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health::health_check))
        .route("/events", post(events::create_event))
        .route("/users/:user_id/points", get(users::get_user_points))
        .with_state(state)
}
