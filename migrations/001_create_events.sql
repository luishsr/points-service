-- Create events table
CREATE TABLE events (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id VARCHAR(255) NOT NULL,
    event_type VARCHAR(100) NOT NULL,
    points INTEGER NOT NULL,
    timestamp TIMESTAMPTZ NOT NULL,
    idempotency_key VARCHAR(255),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Idempotency key uniqueness (partial index)
CREATE UNIQUE INDEX idx_events_idempotency_key
    ON events(idempotency_key)
    WHERE idempotency_key IS NOT NULL;

-- Natural key uniqueness (fallback)
CREATE UNIQUE INDEX idx_events_natural_key
    ON events(user_id, event_type, timestamp);

-- For user points queries
CREATE INDEX idx_events_user_id ON events(user_id);
