//! Book + reference-system metadata for the Kritik der praktischen Vernunft editions
//! (German Akademie-Ausgabe Band V source + English translation), consumed by
//! `md_prose_to_struct::corpus`. Pure data — string constants only, so the
//! parser crate owns the struct shapes.

pub const MODERNIZED_DIR: &str = "assets/kant2/curated/md_modernized";
pub const REVIEWED_DIR: &str = "assets/kant2/curated/md_reviewed";
pub const TRANSLATED_DIR: &str = "assets/kant2/curated/md_modernized_translated";
pub const OUTPUT_FILE: &str = "assets/kant2/derived/output.json";
pub const TRANSLATION_OUTPUT_FILE: &str = "assets/kant2/derived/translation_output.json";

pub const AUTHOR: &str = "Immanuel Kant";

// German source edition. The bibliographic record is the copy-text
// actually transcribed — KpV as printed in Kant's gesammelte Schriften
// Bd. V, Berlin: Georg Reimer, 1913 (title pages transcribed in
// assets/kant2/raw/49543-h.htm); the 1788 first edition the text
// presents is carried by ORIGINAL_YEAR (and the e1788 marker system).
pub const BOOK_SLUG: &str = "kritik-der-praktischen-vernunft";
pub const BOOK_TITLE: &str = "Kritik der praktischen Vernunft";
pub const LANGUAGE: &str = "de";
pub const SOURCE: &str = "Akademie-Ausgabe Band V";
pub const YEAR: &str = "1913";
pub const PUBLISHER: &str = "Georg Reimer";
pub const PUBLICATION_PLACE: &str = "Berlin";
pub const VOLUME: &str = "V";
pub const ORIGINAL_YEAR: i16 = 1788;
pub const ABOUT: &str = "This German edition reproduces the text of Kant's Kritik der praktischen Vernunft as printed in the \
         Akademie-Ausgabe (Band V). Margin markers refer to AA page numbers; the original 1788 \
         first-edition pagination is preserved inline. The text itself is in the public domain. \
         The digital edition on Scholia — including its modernized reading text — is prepared by \
         Scholia Sodalitas, a community-driven project. Corrections and refinements are welcome.";
pub const LICENCE: &str = "Public Domain (source text); CC BY-NC-ND 4.0 (modernized reading text)";

// English translation edition.
pub const BOOK_SLUG_EN: &str = "critique-of-practical-reason";
pub const BOOK_TITLE_EN: &str = "Critique of Practical Reason";
pub const LANGUAGE_EN: &str = "en";
pub const SOURCE_EN: &str = "Scholia Sodalitas";
pub const YEAR_EN: &str = "2026";
/// The community imprint the translation is published under — the
/// fellowship (sodalitas) of Scholia contributors.
pub const PUBLISHER_EN: &str = "Scholia Sodalitas";
pub const ABOUT_EN: &str = "This English translation of Kant's Kritik der praktischen Vernunft (Critique of Practical \
         Reason) is a community project, published by Scholia Sodalitas — the fellowship of \
         contributors behind Scholia's own editions. It is prepared from the Akademie-Ausgabe (Band V) \
         German text, which serves as the underlying source on Scholia.";
pub const LICENCE_EN: &str = "CC BY-NC-ND 4.0";

// Reference systems: the AA (block) system + the edition (inline) page system.
pub const AA_SYSTEM_SLUG: &str = "aa_v";
pub const AA_SYSTEM_LABEL: &str = "Akademie-Ausgabe Band V";
pub const AA_SYSTEM_LABEL_EN: &str = "Akademie-Ausgabe Band V";
pub const AA_CITE_TEMPLATE: &str = "AA V {ref}";
pub const EDITION_SYSTEM_SLUG: &str = "e1788";
pub const EDITION_SYSTEM_LABEL: &str = "Erstausgabe 1788";
pub const EDITION_SYSTEM_LABEL_EN: &str = "First Edition 1788";
pub const EDITION_CITE_TEMPLATE: &str = "A{ref}";
