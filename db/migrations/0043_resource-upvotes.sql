-- A reader marks a reference helpful: one upvote per reader and reference,
-- with no downvotes. The count only orders a passage's references, together
-- with their editorial weight, and is never shown (ADR 0017).

CREATE TABLE resource_upvotes (
    resource_id UUID NOT NULL REFERENCES resources(id) ON DELETE CASCADE,
    user_id     UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (resource_id, user_id)
);

CREATE INDEX idx_resource_upvotes_user ON resource_upvotes (user_id);
