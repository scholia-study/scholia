-- Sources cited by curated external references (assets/links/external/*.yaml)
-- are declared in assets/links/bibliography.yaml and written by `link_import`.
-- `import_key` holds the bibliography key, so a corrected title or year
-- updates the source instead of creating a second one. Sources made in the
-- app or by the corpus importers keep it NULL.

ALTER TABLE sources ADD COLUMN import_key TEXT;

CREATE UNIQUE INDEX idx_sources_import_key
    ON sources (import_key)
    WHERE import_key IS NOT NULL;
