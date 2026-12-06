-- Kill switches and limits (AD-15, ADR 0040, story 2-2). Written only by
-- `simian-seed flags set`; the API reads the table every 60 s. A key with no row
-- takes its default from `simian_domain::flags`.
CREATE TABLE flags (
    key   text  PRIMARY KEY CHECK (key ~ '^[a-z0-9_]+(\.[a-z0-9_]+)+$'),
    value jsonb NOT NULL
);
