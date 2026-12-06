-- Deferred outbound work (AD-7) and the per-system throttle events (AD-19).
-- The FK user_id -> users ON DELETE CASCADE is added by the story that creates `users`.
CREATE TABLE jobs (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    kind text NOT NULL
        CHECK (kind IN ('push_stage', 'marker_expire', 'firebase_delete_user')),
    run_at timestamptz NOT NULL DEFAULT now(),
    payload jsonb NOT NULL DEFAULT '{}'::jsonb,
    attempts integer NOT NULL DEFAULT 0 CHECK (attempts >= 0),
    state text NOT NULL DEFAULT 'pending'
        CHECK (state IN ('pending', 'sending', 'failed')),
    claimed_at timestamptz,
    user_id uuid,
    CHECK (state <> 'sending' OR claimed_at IS NOT NULL)
);

CREATE INDEX jobs_due_idx ON jobs (run_at) WHERE state = 'pending';
CREATE INDEX jobs_stuck_idx ON jobs (claimed_at) WHERE state = 'sending';

CREATE TABLE system_throttle_events (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    system text NOT NULL,
    at timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX system_throttle_events_system_at_idx ON system_throttle_events (system, at);
