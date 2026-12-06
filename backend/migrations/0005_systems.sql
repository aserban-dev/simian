-- Per-system holds and blocks (AD-19, S-5, ADR 0043). `system_throttle_events` is in 0002.
-- A hold keeps a throttled system quiet until `hold_until`; `long_hold` is set when some
-- upsert since the hold began asked for more than the in-line wait, so a 30 s poll cannot
-- miss it. A block is cleared only by `simian-seed systems unblock`.
CREATE TABLE system_holds (
    system text PRIMARY KEY,
    hold_until timestamptz NOT NULL,
    long_hold boolean NOT NULL DEFAULT false,
    announced_at timestamptz
);

CREATE TABLE system_blocks (
    system text PRIMARY KEY,
    since timestamptz NOT NULL DEFAULT now(),
    reason_code text NOT NULL
        CHECK (reason_code IN ('throttle_repeated', 'http_403', 'http_451', 'credential_rejected')),
    announced_at timestamptz
);
