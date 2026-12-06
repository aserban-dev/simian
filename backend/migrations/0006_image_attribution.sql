-- Story 10-2 (FR-60.AC-4, FR-52.AC-1): attribution of each product image, read by
-- the public GET /credits. Nullable because the fixture seed (story 1-5) has no real
-- source; story 11-3 writes them. A row is either fully unattributed or carries a
-- non-blank source, licence and https source URL; the creator may be unknown (C-7).

ALTER TABLE product_images
    ADD COLUMN source text,
    ADD COLUMN license text,
    ADD COLUMN creator_name text,
    ADD COLUMN source_url text,
    ADD CONSTRAINT product_images_attribution_all_or_none CHECK (
        (source IS NULL AND license IS NULL AND source_url IS NULL AND creator_name IS NULL)
        OR (
            source IS NOT NULL AND source ~ '\S'
            AND license IS NOT NULL AND license ~ '\S'
            AND source_url IS NOT NULL AND source_url ~ '\S'
        )
    ),
    ADD CONSTRAINT product_images_source_url_https CHECK (
        source_url IS NULL OR source_url ~ '^https://[^\s/]+'
    ),
    ADD CONSTRAINT product_images_creator_name_not_blank CHECK (
        creator_name IS NULL OR creator_name ~ '\S'
    );
