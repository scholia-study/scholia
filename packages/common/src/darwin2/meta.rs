//! Book + reference-system metadata for darwin2 (*The Descent of Man*, second
//! edition, in the New York printing of 1875).

/// The one curated layer, as for darwin1: the parser builds this corpus in
/// `single` mode.
pub const CURATED_DIR: &str = "assets/darwin2/curated/md_reviewed";
pub const OUTPUT_FILE: &str = "assets/darwin2/derived/output.json";

pub const AUTHOR: &str = "Charles Darwin";
pub const BOOK_SLUG: &str = "the-descent-of-man";
pub const BOOK_TITLE: &str = "The Descent of Man, and Selection in Relation to Sex";
pub const LANGUAGE: &str = "en";
pub const YEAR: &str = "1875";
pub const EDITION: &str = "2nd ed., revised and augmented";
/// First published in two volumes in 1871; the second edition, which this
/// printing carries, came out in 1874.
pub const ORIGINAL_YEAR: i16 = 1871;
pub const PUBLISHER: &str = "D. Appleton and Company";
pub const PUBLICATION_PLACE: &str = "New York";

pub const SOURCE: &str = "Set from the second edition in Appleton's one-volume printing \
    (New York, 1875), via Wikisource's transcription, checked against a scan of the printing \
    in the Internet Archive. The figures are reproduced from that scan.";

pub const ABOUT: &str = "Darwin's account of human evolution and of sexual selection. The \
    first part argues from anatomy, embryology and the mental and moral faculties that man \
    is descended from some lower form; the second and longest part sets out the theory of \
    sexual selection and follows it through the animal kingdom, from crustaceans and insects \
    to birds and mammals; the third applies it to man and to the differences between the \
    races. The book was first published in 1871; this is the text of the revised second \
    edition of 1874, with Huxley's note on the brain, in the American printing of 1875. \
    The pagination is that of 1875; the printed table of contents, the list of additions and \
    the index are omitted.";
pub const LICENCE: &str = "Public Domain";

/// The `{{{ }}}` system: the page numbers of the 1875 printing, Roman in the
/// front matter.
pub const PAGE_SYSTEM_SLUG: &str = "orig1875";
pub const PAGE_SYSTEM_LABEL: &str = "1875 edition";
pub const PAGE_SYSTEM_REF_TYPE: &str = "block";
pub const PAGE_CITE_PRIORITY: i16 = 0;
pub const PAGE_CITE_TEMPLATE: &str = "{self} · p. {ref}";
pub const PAGE_INLINE_CITE_TEMPLATE: &str = "{ref}";
