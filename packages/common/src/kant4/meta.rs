//! Book + reference-system metadata for the Grundlegung zur Metaphysik der
//! Sitten editions (German Akademie-Ausgabe Band IV source + English
//! translation), consumed by
//! `md_prose_to_struct::corpus`. Pure data — string constants only, so the
//! parser crate owns the struct shapes.

pub const MODERNIZED_DIR: &str = "assets/kant4/curated/md_modernized";
pub const REVIEWED_DIR: &str = "assets/kant4/curated/md_reviewed";
pub const TRANSLATED_DIR: &str = "assets/kant4/curated/md_modernized_translated";
pub const OUTPUT_FILE: &str = "assets/kant4/derived/output.json";
pub const TRANSLATION_OUTPUT_FILE: &str = "assets/kant4/derived/translation_output.json";

pub const AUTHOR: &str = "Immanuel Kant";

// The bibliographic record is the copy-text actually transcribed — the
// Grundlegung as printed in Kant's gesammelte Schriften Bd. IV, Berlin:
// Georg Reimer, 1911 (pp. 385–463); the 1785 first edition the text presents
// is carried by ORIGINAL_YEAR.
pub const BOOK_SLUG: &str = "grundlegung-zur-metaphysik-der-sitten";
pub const BOOK_TITLE: &str = "Grundlegung zur Metaphysik der Sitten";
pub const LANGUAGE: &str = "de";
pub const SOURCE: &str = "Akademie-Ausgabe Band IV";
pub const YEAR: &str = "1911";
pub const PUBLISHER: &str = "Georg Reimer";
pub const PUBLICATION_PLACE: &str = "Berlin";
pub const VOLUME: &str = "IV";
pub const ORIGINAL_YEAR: i16 = 1785;
pub const ABOUT: &str = "This German edition reproduces the text of Kant's Grundlegung zur Metaphysik der Sitten as \
         printed in the Akademie-Ausgabe (Band IV). Margin markers refer to AA page numbers. The \
         text itself is in the public domain. The digital edition on Scholia — including its \
         modernized reading text — is prepared by Scholia Sodalitas, a community-driven project. \
         Corrections and refinements are welcome.";
pub const LICENCE: &str = "Public Domain (source text); CC BY-NC-ND 4.0 (modernized reading text)";

pub const BOOK_SLUG_EN: &str = "groundwork-for-the-metaphysics-of-morals";
pub const BOOK_TITLE_EN: &str = "Groundwork for the Metaphysics of Morals";
pub const LANGUAGE_EN: &str = "en";
pub const SOURCE_EN: &str = "Scholia Sodalitas";
pub const YEAR_EN: &str = "2026";
pub const PUBLISHER_EN: &str = "Scholia Sodalitas";
pub const ABOUT_EN: &str = "This English translation of Kant's Grundlegung zur Metaphysik der Sitten (Groundwork for \
         the Metaphysics of Morals) is a community project, published by Scholia Sodalitas — the \
         fellowship of contributors behind Scholia's own editions. It is prepared from the \
         Akademie-Ausgabe (Band IV) German text, which serves as the underlying source on Scholia.";
pub const LICENCE_EN: &str = "CC BY-NC-ND 4.0";

pub const AA_SYSTEM_SLUG: &str = "aa_iv";
pub const AA_SYSTEM_LABEL: &str = "Akademie-Ausgabe Band IV";
pub const AA_SYSTEM_LABEL_EN: &str = "Akademie-Ausgabe Band IV";
pub const AA_CITE_PRIORITY: i16 = 0;
pub const AA_CITE_TEMPLATE: &str = "AA IV {ref}";
