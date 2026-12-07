-- Users and deletion markers (AD-5, AD-6, ADR 0031, story 4-2).
-- A user row holds only NFR-P1 data: the Firebase UID, the provider's display name,
-- email and avatar URL, and the preferences of FR-7/FR-29/FR-30. It is created lazily
-- by the `AuthUser` extractor with `INSERT ... ON CONFLICT (firebase_uid) DO NOTHING`.
CREATE TABLE users (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    firebase_uid text NOT NULL UNIQUE CHECK (firebase_uid <> '' AND length(firebase_uid) <= 128),
    display_name text,
    email text,
    avatar_url text,
    language text NOT NULL DEFAULT 'en' CHECK (language IN ('en', 'es')),
    currency text NOT NULL DEFAULT 'EUR' CHECK (currency IN ('EUR', 'USD', 'GBP')),
    notifications_enabled boolean NOT NULL DEFAULT false,
    created_at timestamptz NOT NULL DEFAULT now()
);

-- After an account deletion only this marker remains (NFR-P1, FR-10.AC-9):
-- HMAC-SHA-256(marker_key, uid) and the deletion time. A token whose UID matches a
-- marker gets 401 and provisions nothing (FR-8.AC-2).
CREATE TABLE deletion_markers (
    marker bytea PRIMARY KEY CHECK (octet_length(marker) = 32),
    deleted_at timestamptz NOT NULL DEFAULT now()
);

-- Promised by 0002_jobs.sql: a user's jobs go with the user.
ALTER TABLE jobs
    ADD CONSTRAINT jobs_user_id_fkey FOREIGN KEY (user_id) REFERENCES users (id) ON DELETE CASCADE;
-- The cascade from a user deletion (story 9-1) finds the user's jobs by this index.
CREATE INDEX jobs_user_id_idx ON jobs (user_id) WHERE user_id IS NOT NULL;
