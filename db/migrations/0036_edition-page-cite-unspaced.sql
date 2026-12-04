-- Single-letter edition page citations print unspaced (B7, E12), the
-- scholarly convention. The importer writes cite_template only when it
-- creates a book, so existing books need this.
UPDATE reference_systems SET cite_template = 'B{ref}'
WHERE slug = 'b_edition' AND cite_template = 'B {ref}';

UPDATE reference_systems SET cite_template = 'E{ref}'
WHERE slug = 'e1790' AND cite_template = 'E {ref}';
