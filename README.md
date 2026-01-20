# Points Service

A Rust backend service that records user events and calculates points based on configurable event type mappings.

## Features

- Record user events (purchase, referral, review, signup, login)
- Query total points for a user
- Idempotent event creation with idempotency keys
- Duplicate detection via natural keys (user_id, event_type, timestamp)
- Configurable point values per event type

## Prerequisites

- Rust 1.70+
- Docker and Docker Compose (for PostgreSQL)

## Quick Start

1. **Start PostgreSQL:**
   ```bash
   docker compose up -d
   ```

2. **Run the service:**
   ```bash
   cargo run
   ```

3. **Test the endpoints:**
   ```bash
   # Create an event
   curl -X POST http://localhost:3000/events \
     -H "Content-Type: application/json" \
     -d '{"user_id":"user1","event_type":"purchase","timestamp":"2024-01-15T10:00:00Z"}'

   # Query points
   curl http://localhost:3000/users/user1/points

   # Health check
   curl http://localhost:3000/health
   ```

## API Reference

### POST /events

Record a user event.

**Request:**
```json
{
  "user_id": "user_123",
  "event_type": "purchase",
  "timestamp": "2024-01-15T10:30:00Z",
  "idempotency_key": "evt_abc123"  // optional
}
```

**Responses:**
- `201 Created` - New event recorded
- `200 OK` - Duplicate detected (idempotent)
- `400 Bad Request` - Validation error
- `422 Unprocessable Entity` - Unknown event_type

### GET /users/{user_id}/points

Query total points for a user.

**Response:**
```json
{
  "user_id": "user_123",
  "total_points": 450,
  "event_count": 5
}
```

### GET /health

Health check endpoint.

**Response:**
```json
{
  "status": "healthy"
}
```

## Event Types and Points

| Event Type | Points |
|------------|--------|
| purchase   | 100    |
| referral   | 250    |
| review     | 50     |
| signup     | 10     |
| login      | 1      |

Points are configurable in `config/default.toml`.

## Configuration

Configuration is loaded from `config/default.toml` and can be overridden with environment variables:

```bash
APP_SERVER__PORT=8080
APP_DATABASE__URL="postgres://user:pass@host:5432/db"
```

## Running Tests

```bash
# Create test database (one-time)
docker compose exec postgres createdb -U postgres points_service_test

# Run tests
cargo test
```

## Project Structure

```
points-service/
├── Cargo.toml
├── docker-compose.yml
├── config/
│   └── default.toml
├── migrations/
│   └── 001_create_events.sql
├── src/
│   ├── main.rs
│   ├── lib.rs
│   ├── config.rs
│   ├── error.rs
│   ├── state.rs
│   ├── routes/
│   │   ├── mod.rs
│   │   ├── events.rs
│   │   ├── users.rs
│   │   └── health.rs
│   ├── models/
│   │   ├── mod.rs
│   │   ├── event.rs
│   │   └── dto.rs
│   └── repository/
│       ├── mod.rs
│       └── events.rs
└── tests/
    ├── common/mod.rs
    ├── events_test.rs
    └── users_test.rs
```

## Design Decisions & Trade-offs

### Framework: Axum over Actix-web or Rocket

**Choice:** Axum

**Why not Actix-web?** Actix has higher raw throughput but uses an actor model that adds complexity. For this service where database I/O dominates latency, the difference is negligible.

**Why not Rocket?** Rocket abstracts more but Axum's tower-based middleware gives access to battle-tested components (tracing, timeouts, rate limiting).

**Why Axum?**
- Tokio-native (common in the async Rust ecosystem)
- Type-safe extractors catch errors at compile time
- Best memory efficiency among Rust web frameworks
- Tower middleware ecosystem for production needs

### Persistence: PostgreSQL over SQLite

**Choice:** PostgreSQL with sqlx

**Why not SQLite?** While simpler to set up, PostgreSQL better demonstrates a production mindset and handles concurrent writes more robustly. Docker Compose makes local setup trivial.

**Why PostgreSQL?**
- Production-standard for data-intensive systems
- Native UUID type, TIMESTAMPTZ, and robust indexing
- Excellent concurrent write handling
- Same database in dev/test/prod reduces surprises

**Why sqlx?**
- Compile-time query verification catches SQL errors before runtime
- Async-native with connection pooling
- No ORM overhead, just raw SQL with type safety

### Duplicate Handling: Idempotency Keys + Natural Keys

**Strategy:** If client provides `idempotency_key`, use it. Otherwise, fall back to natural key `(user_id, event_type, timestamp)`.

**Why idempotency keys?**
- Industry standard pattern (Stripe, AWS use this)
- Client controls what constitutes a retry vs. intentional duplicate
- Handles rapid legitimate duplicates (same user buying twice per second)

**Why also natural key fallback?**
- Defense in depth for clients that don't implement idempotency
- Prevents accidental duplicates from buggy clients

**Trade-off:** Slightly more complex duplicate detection logic, but significantly more robust in practice.

### Points Calculation: On-Query Aggregation

**Choice:** Calculate via `SUM()` at query time rather than maintaining a denormalized counter.

**Trade-off:** O(n) aggregation per query vs O(1) with denormalized `user_points` table.

**Why on-query?**
- At local usage scale, indexed query is fast enough
- Eliminates entire class of consistency bugs from maintaining counters
- Simpler code, fewer moving parts
- No race conditions on concurrent event inserts

**Production evolution:** If scale demands it, add a materialized view or denormalized `user_points` table updated transactionally within the same transaction as event insertion.

### Unknown Users: Return 200 with 0 Points

**Choice:** Return `{"user_id": "x", "total_points": 0, "event_count": 0}` instead of 404.

**Rationale:**
- A user with no events has 0 points—that's the mathematically correct answer
- Clients don't need to special-case "user not found"
- Avoids information leakage about which user IDs exist
- Consistent with how `COUNT(*)` and `SUM()` behave on empty sets

## Assumptions

1. **No authentication required** - As specified, the service is open
2. **Event types are predefined** - Unknown event types return 422; adding new types requires config change
3. **Timestamps are client-provided** - The service trusts the client's timestamp (useful for backfilling)
4. **Points are integers** - No fractional points supported
5. **No pagination needed** - Points endpoint returns a single aggregate, not event lists
6. **Single-region deployment** - No distributed consistency concerns

## Testing Strategy

### Unit Tests
- Validation logic
- Error type to HTTP status mapping
- Configuration parsing

### Integration Tests (11 total)
- **Event creation:** Verify 201 response with correct points
- **Idempotency:** Duplicate idempotency key returns 200 with same event
- **Natural key dedup:** Same (user, type, timestamp) returns existing event
- **Validation:** Empty user_id returns 400
- **Unknown event type:** Returns 422 with error message
- **All event types:** Each type awards correct points
- **Points query:** Aggregates correctly across multiple events
- **User isolation:** Points don't leak between users
- **Unknown user:** Returns 0 points (not 404)

### Running Tests
```bash
# Ensure test database exists
docker compose exec postgres createdb -U postgres points_service_test

# Apply migrations to test database
docker compose exec -T postgres psql -U postgres -d points_service_test < migrations/001_create_events.sql

# Run all tests
cargo test
```

## Future Enhancements for Production

This section outlines improvements that would be necessary before deploying to a production environment with real traffic.

### Backpressure Management

**Current state:** No rate limiting or request throttling.

**Recommended enhancements:**

1. **Rate limiting** - Add per-client rate limits using Tower's `RateLimitLayer` or a Redis-backed solution for distributed deployments:
   ```rust
   use tower::limit::RateLimitLayer;
   // Limit to 100 requests per second
   app.layer(RateLimitLayer::new(100, Duration::from_secs(1)))
   ```

2. **Request timeouts** - Prevent slow requests from consuming resources:
   ```rust
   use tower_http::timeout::TimeoutLayer;
   app.layer(TimeoutLayer::new(Duration::from_secs(30)))
   ```

3. **Connection pool limits** - Already configured via `max_connections`, but should be tuned based on expected load and database capacity.

4. **Load shedding** - Add a concurrency limit to reject requests when the system is overloaded:
   ```rust
   use tower::limit::ConcurrencyLimitLayer;
   app.layer(ConcurrencyLimitLayer::new(1000))
   ```

5. **Circuit breaker** - Prevent cascade failures when the database is unhealthy. Consider libraries like `failsafe-rs`.

### Observability

**Current state:** Basic structured logging with `tracing`.

**Recommended enhancements:**

1. **Metrics** - Export Prometheus metrics for request latency, error rates, and database pool usage:
   ```toml
   # Cargo.toml
   metrics = "0.21"
   metrics-exporter-prometheus = "0.12"
   axum-prometheus = "0.4"
   ```

2. **Distributed tracing** - Add OpenTelemetry integration for request tracing across services:
   ```toml
   opentelemetry = "0.20"
   tracing-opentelemetry = "0.21"
   ```

3. **Health check depth** - Enhance `/health` to verify database connectivity:
   ```rust
   async fn health_check(State(state): State<AppState>) -> StatusCode {
       match sqlx::query("SELECT 1").execute(&state.pool).await {
           Ok(_) => StatusCode::OK,
           Err(_) => StatusCode::SERVICE_UNAVAILABLE,
       }
   }
   ```

4. **Readiness vs liveness probes** - Separate endpoints for Kubernetes:
   - `/health/live` - Process is running
   - `/health/ready` - Ready to accept traffic (DB connected, migrations run)

### Database & Persistence

**Current state:** Single PostgreSQL instance, inline migration in main.rs.

**Recommended enhancements:**

1. **Migration tooling** - Use `sqlx-cli` for proper migration management:
   ```bash
   cargo install sqlx-cli
   sqlx migrate add create_events
   sqlx migrate run
   ```

2. **Read replicas** - For read-heavy workloads, route `GET /users/:id/points` to replicas.

3. **Connection pool tuning** - Monitor and adjust based on:
   - `max_connections`: Match to database's max connections / number of instances
   - `min_connections`: Keep warm connections for latency-sensitive queries
   - `acquire_timeout`: Fail fast when pool is exhausted

4. **Points denormalization** - At scale, maintain a `user_points` table updated transactionally:
   ```sql
   INSERT INTO events (...) VALUES (...);
   INSERT INTO user_points (user_id, total_points)
   VALUES ($1, $2)
   ON CONFLICT (user_id) DO UPDATE SET total_points = user_points.total_points + $2;
   ```

5. **Partitioning** - Partition `events` table by timestamp for efficient archival and queries.

### Security

**Current state:** No authentication or authorization.

**Recommended enhancements:**

1. **Authentication** - Add JWT or API key validation:
   ```rust
   use axum::middleware;
   app.layer(middleware::from_fn(auth_middleware))
   ```

2. **Input sanitization** - Already using `validator`, but add length limits to prevent DoS:
   ```rust
   #[validate(length(max = 255))]
   pub user_id: String,
   ```

3. **SQL injection prevention** - Already handled by sqlx's parameterized queries.

4. **HTTPS** - Terminate TLS at load balancer or use `axum-server` with rustls.

5. **Security headers** - Add via Tower middleware:
   ```rust
   use tower_http::set_header::SetResponseHeaderLayer;
   ```

### Deployment & Operations

**Current state:** Local Docker Compose setup.

**Recommended enhancements:**

1. **Containerization** - Add multi-stage Dockerfile:
   ```dockerfile
   FROM rust:1.75 AS builder
   WORKDIR /app
   COPY . .
   RUN cargo build --release

   FROM debian:bookworm-slim
   COPY --from=builder /app/target/release/points-service /usr/local/bin/
   CMD ["points-service"]
   ```

2. **Graceful shutdown** - Handle SIGTERM for zero-downtime deployments:
   ```rust
   axum::serve(listener, app)
       .with_graceful_shutdown(shutdown_signal())
       .await
   ```

3. **Configuration validation** - Fail fast on startup if config is invalid.

4. **Database migrations on startup** - Run migrations automatically but safely (with locking for multiple instances).

### Scalability

**Current state:** Single instance, synchronous processing.

**Recommended enhancements:**

1. **Horizontal scaling** - Service is stateless; add multiple instances behind a load balancer.

2. **Async event processing** - For high-throughput scenarios, accept events into a queue (Kafka, RabbitMQ) and process asynchronously.

3. **Caching** - Add Redis caching for frequently-queried users:
   ```rust
   // Cache points for 60 seconds
   if let Some(cached) = redis.get(&format!("points:{}", user_id)).await? {
       return Ok(cached);
   }
   ```

4. **Database connection pooling** - Use PgBouncer for connection multiplexing at scale.

### API Evolution

**Current state:** Single API version.

**Recommended enhancements:**

1. **API versioning** - Prefix routes with `/v1/` for future compatibility.

2. **OpenAPI documentation** - Add `utoipa` for auto-generated Swagger docs:
   ```toml
   utoipa = { version = "4", features = ["axum_extras"] }
   utoipa-swagger-ui = { version = "4", features = ["axum"] }
   ```

3. **Pagination** - Add endpoint to list events with cursor-based pagination.

4. **Bulk operations** - Add batch event creation for high-volume clients.
