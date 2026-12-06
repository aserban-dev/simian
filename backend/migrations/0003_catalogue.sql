-- Catalogue (story 1-4, AD-10, ADR 0035). Owned by store::catalogue.
-- Localised text lives in *_translations; the English row is the per-field fallback.
-- Images are CDN paths only (FR-18.AC-1), never URLs or bytes.
CREATE TABLE categories (
    id uuid PRIMARY KEY,
    parent_id uuid REFERENCES categories (id) ON DELETE CASCADE,
    sort_order integer NOT NULL,
    image_thumbnail_path text,
    image_detail_path text,
    CHECK (parent_id IS DISTINCT FROM id),
    CHECK ((image_thumbnail_path IS NULL) = (image_detail_path IS NULL))
);

CREATE INDEX categories_parent_sort_idx ON categories (parent_id, sort_order, id);

CREATE TABLE category_translations (
    category_id uuid NOT NULL REFERENCES categories (id) ON DELETE CASCADE,
    lang text NOT NULL CHECK (lang IN ('en', 'es')),
    name text NOT NULL,
    tsv tsvector GENERATED ALWAYS AS (
        to_tsvector(CASE lang WHEN 'es' THEN 'spanish'::regconfig ELSE 'english'::regconfig END, name)
    ) STORED,
    PRIMARY KEY (category_id, lang)
);

CREATE INDEX category_translations_tsv_idx ON category_translations USING gin (tsv);

CREATE TABLE products (
    id uuid PRIMARY KEY,
    category_id uuid NOT NULL REFERENCES categories (id),
    sort_order integer NOT NULL,
    price_eur_minor bigint NOT NULL CHECK (price_eur_minor >= 0),
    original_price_eur_minor bigint CHECK (original_price_eur_minor > price_eur_minor),
    rating_average double precision CHECK (rating_average BETWEEN 1 AND 5),
    rating_count integer NOT NULL DEFAULT 0 CHECK (rating_count >= 0),
    -- C-7: no average without ratings, and none missing when there are ratings.
    CHECK ((rating_count = 0) = (rating_average IS NULL))
);

-- Listing keyset (sort key, id) per category (FR-12.AC-1).
CREATE INDEX products_category_sort_idx ON products (category_id, sort_order, id);

-- A non-English row may leave a field null; it then falls back to the English row.
CREATE TABLE product_translations (
    product_id uuid NOT NULL REFERENCES products (id) ON DELETE CASCADE,
    lang text NOT NULL CHECK (lang IN ('en', 'es')),
    title text,
    description text,
    tsv tsvector GENERATED ALWAYS AS (
        to_tsvector(
            CASE lang WHEN 'es' THEN 'spanish'::regconfig ELSE 'english'::regconfig END,
            coalesce(title, '') || ' ' || coalesce(description, '')
        )
    ) STORED,
    PRIMARY KEY (product_id, lang),
    CHECK (lang <> 'en' OR (title IS NOT NULL AND description IS NOT NULL))
);

CREATE INDEX product_translations_tsv_idx ON product_translations USING gin (tsv);

CREATE TABLE product_images (
    product_id uuid NOT NULL REFERENCES products (id) ON DELETE CASCADE,
    sort_order integer NOT NULL,
    thumbnail_path text NOT NULL,
    detail_path text NOT NULL,
    PRIMARY KEY (product_id, sort_order)
);
