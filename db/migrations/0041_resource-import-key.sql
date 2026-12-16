-- Curated passage links (assets/links/*.yaml) are applied by `link_import`,
-- which owns the rows it writes: `import_key` names each one, so a re-run
-- updates its own rows and removes those dropped from the file without
-- touching editor or community references, which keep it NULL.

ALTER TABLE resources ADD COLUMN import_key TEXT;

CREATE UNIQUE INDEX idx_resources_import_key
    ON resources (import_key)
    WHERE import_key IS NOT NULL;
