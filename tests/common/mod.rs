use axum::Router;
use sqlx::PgPool;

use points_service::{routes, AppState, Config};

pub async fn setup_test_app() -> (Router, PgPool) {
    let config = Config::test_config();

    let pool = PgPool::connect(&config.database.url)
        .await
        .expect("Failed to connect to test database");

    // Migration is expected to be run before tests via:
    // docker compose exec postgres psql -U postgres -d points_service_test < migrations/001_create_events.sql

    let state = AppState::new(pool.clone(), config);
    let router = routes::create_router(state);

    (router, pool)
}

pub async fn cleanup_test_data(pool: &PgPool) {
    sqlx::query("DELETE FROM events")
        .execute(pool)
        .await
        .expect("Failed to clean up test data");
}
