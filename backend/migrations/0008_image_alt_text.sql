-- Story 11-3 (FR-60.AC-4): alt text of each product image, written by `simian-seed images`.
-- Nullable because the fixture seed (story 1-5) has none; when present it is not blank.

ALTER TABLE product_images
    ADD COLUMN alt_text text,
    ADD CONSTRAINT product_images_alt_text_not_blank CHECK (
        alt_text IS NULL OR alt_text ~ '\S'
    );
