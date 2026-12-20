//! Book + reference-system metadata for the Kritik der reinen Vernunft
//! first edition (A, 1781): the German source transcribed from the Deutsches
//! Textarchiv base-format TEI, plus the English translation. Pure data —
//! string constants only, so the parser crate owns the struct shapes.

pub const MODERNIZED_DIR: &str = "assets/kant0/curated/md_modernized";
pub const REVIEWED_DIR: &str = "assets/kant0/curated/md_reviewed";
pub const TRANSLATED_DIR: &str = "assets/kant0/curated/md_modernized_translated";
pub const OUTPUT_FILE: &str = "assets/kant0/derived/output.json";
pub const TRANSLATION_OUTPUT_FILE: &str = "assets/kant0/derived/translation_output.json";

pub const AUTHOR: &str = "Immanuel Kant";

pub const BOOK_SLUG: &str = "kritik-der-reinen-vernunft-a";
pub const BOOK_TITLE: &str = "Kritik der reinen Vernunft [A]";
pub const LANGUAGE: &str = "de";
pub const SOURCE: &str = "Deutsches Textarchiv";
pub const YEAR: &str = "1781";
pub const PUBLISHER: &str = "Johann Friedrich Hartknoch";
pub const PUBLICATION_PLACE: &str = "Riga";
pub const EDITION: &str = "1. Auflage (A)";
pub const ORIGINAL_YEAR: i16 = 1781;
pub const ABOUT: &str = "This German edition reproduces the text of Kant's Kritik der reinen Vernunft as printed in the \
         first edition (A, Riga: Hartknoch, 1781), transcribed from the Deutsches Textarchiv. \
         Margin markers refer to the pagination of the first edition. The text itself is in the \
         public domain. The digital edition on Scholia is prepared by Scholia Sodalitas, a \
         community-driven project. Corrections and refinements are welcome.";
pub const LICENCE: &str = "CC BY-SA 4.0";

pub const BOOK_SLUG_EN: &str = "critique-of-pure-reason-a";
pub const BOOK_TITLE_EN: &str = "Critique of Pure Reason [A]";
pub const LANGUAGE_EN: &str = "en";
pub const SOURCE_EN: &str = "Scholia Sodalitas";
pub const YEAR_EN: &str = "2026";
pub const PUBLISHER_EN: &str = "Scholia Sodalitas";
pub const ABOUT_EN: &str = "This English translation of Kant's Kritik der reinen Vernunft is a community project, \
         published by Scholia Sodalitas — the fellowship of contributors behind Scholia's own editions. \
         It is prepared from the German text of the first edition (A, 1781), which serves as the \
         underlying source on Scholia.";
pub const LICENCE_EN: &str = "CC BY-NC-ND 4.0";

pub const EDITION_SYSTEM_SLUG: &str = "a_edition";
pub const EDITION_SYSTEM_LABEL: &str = "A-Auflage Seitenzahl";
pub const EDITION_SYSTEM_LABEL_EN: &str = "A-Edition Page Number";
pub const EDITION_CITE_PRIORITY: i16 = 0;
pub const EDITION_CITE_TEMPLATE: &str = "A{ref}";
