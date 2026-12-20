//! Book + reference-system metadata for darwin1 (*On the Origin of Species*,
//! 1859).

/// The one curated layer: Darwin's English needs no modernized companion, so
/// the parser builds this corpus in `single` mode.
pub const CURATED_DIR: &str = "assets/darwin1/curated/md_reviewed";
pub const OUTPUT_FILE: &str = "assets/darwin1/derived/output.json";

pub const AUTHOR: &str = "Charles Darwin";
pub const BOOK_SLUG: &str = "on-the-origin-of-species";
pub const BOOK_TITLE: &str = "On the Origin of Species";
pub const LANGUAGE: &str = "en";
pub const YEAR: &str = "1859";
pub const PUBLISHER: &str = "John Murray";
pub const PUBLICATION_PLACE: &str = "London";

pub const SOURCE: &str = "Set from the first edition (London: John Murray, 1859), via \
    Wikisource's transcription, validated page by page against a facsimile. The folded \
    diagram is redrawn from the 1859 lithograph.";

pub const ABOUT: &str = "Darwin's argument that species are not separately created but \
    descend, with modification, from earlier ones, and that natural selection is the main \
    means of that modification. The book begins from the breeding of domestic animals and \
    plants, sets out the struggle for existence and the principle of selection, takes up the \
    difficulties of the theory, and then follows it through the geological record, \
    geographical distribution, and classification. This is the text of the first edition of \
    1859, with its pagination; the printed table of contents and the index are omitted.";
pub const LICENCE: &str = "Public Domain";

/// The `{{{ }}}` system: the page numbers of the 1859 printing.
pub const PAGE_SYSTEM_SLUG: &str = "orig1859";
pub const PAGE_SYSTEM_LABEL: &str = "1859 edition";
pub const PAGE_SYSTEM_REF_TYPE: &str = "block";
pub const PAGE_CITE_PRIORITY: i16 = 0;
pub const PAGE_CITE_TEMPLATE: &str = "{self} · p. {ref}";
pub const PAGE_INLINE_CITE_TEMPLATE: &str = "{ref}";
