//! Book + reference-system metadata for darwin4 (*The Foundations of the Origin
//! of Species*, 1909).

/// The one curated layer, as for darwin1: the parser builds this corpus in
/// `single` mode.
pub const CURATED_DIR: &str = "assets/darwin4/curated/md_reviewed";
pub const OUTPUT_FILE: &str = "assets/darwin4/derived/output.json";

pub const AUTHOR: &str = "Charles Darwin";
pub const BOOK_SLUG: &str = "the-foundations-of-the-origin-of-species";
pub const BOOK_TITLE: &str = "The Foundations of the Origin of Species";
pub const LANGUAGE: &str = "en";
pub const YEAR: &str = "1909";
/// The 1844 essay, the longer and later of the two sketches.
pub const ORIGINAL_YEAR: i16 = 1844;
pub const PUBLISHER: &str = "Cambridge University Press";
pub const PUBLICATION_PLACE: &str = "Cambridge";

pub const SOURCE: &str = "Set from the first edition, edited by Francis Darwin (Cambridge: at \
    the University Press, 1909), via a public-domain transcription checked against scans of \
    two copies.";

pub const ABOUT: &str = "Two early statements of the theory of the Origin, neither written \
    for publication in this form: a pencil sketch of 1842 and the much longer essay of 1844, \
    which Darwin asked his wife to have published if he died before finishing his work. His \
    son Francis Darwin edited both in 1909, with an introduction and with footnotes that \
    compare them with the Origin and print further passages from the manuscript. Square \
    brackets enclose words erased in the manuscript; angle brackets enclose the editor's \
    insertions, among them a question mark after a doubtful reading. The pagination is that \
    of 1909; the printed table of contents, the index, the portrait and the facsimile of a \
    manuscript page are omitted.";
pub const LICENCE: &str = "Public Domain";

/// The `{{{ }}}` system: the page numbers of the 1909 printing, Roman in the
/// front matter.
pub const PAGE_SYSTEM_SLUG: &str = "orig1909";
pub const PAGE_SYSTEM_LABEL: &str = "1909 edition";
pub const PAGE_SYSTEM_REF_TYPE: &str = "block";
pub const PAGE_CITE_PRIORITY: i16 = 0;
pub const PAGE_CITE_TEMPLATE: &str = "{self} · p. {ref}";
pub const PAGE_INLINE_CITE_TEMPLATE: &str = "{ref}";
