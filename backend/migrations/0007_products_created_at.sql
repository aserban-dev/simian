-- Story 3-2: `newest` sort needs a creation time; price sort and bounds get an index.
-- clock_timestamp(), not now(): the seed upserts every product in one transaction, and
-- now() would give them all the same time, collapsing `newest` to the id tie-break.
ALTER TABLE products ADD COLUMN created_at timestamptz NOT NULL DEFAULT clock_timestamp();
-- Existing rows: lower curated sort_order counts as newer, so `newest` keeps that order.
UPDATE products SET created_at = now() - make_interval(secs => sort_order);
CREATE INDEX products_created_at_idx ON products (created_at DESC, id);
CREATE INDEX products_price_idx ON products (price_eur_minor, id);
