//! Book + reference-system metadata for darwin3 (*Journal of Researches*,
//! second edition, in the printing of 1860).

/// The one curated layer, as for darwin1: the parser builds this corpus in
/// `single` mode.
pub const CURATED_DIR: &str = "assets/darwin3/curated/md_reviewed";
pub const OUTPUT_FILE: &str = "assets/darwin3/derived/output.json";

pub const AUTHOR: &str = "Charles Darwin";
pub const BOOK_SLUG: &str = "journal-of-researches";
pub const BOOK_TITLE: &str = "Journal of Researches";
pub const LANGUAGE: &str = "en";
pub const YEAR: &str = "1860";
pub const EDITION: &str = "2nd ed., tenth thousand";
/// The second edition, revised in 1845, whose text this printing carries;
/// first published 1839.
pub const ORIGINAL_YEAR: i16 = 1845;
pub const PUBLISHER: &str = "John Murray";
pub const PUBLICATION_PLACE: &str = "London";

pub const SOURCE: &str = "Set from the printing of 1860 (London: John Murray, tenth thousand), \
    via Wikisource's transcription, checked against a scan of the printing. The woodcuts are \
    reproduced from scans.";

pub const ABOUT: &str = "Darwin's account of the voyage of H.M.S. Beagle, 1831 to 1836, \
    known today as The Voyage of the Beagle. It follows his journeys in South America, the \
    Galapagos Islands, Tahiti, New Zealand and Australia, and records what he observed of \
    their geology, plants, animals and peoples, among them the fossils and island species he \
    later drew on in the Origin. The Journal was first published in 1839; this is the text of \
    the second edition, revised in 1845, in the printing of 1860, which adds a postscript. \
    The pagination is that of 1860; the printed table of contents and the index are omitted.";
pub const LICENCE: &str = "Public Domain";

/// The `{{{ }}}` system: the page numbers of the 1860 printing, Roman in the
/// front matter.
pub const PAGE_SYSTEM_SLUG: &str = "orig1860";
pub const PAGE_SYSTEM_LABEL: &str = "1860 edition";
pub const PAGE_SYSTEM_REF_TYPE: &str = "block";
pub const PAGE_CITE_PRIORITY: i16 = 0;
pub const PAGE_CITE_TEMPLATE: &str = "{self} · p. {ref}";
pub const PAGE_INLINE_CITE_TEMPLATE: &str = "{ref}";
