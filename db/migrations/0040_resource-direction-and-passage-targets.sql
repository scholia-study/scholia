-- References gain a direction and may point at another Scholia passage
-- instead of an external source (ADR 0016).
--
-- A row is always seen from its anchor. With an external source, `direction`
-- records which side cites the other. With a target passage, the anchor is
-- the citing end and the target the cited end, so the row is `refers_to`
-- from the anchor and reads as `referenced_by` from the target; the CHECK
-- pins that so the stored value never contradicts the shape.
--
-- Targets are always sentence-level; book, node and sentence kind come from
-- the target sentences themselves.

CREATE TYPE reference_direction AS ENUM ('refers_to', 'referenced_by');

ALTER TABLE resources
    ADD COLUMN direction reference_direction NOT NULL DEFAULT 'referenced_by',
    ADD COLUMN target_sentence_start_id UUID REFERENCES sentences(id) ON DELETE CASCADE,
    ADD COLUMN target_sentence_end_id   UUID REFERENCES sentences(id) ON DELETE CASCADE;

ALTER TABLE resources ALTER COLUMN direction DROP DEFAULT;

ALTER TABLE resources
    ADD CONSTRAINT chk_resource_target_range CHECK (
        target_sentence_end_id IS NULL OR target_sentence_start_id IS NOT NULL
    ),
    ADD CONSTRAINT chk_resource_counterpart CHECK (
        target_sentence_start_id IS NULL OR (
            source_id IS NULL
            AND source_page_start IS NULL
            AND source_page_end IS NULL
            AND source_location_freeform IS NULL
        )
    ),
    ADD CONSTRAINT chk_resource_link_direction CHECK (
        target_sentence_start_id IS NULL OR direction = 'refers_to'
    );

CREATE INDEX idx_resources_target_start ON resources (target_sentence_start_id)
    WHERE target_sentence_start_id IS NOT NULL;
CREATE INDEX idx_resources_target_end ON resources (target_sentence_end_id)
    WHERE target_sentence_end_id IS NOT NULL;

-- Never used by the app; passage-to-passage links live on `resources` now.
-- Empty on dev and prod when this was written; refuse rather than lose data.
DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM cross_references) THEN
        RAISE EXCEPTION 'cross_references is not empty; migrate its rows before dropping it';
    END IF;
END
$$;

DROP TABLE cross_references;
