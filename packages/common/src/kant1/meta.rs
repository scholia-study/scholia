//! Book + reference-system metadata for the Kritik der reinen Vernunft
//! editions (German B-edition source + English translation), consumed by
//! `md_prose_to_struct::corpus`. Pure data — string constants only, so the
//! parser crate owns the struct shapes.

pub const MODERNIZED_DIR: &str = "assets/kant1/curated/md_modernized";
pub const REVIEWED_DIR: &str = "assets/kant1/curated/md_reviewed";
pub const TRANSLATED_DIR: &str = "assets/kant1/curated/md_modernized_translated";
pub const OUTPUT_FILE: &str = "assets/kant1/derived/output.json";
pub const TRANSLATION_OUTPUT_FILE: &str = "assets/kant1/derived/translation_output.json";

pub const AUTHOR: &str = "Immanuel Kant";

// German source edition (the B-Auflage). The bibliographic record is the
// copy-text actually transcribed — KrV as printed in Kant's gesammelte
// Schriften Bd. III, Berlin: Georg Reimer, 1911 (title pages at
// assets/kant1/raw/pages/page-001.png, page-002.png); the edition
// presented ("Zweite Auflage 1787" per the half-title) is carried by
// EDITION + ORIGINAL_YEAR.
pub const BOOK_SLUG: &str = "kritik-der-reinen-vernunft-b";
pub const BOOK_TITLE: &str = "Kritik der reinen Vernunft [B]";
pub const LANGUAGE: &str = "de";
pub const SOURCE: &str = "Akademie-Ausgabe Band III";
pub const YEAR: &str = "1911";
pub const PUBLISHER: &str = "Georg Reimer";
pub const PUBLICATION_PLACE: &str = "Berlin";
pub const VOLUME: &str = "III";
pub const EDITION: &str = "2. Auflage (B)";
pub const ORIGINAL_YEAR: i16 = 1787;
pub const ABOUT: &str = "This German edition reproduces the text of Kant's Kritik der reinen Vernunft as printed in the \
         1911 Akademie-Ausgabe (Band III) facsimile of the second edition (B, 1787). Margin markers \
         refer to AA page numbers; inline B-edition pagination is preserved within the text. \
         The text itself is in public domain. The digital edition on Scholia — including its \
         modernized reading text — is prepared by Scholia Sodalitas, a community-driven project. \
         Corrections and refinements are welcome.";
pub const LICENCE: &str = "Public Domain (source text); CC BY-NC-ND 4.0 (modernized reading text)";

// English translation edition.
pub const BOOK_SLUG_EN: &str = "critique-of-pure-reason-b";
pub const BOOK_TITLE_EN: &str = "Critique of Pure Reason [B]";
pub const LANGUAGE_EN: &str = "en";
pub const SOURCE_EN: &str = "Scholia Sodalitas";
pub const YEAR_EN: &str = "2026";
/// The community imprint the translation is published under — the
/// fellowship (sodalitas) of Scholia contributors.
pub const PUBLISHER_EN: &str = "Scholia Sodalitas";
pub const ABOUT_EN: &str = "This English translation of Kant's Kritik der reinen Vernunft is a community project, \
         published by Scholia Sodalitas — the fellowship of contributors behind Scholia's own editions. \
         It is prepared from the 1911 Akademie-Ausgabe (Band III) facsimile of the second edition (B), \
         which serves as the underlying German text on Scholia.";
pub const LICENCE_EN: &str = "CC BY-NC-ND 4.0";

// Reference systems: the AA (block) system + the edition (inline) page system.
// Labels are per-edition-language; slugs/templates are shared.
pub const AA_SYSTEM_SLUG: &str = "aa_iii";
pub const AA_SYSTEM_LABEL: &str = "Akademie-Ausgabe Band III";
pub const AA_SYSTEM_LABEL_EN: &str = "Akademie-Ausgabe Band III";
pub const AA_CITE_TEMPLATE: &str = "AA III {ref}";
pub const EDITION_SYSTEM_SLUG: &str = "b_edition";
pub const EDITION_SYSTEM_LABEL: &str = "B-Auflage Seitenzahl";
pub const EDITION_SYSTEM_LABEL_EN: &str = "B-Edition Page Number";
pub const EDITION_CITE_TEMPLATE: &str = "B{ref}";
