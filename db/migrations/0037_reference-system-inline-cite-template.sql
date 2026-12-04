-- The locator inside a run-in quotation's parenthetical citation
-- ("Hobbes 1651, 3"). Chicago author-date wants the bare locator there,
-- while `cite_template` labels the passage on quotation cards, where the
-- chapter name is useful. NULL = use `cite_template`.
ALTER TABLE reference_systems ADD COLUMN inline_cite_template TEXT;

-- The importer writes templates only when it creates a book, so existing
-- books are filled in here (sonnets / Paradise Lost, Leviathan, Peirce,
-- Ibsen, and the Hegel page and GW systems).
UPDATE reference_systems SET inline_cite_template = '{self}, {ref}'
WHERE slug = 'line' AND cite_template = '{self} · {ref}';

UPDATE reference_systems SET inline_cite_template = '{ref}'
WHERE (slug, cite_template) IN (
    ('orig1651', '{self} · p. {ref}'),
    ('orig-pub', '{self} · {ref}'),
    ('1873', '{parent}, {self} · p. {ref}'),
    ('orig1807', '{self} · S. {ref}'),
    ('orig1812', '{self} · S. {ref}')
);

UPDATE reference_systems SET inline_cite_template = 'GW 9, {ref}'
WHERE slug = 'gw9' AND cite_template = '{self} · GW 9, {ref}';

UPDATE reference_systems SET inline_cite_template = 'GW {ref}'
WHERE slug = 'gw' AND cite_template = '{self} · GW {ref}';
