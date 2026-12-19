-- Covers what the reference marks query reads from a book's sentences. Without
-- it the planner scans the whole sentences table, text included, for one book.

CREATE INDEX idx_sentences_book_reading
    ON sentences (book_id, sentence_number)
    INCLUDE (id, node_id, footnote_id, margin_note_id, canonical_passage_id);
