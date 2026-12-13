//! Book + reference-system metadata for the Religion innerhalb der Grenzen
//! der bloßen Vernunft editions (German Akademie-Ausgabe Band VI source +
//! English translation), consumed by `md_prose_to_struct::corpus`. Pure
//! data — string constants only, so the parser crate owns the struct shapes.

pub const MODERNIZED_DIR: &str = "assets/kant5/curated/md_modernized";
pub const REVIEWED_DIR: &str = "assets/kant5/curated/md_reviewed";
pub const TRANSLATED_DIR: &str = "assets/kant5/curated/md_modernized_translated";
pub const OUTPUT_FILE: &str = "assets/kant5/derived/output.json";
pub const TRANSLATION_OUTPUT_FILE: &str = "assets/kant5/derived/translation_output.json";

pub const AUTHOR: &str = "Immanuel Kant";

// The bibliographic record is the copy-text actually transcribed — the
// Religion as printed in Kant's gesammelte Schriften Bd. VI, Berlin: Georg
// Reimer, 1914 (pp. 1–202), which follows the 1794 second edition; the 1793
// first edition is carried by ORIGINAL_YEAR.
pub const BOOK_SLUG: &str = "die-religion-innerhalb-der-grenzen-der-blossen-vernunft";
pub const BOOK_TITLE: &str = "Die Religion innerhalb der Grenzen der bloßen Vernunft";
pub const LANGUAGE: &str = "de";
pub const SOURCE: &str = "Akademie-Ausgabe Band VI";
pub const YEAR: &str = "1914";
pub const PUBLISHER: &str = "Georg Reimer";
pub const PUBLICATION_PLACE: &str = "Berlin";
pub const VOLUME: &str = "VI";
pub const ORIGINAL_YEAR: i16 = 1793;
pub const ABOUT: &str = "This German edition reproduces the text of Kant's Die Religion innerhalb der Grenzen der \
         bloßen Vernunft as printed in the Akademie-Ausgabe (Band VI), which follows the second \
         edition of 1794. Passages Kant added in 1794 begin with (†). Margin markers refer to AA \
         page numbers. The text itself is in the public domain. The digital edition on Scholia — \
         including its modernized reading text — is prepared by Scholia Sodalitas, a \
         community-driven project. Corrections and refinements are welcome.";
pub const LICENCE: &str = "Public Domain (source text); CC BY-NC-ND 4.0 (modernized reading text)";

pub const BOOK_SLUG_EN: &str = "religion-within-the-bounds-of-mere-reason";
pub const BOOK_TITLE_EN: &str = "Religion within the Bounds of Mere Reason";
pub const LANGUAGE_EN: &str = "en";
pub const SOURCE_EN: &str = "Scholia Sodalitas";
pub const YEAR_EN: &str = "2026";
pub const PUBLISHER_EN: &str = "Scholia Sodalitas";
pub const ABOUT_EN: &str = "This English translation of Kant's Die Religion innerhalb der Grenzen der bloßen \
         Vernunft (Religion within the Bounds of Mere Reason) is a community project, published by \
         Scholia Sodalitas — the fellowship of contributors behind Scholia's own editions. It is \
         prepared from the Akademie-Ausgabe (Band VI) German text, which serves as the underlying \
         source on Scholia. Passages Kant added in the second edition of 1794 begin with (†).";
pub const LICENCE_EN: &str = "CC BY-NC-ND 4.0";

pub const AA_SYSTEM_SLUG: &str = "aa_vi";
pub const AA_SYSTEM_LABEL: &str = "Akademie-Ausgabe Band VI";
pub const AA_SYSTEM_LABEL_EN: &str = "Akademie-Ausgabe Band VI";
pub const AA_CITE_PRIORITY: i16 = 0;
pub const AA_CITE_TEMPLATE: &str = "AA VI {ref}";
