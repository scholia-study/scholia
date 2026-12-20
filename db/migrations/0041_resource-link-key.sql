-- Curated passage links (assets/links/*.yaml) are applied by `link_import`.
-- Each YAML entry carries a permanent UUIDv7 `id`, stored as `link_key`, so a
-- corrected passage, page or note updates the same row and keeps its votes.
-- `link_file` names the file that owns the row, so a re-run removes links
-- dropped from it without touching editor or community references, which
-- keep both columns NULL. `weight` (1 passing, 2 substantive, 3 central)
-- orders a passage's references together with reader upvotes. See ADR 0017.

ALTER TABLE resources
    ADD COLUMN link_key UUID,
    ADD COLUMN link_file TEXT,
    ADD COLUMN weight SMALLINT NOT NULL DEFAULT 2 CHECK (weight BETWEEN 1 AND 3),
    ADD CONSTRAINT resources_link_key_has_file
        CHECK ((link_key IS NULL) = (link_file IS NULL));

CREATE UNIQUE INDEX idx_resources_link_key
    ON resources (link_key)
    WHERE link_key IS NOT NULL;

CREATE INDEX idx_resources_link_file
    ON resources (link_file)
    WHERE link_file IS NOT NULL;
