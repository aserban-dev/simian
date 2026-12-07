-- Saved delivery addresses (story 5-3, FR-33, NFR-S4). Owned by `store::addresses`;
-- every query filters by `user_id`. `lat`/`lng` were geocoded when the address was
-- created or its text last changed, never on a read, so they are always present.
CREATE TABLE addresses (
    id uuid PRIMARY KEY,
    user_id uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    name text NOT NULL CHECK (btrim(name) <> ''),
    street text NOT NULL CHECK (btrim(street) <> ''),
    city text NOT NULL CHECK (btrim(city) <> ''),
    postcode text NOT NULL CHECK (btrim(postcode) <> ''),
    country text NOT NULL CHECK (country ~ '^[A-Z]{2}$'),
    is_default boolean NOT NULL DEFAULT false,
    lat double precision NOT NULL CHECK (lat BETWEEN -90 AND 90),
    lng double precision NOT NULL CHECK (lng BETWEEN -180 AND 180),
    created_at timestamptz NOT NULL DEFAULT clock_timestamp()
);

-- At most one default per user; the store keeps exactly one while any address exists.
CREATE UNIQUE INDEX addresses_one_default_idx ON addresses (user_id) WHERE is_default;

-- Listing order (oldest first) and the "oldest other becomes default" rule.
CREATE INDEX addresses_user_created_idx ON addresses (user_id, created_at, id);
