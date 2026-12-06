-- Story 3-2: `newest` sort needs a creation time; price sort and bounds get an index.
ALTER TABLE products ADD COLUMN created_at timestamptz NOT NULL DEFAULT now();
CREATE INDEX products_created_at_idx ON products (created_at DESC, id);
CREATE INDEX products_price_idx ON products (price_eur_minor, id);
