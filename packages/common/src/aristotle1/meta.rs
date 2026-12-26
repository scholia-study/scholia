//! Book metadata for aristotle1's two editions: the Greek source text and the
//! English translation locked 1:1 to it.

pub const AUTHOR: &str = "Aristotle";

pub const ORIGINAL_YEAR: i16 = -330;
pub const ORIGINAL_YEAR_CIRCA: bool = true;

pub const BOOK_SLUG: &str = "ethika-nikomacheia";
pub const BOOK_TITLE: &str = "Ἠθικὰ Νικομάχεια";
pub const LANGUAGE: &str = "grc";
pub const YEAR: &str = "1894";
pub const PUBLISHER: &str = "Clarendon Press";
pub const PUBLICATION_PLACE: &str = "Oxford";
pub const MODERNIZED_DIR: &str = "assets/aristotle1/curated/md_modernized";
pub const OUTPUT_FILE: &str = "assets/aristotle1/derived/output.json";

pub const BOOK_SLUG_EN: &str = "nicomachean-ethics";
pub const BOOK_TITLE_EN: &str = "Nicomachean Ethics";
pub const LANGUAGE_EN: &str = "en";
pub const YEAR_EN: &str = "2026";
pub const PUBLISHER_EN: &str = "Scholia Sodalitas";
pub const TRANSLATED_DIR: &str = "assets/aristotle1/curated/md_modernized_translated";
pub const TRANSLATION_OUTPUT_FILE: &str = "assets/aristotle1/derived/translation_output.json";

/// Bekker page, column and line together (`1094a18`), which is how Aristotle
/// is cited. The book title supplies the work.
pub const LINE_SYSTEM_SLUG: &str = "bekker";
pub const LINE_SYSTEM_LABEL: &str = "Bekker";
pub const LINE_SYSTEM_REF_TYPE: &str = "block";
pub const LINE_CITE_PRIORITY: i16 = 0;
pub const LINE_CITE_TEMPLATE: &str = "{ref}";

pub const SOURCE: &str = "Greek text of Ingram Bywater's Aristotelis Ethica Nicomachea \
(Oxford: Clarendon Press, 1894). The words are Bywater's and the page, column and line \
numbers are Bekker's; the transcription was taken from the Perseus Digital Library's \
canonical-greekLit corpus, and the markup, chapter titles and apparatus of this edition \
are Scholia's own.";

pub const ABOUT: &str = "Aristotle's Nicomachean Ethics (Ἠθικὰ Νικομάχεια) in the Greek text \
constituted by Ingram Bywater, 1894. Bywater's editorial brackets are kept: ⟨ ⟩ marks what \
was supplied, [ ] what was judged interpolated.\n\nThe ten books and their chapters are the \
traditional ones. The chapter titles are Scholia's, offered as an aid to navigation.\n\n\
Bywater's text is in the public domain. Only the titles and the footnotes are licensed \
CC BY-NC-ND 4.0. Transcription credit to the Perseus Digital Library, Tufts University.\n\n\
The digital edition on Scholia is a community-driven project; corrections are welcome.";
pub const LICENCE: &str = "Public Domain";

pub const SOURCE_EN: &str = "An English reading translation prepared from Bywater's Greek text \
by Scholia Sodalitas.";

pub const ABOUT_EN: &str = "An English reading translation of Aristotle's Nicomachean Ethics, \
prepared from the Greek text of Ingram Bywater (Oxford, 1894).\n\nThe ten books and their \
chapters are the traditional ones. The chapter titles and the footnotes are Scholia's.\n\n\
This translation is Scholia's own work, licensed CC BY-NC-ND 4.0. A community project \
published by Scholia Sodalitas; corrections are welcome.";
pub const LICENCE_EN: &str = "CC BY-NC-ND 4.0";
