//! Per-corpus configuration for the shared annotated-prose parser. Canonical
//! data lives in `common::kant1` / `common::kant3` (TOC tables, filename rules,
//! book metadata); this assembles it into a [`Corpus`] per corpus × edition. A
//! new prose corpus (e.g. hegel1) = a new `common::<corpus>` module + a builder
//! arm here — never a new parser.

use crate::roman::MarkerSort;
use text_struct::model::{BookData, NodeSource, ReferenceSystemData};

/// One flattened TOC row: (flat_index, page, depth, label, slug_override).
/// The page is the corpus page key's value as a string — kant's numeric AA
/// page, hegel1's Roman-or-Arabic 1807 page — `None` for a node that opens
/// before the first numbered page.
pub type FlatEntry = common::FlatTocEntry;

/// The English-TOC config a corpus may carry for its translation edition.
/// kant1 has a curated English TOC (labels validated against it, English
/// filenames mapped to German by flat index); kant3 has none — the translated
/// files' front-matter labels are the authority and filenames are shared.
pub struct EnToc {
    pub entries: Vec<FlatEntry>,
    pub filenames: Vec<(usize, String)>,
}

pub struct Corpus {
    pub name: &'static str,
    /// Book metadata for the edition being built (source or translation).
    pub book: BookData,
    pub reference_systems: Vec<ReferenceSystemData>,
    /// Reviewed-layer TOC (faithful labels) — source mode validates the
    /// reviewed files against it.
    pub toc_reviewed: Vec<FlatEntry>,
    /// Modernized-layer TOC (modern labels) — drives node labels in source
    /// mode and structural validation everywhere.
    pub toc_modernized: Vec<FlatEntry>,
    /// Translation-edition TOC config; `None` = front-matter labels are the
    /// authority (kant3).
    pub toc_en: Option<EnToc>,
    /// Canonical (German) filenames by flat index.
    pub filenames: Vec<(usize, String)>,
    pub position_number: fn(usize) -> usize,
    pub slugify: fn(&str) -> String,
    pub modernized_dir: String,
    pub reviewed_dir: String,
    pub translated_dir: String,
    pub output_file: String,
    /// Figure caption label word ("Abbildung" for the German edition,
    /// "Figure" for the translation).
    pub figure_label: &'static str,
    /// Figure captions open with the printing's own label ("Fig. 12."), which
    /// supplies the figure's number in place of the pipeline's catalogue
    /// numbering (darwin2).
    pub printed_figure_numbers: bool,
    pub aa_system_slug: &'static str,
    pub edition_system_slug: &'static str,
    /// The 1790 first edition paginates its preface in Roman numerals and its
    /// body in Arabic — fall back to an Arabic parse for the edition system's
    /// sort order (kant3 only).
    pub edition_sort_arabic_fallback: bool,
    /// Summary labels for the two marker systems (stderr only).
    pub marker_labels: (&'static str, &'static str),
    /// The source edition's own language is English (hobbes1), so both layers
    /// split with the English sentence splitter; false = German source
    /// (kant1/kant3/hegel1).
    pub source_splitter_en: bool,
    /// The copy-text points with period-strength colons (Early Modern
    /// convention — hobbes1): a capitalized word after ": " begins a new
    /// sentence.
    pub strong_colon_splits: bool,
    /// Never split inside parentheses (or directly before one): citation
    /// apparatus stays inside its host sentence instead of shedding
    /// abbreviation-period fragments (hegel2, both editions).
    pub paren_protected_splits: bool,
    /// Citation apparatus does not end sentences: a day ordinal before a
    /// month name, a number or Roman ordinal before a Roman numeral, a
    /// reference noun or an abbreviated reference word ("den 25. May",
    /// "VII. Beilage", "§. 261. Anm."). Applies on top of
    /// `paren_protected_splits` (hegel4).
    pub reference_protected_splits: bool,
    /// The copy-text enumerates inline with bare "1. … 2. …" numerals
    /// (peirce1): a split lands BEFORE such an enumerator, so the numeral
    /// leads the item it introduces instead of dangling off the previous
    /// sentence. Citation numbers ("cap. 25.") are guarded and unaffected.
    pub enum_label_splits: bool,
    /// Selects the Greek sentence splitter (`split_sentences_grc_forced`):
    /// `.` and `;` (the Greek question mark) terminate a sentence, with no
    /// capital-letter requirement after the terminator. The ano teleia (`·`)
    /// is deliberately NOT a terminator — it is a colon-strength mark within
    /// a Greek sentence, not a boundary.
    pub greek_splitter: bool,
    /// The source edition has ONE curated layer (`modernized_dir`) and no
    /// original-orthography companion, yet still carries a parity-locked
    /// translation — a shape `--single` cannot express, since that flag
    /// forbids a translation build. Source mode reads one layer for such a
    /// corpus; translation mode is unaffected.
    pub single_layer_source: bool,
    /// How the primary system's marker values sort.
    pub marker_sort: MarkerSort,
    /// `{{ N }}` / `{{ N A }}` section markers sort as N×10 / N×10+rank
    /// (hegel4's §§ and the Remark that follows each), not as page numbers.
    pub section_remark_sort: bool,
    /// The copy-text carries `::: remark` fences (smaller-type Anmerkungen);
    /// their paragraphs become `block_type: "remark"` blocks (hegel4).
    pub remark_fences: bool,
    /// Per-node sub-work source (essay collections): flat index → the paper's
    /// original imprint, which the importer turns into a 'chapter' source row
    /// so quotations cite the essay in its original venue. `None` for works
    /// that are one bibliographic unit (every corpus but peirce1).
    pub node_source: Option<fn(usize) -> Option<NodeSource>>,
    /// Frozen English node slugs, one per TOC entry, for a translation
    /// edition without a `toc_en` whose German slugs would otherwise leak
    /// into English URLs and ltree paths (hegel2/3/4). `None` keeps the
    /// entry's own slug override.
    pub translation_slugs: Option<&'static [&'static str]>,
}

/// peirce1's per-paper sub-work source: title from the canonical TOC, imprint
/// from the parallel table.
fn peirce1_node_source(flat_index: usize) -> Option<NodeSource> {
    use common::peirce1::{meta, toc};
    let (year, journal, volume) = *meta::PAPER_IMPRINTS.get(flat_index)?;
    let (_, _, _, label, _) = toc::flat_toc_entries().into_iter().nth(flat_index)?;
    Some(NodeSource {
        title: label.to_string(),
        publication_year: Some(year),
        journal_name: Some(journal.to_string()),
        volume: Some(volume.to_string()),
    })
}

struct SystemSpec {
    slug: &'static str,
    label: &'static str,
    template: &'static str,
    priority: Option<i16>,
    margin_prefix: Option<&'static str>,
}

// Default-citation system per corpus, matching scholarly convention:
// kant1 cites by B pagination ("B 132"), kant3 by AA volume page
// ("AA V 212"). The sibling system stays citation-capable but
// non-default (priority None).
fn systems(aa: SystemSpec, edition: SystemSpec) -> Vec<ReferenceSystemData> {
    vec![
        ReferenceSystemData {
            slug: aa.slug.to_string(),
            label: aa.label.to_string(),
            ref_type: "block".to_string(),
            cite_priority: aa.priority,
            cite_template: Some(aa.template.to_string()),
            inline_cite_template: None,
            margin_prefix: aa.margin_prefix.map(str::to_string),
        },
        ReferenceSystemData {
            slug: edition.slug.to_string(),
            label: edition.label.to_string(),
            ref_type: "inline".to_string(),
            cite_priority: edition.priority,
            cite_template: Some(edition.template.to_string()),
            inline_cite_template: None,
            margin_prefix: edition.margin_prefix.map(str::to_string),
        },
    ]
}

/// Bibliographic imprint of the record the edition's source row asserts —
/// the copy-text's own publication facts, plus the identity year of the
/// edition it presents. The Scholia translation editions are their own
/// record (no imprint), carrying only the identity year.
struct Imprint {
    publisher: Option<&'static str>,
    place: Option<&'static str>,
    volume: Option<&'static str>,
    edition: Option<&'static str>,
    original_year: Option<i16>,
    /// The year is a scholarly estimate, not an imprint date.
    original_year_circa: bool,
}

struct BookSpec {
    slug: &'static str,
    title: &'static str,
    author: &'static str,
    language: &'static str,
    source: &'static str,
    year: &'static str,
    about: &'static str,
    licence: &'static str,
    imprint: Imprint,
}

pub fn by_name(name: &str, translation: bool) -> Option<Corpus> {
    match name {
        "kant0" => {
            use common::kant0::{filenames, meta, toc, toc_mod};
            let (book, figure_label, output_file) = if translation {
                (
                    book_data(BookSpec {
                        slug: meta::BOOK_SLUG_EN,
                        title: meta::BOOK_TITLE_EN,
                        author: meta::AUTHOR,
                        language: meta::LANGUAGE_EN,
                        source: meta::SOURCE_EN,
                        year: meta::YEAR_EN,
                        about: meta::ABOUT_EN,
                        licence: meta::LICENCE_EN,
                        imprint: Imprint {
                            publisher: Some(meta::PUBLISHER_EN),
                            place: None,
                            volume: None,
                            edition: None,
                            original_year: Some(meta::ORIGINAL_YEAR),
                            original_year_circa: false,
                        },
                    }),
                    "Figure",
                    meta::TRANSLATION_OUTPUT_FILE,
                )
            } else {
                (
                    book_data(BookSpec {
                        slug: meta::BOOK_SLUG,
                        title: meta::BOOK_TITLE,
                        author: meta::AUTHOR,
                        language: meta::LANGUAGE,
                        source: meta::SOURCE,
                        year: meta::YEAR,
                        about: meta::ABOUT,
                        licence: meta::LICENCE,
                        imprint: Imprint {
                            publisher: Some(meta::PUBLISHER),
                            place: Some(meta::PUBLICATION_PLACE),
                            volume: None,
                            edition: Some(meta::EDITION),
                            original_year: Some(meta::ORIGINAL_YEAR),
                            original_year_circa: false,
                        },
                    }),
                    "Abbildung",
                    meta::OUTPUT_FILE,
                )
            };
            Some(Corpus {
                name: "kant0",
                book,
                reference_systems: vec![ReferenceSystemData {
                    slug: meta::EDITION_SYSTEM_SLUG.to_string(),
                    label: if translation {
                        meta::EDITION_SYSTEM_LABEL_EN.to_string()
                    } else {
                        meta::EDITION_SYSTEM_LABEL.to_string()
                    },
                    ref_type: "block".to_string(),
                    cite_priority: Some(meta::EDITION_CITE_PRIORITY),
                    cite_template: Some(meta::EDITION_CITE_TEMPLATE.to_string()),
                    inline_cite_template: None,
                    margin_prefix: Some("A ".to_string()),
                }],
                toc_reviewed: toc::flat_toc_entries(),
                toc_modernized: toc_mod::flat_toc_entries(),
                toc_en: None,
                filenames: filenames::all_filenames(),
                position_number: filenames::position_number,
                slugify: filenames::slugify,
                modernized_dir: meta::MODERNIZED_DIR.to_string(),
                reviewed_dir: meta::REVIEWED_DIR.to_string(),
                translated_dir: meta::TRANSLATED_DIR.to_string(),
                output_file: output_file.to_string(),
                figure_label,
                printed_figure_numbers: false,
                aa_system_slug: meta::EDITION_SYSTEM_SLUG,
                // No `{{ }}` system in this corpus; the empty slug fails
                // loudly at import if such a marker ever appears.
                edition_system_slug: "",
                edition_sort_arabic_fallback: false,
                marker_labels: ("A-edition", "(none)"),
                source_splitter_en: false,
                strong_colon_splits: false,
                paren_protected_splits: false,
                reference_protected_splits: false,
                enum_label_splits: false,
                greek_splitter: false,
                single_layer_source: false,
                marker_sort: MarkerSort::Page,
                section_remark_sort: false,
                remark_fences: false,
                node_source: None,
                translation_slugs: Some(common::kant0::toc_en_slugs::EN_SLUGS),
            })
        }
        "kant1" => {
            use common::kant1::{filenames, filenames_en, meta, toc, toc_en, toc_mod};
            let (book, figure_label, output_file) = if translation {
                (
                    book_data(BookSpec {
                        slug: meta::BOOK_SLUG_EN,
                        title: meta::BOOK_TITLE_EN,
                        author: meta::AUTHOR,
                        language: meta::LANGUAGE_EN,
                        source: meta::SOURCE_EN,
                        year: meta::YEAR_EN,
                        about: meta::ABOUT_EN,
                        licence: meta::LICENCE_EN,
                        imprint: Imprint {
                            publisher: Some(meta::PUBLISHER_EN),
                            place: None,
                            volume: None,
                            edition: None,
                            original_year: Some(meta::ORIGINAL_YEAR),
                            original_year_circa: false,
                        },
                    }),
                    "Figure",
                    meta::TRANSLATION_OUTPUT_FILE,
                )
            } else {
                (
                    book_data(BookSpec {
                        slug: meta::BOOK_SLUG,
                        title: meta::BOOK_TITLE,
                        author: meta::AUTHOR,
                        language: meta::LANGUAGE,
                        source: meta::SOURCE,
                        year: meta::YEAR,
                        about: meta::ABOUT,
                        licence: meta::LICENCE,
                        imprint: Imprint {
                            publisher: Some(meta::PUBLISHER),
                            place: Some(meta::PUBLICATION_PLACE),
                            volume: Some(meta::VOLUME),
                            edition: Some(meta::EDITION),
                            original_year: Some(meta::ORIGINAL_YEAR),
                            original_year_circa: false,
                        },
                    }),
                    "Abbildung",
                    meta::OUTPUT_FILE,
                )
            };
            Some(Corpus {
                name: "kant1",
                book,
                reference_systems: systems(
                    SystemSpec {
                        slug: meta::AA_SYSTEM_SLUG,
                        label: if translation {
                            meta::AA_SYSTEM_LABEL_EN
                        } else {
                            meta::AA_SYSTEM_LABEL
                        },
                        template: meta::AA_CITE_TEMPLATE,
                        priority: None,
                        margin_prefix: Some("AA "),
                    },
                    SystemSpec {
                        slug: meta::EDITION_SYSTEM_SLUG,
                        label: if translation {
                            meta::EDITION_SYSTEM_LABEL_EN
                        } else {
                            meta::EDITION_SYSTEM_LABEL
                        },
                        template: meta::EDITION_CITE_TEMPLATE,
                        priority: Some(0),
                        margin_prefix: Some("B "),
                    },
                ),
                toc_reviewed: toc::flat_toc_entries(),
                toc_modernized: toc_mod::flat_toc_entries(),
                toc_en: Some(EnToc {
                    entries: toc_en::flat_toc_entries_en(),
                    filenames: filenames_en::all_filenames_en(),
                }),
                filenames: filenames::all_filenames(),
                position_number: filenames::position_number,
                slugify: filenames::slugify,
                modernized_dir: meta::MODERNIZED_DIR.to_string(),
                reviewed_dir: meta::REVIEWED_DIR.to_string(),
                translated_dir: meta::TRANSLATED_DIR.to_string(),
                output_file: output_file.to_string(),
                figure_label,
                printed_figure_numbers: false,
                aa_system_slug: meta::AA_SYSTEM_SLUG,
                edition_system_slug: meta::EDITION_SYSTEM_SLUG,
                edition_sort_arabic_fallback: false,
                marker_labels: ("AA", "B-edition"),
                source_splitter_en: false,
                strong_colon_splits: false,
                paren_protected_splits: false,
                reference_protected_splits: false,
                enum_label_splits: false,
                greek_splitter: false,
                single_layer_source: false,
                marker_sort: MarkerSort::Page,
                section_remark_sort: false,
                remark_fences: false,
                node_source: None,
                translation_slugs: None,
            })
        }
        "kant2" => {
            use common::kant2::{filenames, meta, toc, toc_mod};
            let (book, figure_label, output_file) = if translation {
                (
                    book_data(BookSpec {
                        slug: meta::BOOK_SLUG_EN,
                        title: meta::BOOK_TITLE_EN,
                        author: meta::AUTHOR,
                        language: meta::LANGUAGE_EN,
                        source: meta::SOURCE_EN,
                        year: meta::YEAR_EN,
                        about: meta::ABOUT_EN,
                        licence: meta::LICENCE_EN,
                        imprint: Imprint {
                            publisher: Some(meta::PUBLISHER_EN),
                            place: None,
                            volume: None,
                            edition: None,
                            original_year: Some(meta::ORIGINAL_YEAR),
                            original_year_circa: false,
                        },
                    }),
                    "Figure",
                    meta::TRANSLATION_OUTPUT_FILE,
                )
            } else {
                (
                    book_data(BookSpec {
                        slug: meta::BOOK_SLUG,
                        title: meta::BOOK_TITLE,
                        author: meta::AUTHOR,
                        language: meta::LANGUAGE,
                        source: meta::SOURCE,
                        year: meta::YEAR,
                        about: meta::ABOUT,
                        licence: meta::LICENCE,
                        imprint: Imprint {
                            publisher: Some(meta::PUBLISHER),
                            place: Some(meta::PUBLICATION_PLACE),
                            volume: Some(meta::VOLUME),
                            edition: None,
                            original_year: Some(meta::ORIGINAL_YEAR),
                            original_year_circa: false,
                        },
                    }),
                    "Abbildung",
                    meta::OUTPUT_FILE,
                )
            };
            Some(Corpus {
                name: "kant2",
                book,
                reference_systems: systems(
                    SystemSpec {
                        slug: meta::AA_SYSTEM_SLUG,
                        label: if translation {
                            meta::AA_SYSTEM_LABEL_EN
                        } else {
                            meta::AA_SYSTEM_LABEL
                        },
                        template: meta::AA_CITE_TEMPLATE,
                        priority: Some(0),
                        margin_prefix: Some("AA "),
                    },
                    SystemSpec {
                        slug: meta::EDITION_SYSTEM_SLUG,
                        label: if translation {
                            meta::EDITION_SYSTEM_LABEL_EN
                        } else {
                            meta::EDITION_SYSTEM_LABEL
                        },
                        template: meta::EDITION_CITE_TEMPLATE,
                        priority: None,
                        margin_prefix: Some("A "),
                    },
                ),
                toc_reviewed: toc::flat_toc_entries(),
                toc_modernized: toc_mod::flat_toc_entries(),
                toc_en: None,
                filenames: filenames::all_filenames(),
                position_number: filenames::position_number,
                slugify: filenames::slugify,
                modernized_dir: meta::MODERNIZED_DIR.to_string(),
                reviewed_dir: meta::REVIEWED_DIR.to_string(),
                translated_dir: meta::TRANSLATED_DIR.to_string(),
                output_file: output_file.to_string(),
                figure_label,
                printed_figure_numbers: false,
                aa_system_slug: meta::AA_SYSTEM_SLUG,
                edition_system_slug: meta::EDITION_SYSTEM_SLUG,
                edition_sort_arabic_fallback: true,
                marker_labels: ("AA Bd. V", "1788"),
                source_splitter_en: false,
                strong_colon_splits: false,
                paren_protected_splits: false,
                reference_protected_splits: false,
                enum_label_splits: false,
                greek_splitter: false,
                single_layer_source: false,
                marker_sort: MarkerSort::Page,
                section_remark_sort: false,
                remark_fences: false,
                node_source: None,
                translation_slugs: None,
            })
        }
        "kant3" => {
            use common::kant3::{filenames, meta, toc, toc_mod};
            let (book, figure_label, output_file) = if translation {
                (
                    book_data(BookSpec {
                        slug: meta::BOOK_SLUG_EN,
                        title: meta::BOOK_TITLE_EN,
                        author: meta::AUTHOR,
                        language: meta::LANGUAGE_EN,
                        source: meta::SOURCE_EN,
                        year: meta::YEAR_EN,
                        about: meta::ABOUT_EN,
                        licence: meta::LICENCE_EN,
                        imprint: Imprint {
                            publisher: Some(meta::PUBLISHER_EN),
                            place: None,
                            volume: None,
                            edition: None,
                            original_year: Some(meta::ORIGINAL_YEAR),
                            original_year_circa: false,
                        },
                    }),
                    "Figure",
                    meta::TRANSLATION_OUTPUT_FILE,
                )
            } else {
                (
                    book_data(BookSpec {
                        slug: meta::BOOK_SLUG,
                        title: meta::BOOK_TITLE,
                        author: meta::AUTHOR,
                        language: meta::LANGUAGE,
                        source: meta::SOURCE,
                        year: meta::YEAR,
                        about: meta::ABOUT,
                        licence: meta::LICENCE,
                        imprint: Imprint {
                            publisher: Some(meta::PUBLISHER),
                            place: Some(meta::PUBLICATION_PLACE),
                            volume: Some(meta::VOLUME),
                            edition: None,
                            original_year: Some(meta::ORIGINAL_YEAR),
                            original_year_circa: false,
                        },
                    }),
                    "Abbildung",
                    meta::OUTPUT_FILE,
                )
            };
            Some(Corpus {
                name: "kant3",
                book,
                reference_systems: systems(
                    SystemSpec {
                        slug: meta::AA_SYSTEM_SLUG,
                        label: if translation {
                            meta::AA_SYSTEM_LABEL_EN
                        } else {
                            meta::AA_SYSTEM_LABEL
                        },
                        template: meta::AA_CITE_TEMPLATE,
                        priority: Some(0),
                        margin_prefix: Some("AA "),
                    },
                    SystemSpec {
                        slug: meta::EDITION_SYSTEM_SLUG,
                        label: if translation {
                            meta::EDITION_SYSTEM_LABEL_EN
                        } else {
                            meta::EDITION_SYSTEM_LABEL
                        },
                        template: meta::EDITION_CITE_TEMPLATE,
                        priority: None,
                        margin_prefix: Some("E "),
                    },
                ),
                toc_reviewed: toc::flat_toc_entries(),
                toc_modernized: toc_mod::flat_toc_entries(),
                toc_en: None,
                filenames: filenames::all_filenames(),
                position_number: filenames::position_number,
                slugify: filenames::slugify,
                modernized_dir: meta::MODERNIZED_DIR.to_string(),
                reviewed_dir: meta::REVIEWED_DIR.to_string(),
                translated_dir: meta::TRANSLATED_DIR.to_string(),
                output_file: output_file.to_string(),
                figure_label,
                printed_figure_numbers: false,
                aa_system_slug: meta::AA_SYSTEM_SLUG,
                edition_system_slug: meta::EDITION_SYSTEM_SLUG,
                edition_sort_arabic_fallback: true,
                marker_labels: ("AA Bd. V", "1790"),
                source_splitter_en: false,
                strong_colon_splits: false,
                paren_protected_splits: false,
                reference_protected_splits: false,
                enum_label_splits: false,
                greek_splitter: false,
                single_layer_source: false,
                marker_sort: MarkerSort::Page,
                section_remark_sort: false,
                remark_fences: false,
                node_source: None,
                translation_slugs: None,
            })
        }
        "kant4" => {
            use common::kant4::{filenames, meta, toc, toc_mod};
            let (book, figure_label, output_file) = if translation {
                (
                    book_data(BookSpec {
                        slug: meta::BOOK_SLUG_EN,
                        title: meta::BOOK_TITLE_EN,
                        author: meta::AUTHOR,
                        language: meta::LANGUAGE_EN,
                        source: meta::SOURCE_EN,
                        year: meta::YEAR_EN,
                        about: meta::ABOUT_EN,
                        licence: meta::LICENCE_EN,
                        imprint: Imprint {
                            publisher: Some(meta::PUBLISHER_EN),
                            place: None,
                            volume: None,
                            edition: None,
                            original_year: Some(meta::ORIGINAL_YEAR),
                            original_year_circa: false,
                        },
                    }),
                    "Figure",
                    meta::TRANSLATION_OUTPUT_FILE,
                )
            } else {
                (
                    book_data(BookSpec {
                        slug: meta::BOOK_SLUG,
                        title: meta::BOOK_TITLE,
                        author: meta::AUTHOR,
                        language: meta::LANGUAGE,
                        source: meta::SOURCE,
                        year: meta::YEAR,
                        about: meta::ABOUT,
                        licence: meta::LICENCE,
                        imprint: Imprint {
                            publisher: Some(meta::PUBLISHER),
                            place: Some(meta::PUBLICATION_PLACE),
                            volume: Some(meta::VOLUME),
                            edition: None,
                            original_year: Some(meta::ORIGINAL_YEAR),
                            original_year_circa: false,
                        },
                    }),
                    "Abbildung",
                    meta::OUTPUT_FILE,
                )
            };
            Some(Corpus {
                name: "kant4",
                book,
                reference_systems: vec![ReferenceSystemData {
                    slug: meta::AA_SYSTEM_SLUG.to_string(),
                    label: if translation {
                        meta::AA_SYSTEM_LABEL_EN.to_string()
                    } else {
                        meta::AA_SYSTEM_LABEL.to_string()
                    },
                    ref_type: "block".to_string(),
                    cite_priority: Some(meta::AA_CITE_PRIORITY),
                    cite_template: Some(meta::AA_CITE_TEMPLATE.to_string()),
                    inline_cite_template: None,
                    margin_prefix: Some("AA ".to_string()),
                }],
                toc_reviewed: toc::flat_toc_entries(),
                toc_modernized: toc_mod::flat_toc_entries(),
                toc_en: None,
                filenames: filenames::all_filenames(),
                position_number: filenames::position_number,
                slugify: filenames::slugify,
                modernized_dir: meta::MODERNIZED_DIR.to_string(),
                reviewed_dir: meta::REVIEWED_DIR.to_string(),
                translated_dir: meta::TRANSLATED_DIR.to_string(),
                output_file: output_file.to_string(),
                figure_label,
                printed_figure_numbers: false,
                aa_system_slug: meta::AA_SYSTEM_SLUG,
                // No `{{ }}` system in this corpus; the empty slug fails
                // loudly at import if such a marker ever appears.
                edition_system_slug: "",
                edition_sort_arabic_fallback: false,
                marker_labels: ("AA Bd. IV", "(none)"),
                source_splitter_en: false,
                strong_colon_splits: false,
                paren_protected_splits: false,
                reference_protected_splits: false,
                enum_label_splits: false,
                greek_splitter: false,
                single_layer_source: false,
                marker_sort: MarkerSort::Page,
                section_remark_sort: false,
                remark_fences: false,
                node_source: None,
                translation_slugs: None,
            })
        }
        "kant5" => {
            use common::kant5::{filenames, meta, toc, toc_mod};
            let (book, figure_label, output_file) = if translation {
                (
                    book_data(BookSpec {
                        slug: meta::BOOK_SLUG_EN,
                        title: meta::BOOK_TITLE_EN,
                        author: meta::AUTHOR,
                        language: meta::LANGUAGE_EN,
                        source: meta::SOURCE_EN,
                        year: meta::YEAR_EN,
                        about: meta::ABOUT_EN,
                        licence: meta::LICENCE_EN,
                        imprint: Imprint {
                            publisher: Some(meta::PUBLISHER_EN),
                            place: None,
                            volume: None,
                            edition: None,
                            original_year: Some(meta::ORIGINAL_YEAR),
                            original_year_circa: false,
                        },
                    }),
                    "Figure",
                    meta::TRANSLATION_OUTPUT_FILE,
                )
            } else {
                (
                    book_data(BookSpec {
                        slug: meta::BOOK_SLUG,
                        title: meta::BOOK_TITLE,
                        author: meta::AUTHOR,
                        language: meta::LANGUAGE,
                        source: meta::SOURCE,
                        year: meta::YEAR,
                        about: meta::ABOUT,
                        licence: meta::LICENCE,
                        imprint: Imprint {
                            publisher: Some(meta::PUBLISHER),
                            place: Some(meta::PUBLICATION_PLACE),
                            volume: Some(meta::VOLUME),
                            edition: None,
                            original_year: Some(meta::ORIGINAL_YEAR),
                            original_year_circa: false,
                        },
                    }),
                    "Abbildung",
                    meta::OUTPUT_FILE,
                )
            };
            Some(Corpus {
                name: "kant5",
                book,
                reference_systems: vec![ReferenceSystemData {
                    slug: meta::AA_SYSTEM_SLUG.to_string(),
                    label: if translation {
                        meta::AA_SYSTEM_LABEL_EN.to_string()
                    } else {
                        meta::AA_SYSTEM_LABEL.to_string()
                    },
                    ref_type: "block".to_string(),
                    cite_priority: Some(meta::AA_CITE_PRIORITY),
                    cite_template: Some(meta::AA_CITE_TEMPLATE.to_string()),
                    inline_cite_template: None,
                    margin_prefix: Some("AA ".to_string()),
                }],
                toc_reviewed: toc::flat_toc_entries(),
                toc_modernized: toc_mod::flat_toc_entries(),
                toc_en: None,
                filenames: filenames::all_filenames(),
                position_number: filenames::position_number,
                slugify: filenames::slugify,
                modernized_dir: meta::MODERNIZED_DIR.to_string(),
                reviewed_dir: meta::REVIEWED_DIR.to_string(),
                translated_dir: meta::TRANSLATED_DIR.to_string(),
                output_file: output_file.to_string(),
                figure_label,
                printed_figure_numbers: false,
                aa_system_slug: meta::AA_SYSTEM_SLUG,
                // No `{{ }}` system in this corpus; the empty slug fails
                // loudly at import if such a marker ever appears.
                edition_system_slug: "",
                edition_sort_arabic_fallback: false,
                marker_labels: ("AA Bd. VI", "(none)"),
                source_splitter_en: false,
                strong_colon_splits: false,
                paren_protected_splits: false,
                reference_protected_splits: false,
                enum_label_splits: false,
                greek_splitter: false,
                single_layer_source: false,
                marker_sort: MarkerSort::Page,
                section_remark_sort: false,
                remark_fences: false,
                node_source: None,
                translation_slugs: Some(common::kant5::toc_en_slugs::EN_SLUGS),
            })
        }
        "hegel1" => {
            use common::hegel1::{filenames, filenames_en, meta, toc, toc_en, toc_mod};
            let (book, figure_label, output_file) = if translation {
                (
                    book_data(BookSpec {
                        slug: meta::BOOK_SLUG_EN,
                        title: meta::BOOK_TITLE_EN,
                        author: meta::AUTHOR,
                        language: meta::LANGUAGE_EN,
                        source: meta::SOURCE_EN,
                        year: meta::YEAR_EN,
                        about: meta::ABOUT_EN,
                        licence: meta::LICENCE_EN,
                        imprint: Imprint {
                            publisher: Some(meta::PUBLISHER_EN),
                            place: None,
                            volume: None,
                            edition: None,
                            original_year: Some(meta::ORIGINAL_YEAR),
                            original_year_circa: false,
                        },
                    }),
                    "Figure",
                    meta::TRANSLATION_OUTPUT_FILE,
                )
            } else {
                (
                    book_data(BookSpec {
                        slug: meta::BOOK_SLUG,
                        title: meta::BOOK_TITLE,
                        author: meta::AUTHOR,
                        language: meta::LANGUAGE,
                        source: meta::SOURCE,
                        year: meta::YEAR,
                        about: meta::ABOUT,
                        licence: meta::LICENCE,
                        imprint: Imprint {
                            publisher: Some(meta::PUBLISHER),
                            place: None,
                            volume: None,
                            edition: None,
                            original_year: Some(meta::ORIGINAL_YEAR),
                            original_year_circa: false,
                        },
                    }),
                    "Abbildung",
                    meta::OUTPUT_FILE,
                )
            };
            Some(Corpus {
                name: "hegel1",
                book,
                // Two systems: the 1807 pages ({{{ }}}, displayable, non-
                // default) and the GW 9 pages ({{ }}, the scholarly citation
                // standard, hence the citation default).
                reference_systems: vec![
                    ReferenceSystemData {
                        slug: meta::PAGE_SYSTEM_SLUG.to_string(),
                        label: if translation {
                            meta::PAGE_SYSTEM_LABEL_EN.to_string()
                        } else {
                            meta::PAGE_SYSTEM_LABEL.to_string()
                        },
                        ref_type: meta::PAGE_SYSTEM_REF_TYPE.to_string(),
                        cite_priority: None,
                        cite_template: Some(meta::PAGE_CITE_TEMPLATE.to_string()),
                        inline_cite_template: Some(meta::PAGE_INLINE_CITE_TEMPLATE.to_string()),
                        margin_prefix: None,
                    },
                    ReferenceSystemData {
                        slug: meta::GW_SYSTEM_SLUG.to_string(),
                        label: if translation {
                            meta::GW_SYSTEM_LABEL_EN.to_string()
                        } else {
                            meta::GW_SYSTEM_LABEL.to_string()
                        },
                        ref_type: "inline".to_string(),
                        cite_priority: Some(meta::GW_CITE_PRIORITY),
                        cite_template: Some(meta::GW_CITE_TEMPLATE.to_string()),
                        inline_cite_template: Some(meta::GW_INLINE_CITE_TEMPLATE.to_string()),
                        margin_prefix: Some(meta::GW_MARGIN_PREFIX.to_string()),
                    },
                ],
                toc_reviewed: toc::flat_toc_entries(),
                toc_modernized: toc_mod::flat_toc_entries(),
                toc_en: Some(EnToc {
                    entries: toc_en::flat_toc_entries_en(),
                    filenames: filenames_en::all_filenames_en(),
                }),
                filenames: filenames::all_filenames(),
                position_number: filenames::position_number,
                slugify: filenames::slugify,
                modernized_dir: meta::MODERNIZED_DIR.to_string(),
                reviewed_dir: meta::REVIEWED_DIR.to_string(),
                translated_dir: meta::TRANSLATED_DIR.to_string(),
                output_file: output_file.to_string(),
                figure_label,
                printed_figure_numbers: false,
                aa_system_slug: meta::PAGE_SYSTEM_SLUG,
                edition_system_slug: meta::GW_SYSTEM_SLUG,
                // GW pages are Arabic throughout; without the fallback every
                // marker would land on sort 0 (the kant1 b_edition bug).
                edition_sort_arabic_fallback: true,
                marker_labels: ("1807", "GW"),
                source_splitter_en: false,
                strong_colon_splits: false,
                paren_protected_splits: false,
                reference_protected_splits: false,
                enum_label_splits: false,
                greek_splitter: false,
                single_layer_source: false,
                marker_sort: MarkerSort::Page,
                section_remark_sort: false,
                remark_fences: false,
                node_source: None,
                translation_slugs: None,
            })
        }
        "hegel2" => {
            use common::hegel2::{filenames, meta, toc, toc_mod};
            let (book, figure_label, output_file) = if translation {
                (
                    book_data(BookSpec {
                        slug: meta::BOOK_SLUG_EN,
                        title: meta::BOOK_TITLE_EN,
                        author: meta::AUTHOR,
                        language: meta::LANGUAGE_EN,
                        source: meta::SOURCE_EN,
                        year: meta::YEAR_EN,
                        about: meta::ABOUT_EN,
                        licence: meta::LICENCE_EN,
                        imprint: Imprint {
                            publisher: Some(meta::PUBLISHER_EN),
                            place: None,
                            volume: None,
                            edition: None,
                            original_year: Some(meta::ORIGINAL_YEAR),
                            original_year_circa: false,
                        },
                    }),
                    "Figure",
                    meta::TRANSLATION_OUTPUT_FILE,
                )
            } else {
                (
                    book_data(BookSpec {
                        slug: meta::BOOK_SLUG,
                        title: meta::BOOK_TITLE,
                        author: meta::AUTHOR,
                        language: meta::LANGUAGE,
                        source: meta::SOURCE,
                        year: meta::YEAR,
                        about: meta::ABOUT,
                        licence: meta::LICENCE,
                        imprint: Imprint {
                            publisher: Some(meta::PUBLISHER),
                            place: None,
                            volume: None,
                            edition: None,
                            original_year: Some(meta::ORIGINAL_YEAR),
                            original_year_circa: false,
                        },
                    }),
                    "Abbildung",
                    meta::OUTPUT_FILE,
                )
            };
            Some(Corpus {
                name: "hegel2",
                book,
                // One system: GW volume.page ("21.68"), the scholarly
                // citation standard and therefore the citation default.
                reference_systems: vec![ReferenceSystemData {
                    slug: meta::GW_SYSTEM_SLUG.to_string(),
                    label: if translation {
                        meta::GW_SYSTEM_LABEL_EN.to_string()
                    } else {
                        meta::GW_SYSTEM_LABEL.to_string()
                    },
                    ref_type: meta::GW_SYSTEM_REF_TYPE.to_string(),
                    cite_priority: Some(meta::GW_CITE_PRIORITY),
                    cite_template: Some(meta::GW_CITE_TEMPLATE.to_string()),
                    inline_cite_template: Some(meta::GW_INLINE_CITE_TEMPLATE.to_string()),
                    margin_prefix: None,
                }],
                toc_reviewed: toc::flat_toc_entries(),
                toc_modernized: toc_mod::flat_toc_entries(),
                // kant3-style: shared German filenames, the translated
                // files' front-matter labels are the English authority
                // (curated table: assets/hegel2/curated/translate_labels_en.tsv).
                toc_en: None,
                filenames: filenames::all_filenames(),
                position_number: filenames::position_number,
                slugify: filenames::slugify,
                modernized_dir: meta::MODERNIZED_DIR.to_string(),
                reviewed_dir: meta::REVIEWED_DIR.to_string(),
                translated_dir: meta::TRANSLATED_DIR.to_string(),
                output_file: output_file.to_string(),
                figure_label,
                printed_figure_numbers: false,
                aa_system_slug: meta::GW_SYSTEM_SLUG,
                // No `{{ }}` system in this corpus; the empty slug fails
                // loudly at import if such a marker ever appears.
                edition_system_slug: "",
                edition_sort_arabic_fallback: false,
                marker_labels: ("GW", "(none)"),
                source_splitter_en: false,
                strong_colon_splits: false,
                paren_protected_splits: true,
                reference_protected_splits: false,
                enum_label_splits: false,
                greek_splitter: false,
                single_layer_source: false,
                marker_sort: MarkerSort::Page,
                section_remark_sort: false,
                remark_fences: false,
                node_source: None,
                translation_slugs: Some(common::hegel2::toc_en_slugs::EN_SLUGS),
            })
        }
        "hegel3" => {
            use common::hegel3::{filenames, meta, toc, toc_mod};
            let (book, figure_label, output_file) = if translation {
                (
                    book_data(BookSpec {
                        slug: meta::BOOK_SLUG_EN,
                        title: meta::BOOK_TITLE_EN,
                        author: meta::AUTHOR,
                        language: meta::LANGUAGE_EN,
                        source: meta::SOURCE_EN,
                        year: meta::YEAR_EN,
                        about: meta::ABOUT_EN,
                        licence: meta::LICENCE_EN,
                        imprint: Imprint {
                            publisher: Some(meta::PUBLISHER_EN),
                            place: None,
                            volume: None,
                            edition: None,
                            original_year: Some(meta::ORIGINAL_YEAR),
                            original_year_circa: false,
                        },
                    }),
                    "Figure",
                    meta::TRANSLATION_OUTPUT_FILE,
                )
            } else {
                (
                    book_data(BookSpec {
                        slug: meta::BOOK_SLUG,
                        title: meta::BOOK_TITLE,
                        author: meta::AUTHOR,
                        language: meta::LANGUAGE,
                        source: meta::SOURCE,
                        year: meta::YEAR,
                        about: meta::ABOUT,
                        licence: meta::LICENCE,
                        imprint: Imprint {
                            publisher: Some(meta::PUBLISHER),
                            place: None,
                            volume: None,
                            edition: None,
                            original_year: Some(meta::ORIGINAL_YEAR),
                            original_year_circa: false,
                        },
                    }),
                    "Abbildung",
                    meta::OUTPUT_FILE,
                )
            };
            Some(Corpus {
                name: "hegel3",
                book,
                // One system: the 1812 first edition's own pages (Roman
                // front matter, Arabic body), the citation default.
                reference_systems: vec![ReferenceSystemData {
                    slug: meta::PAGE_SYSTEM_SLUG.to_string(),
                    label: if translation {
                        meta::PAGE_SYSTEM_LABEL_EN
                    } else {
                        meta::PAGE_SYSTEM_LABEL
                    }
                    .to_string(),
                    ref_type: meta::PAGE_SYSTEM_REF_TYPE.to_string(),
                    cite_priority: Some(meta::PAGE_CITE_PRIORITY),
                    cite_template: Some(meta::PAGE_CITE_TEMPLATE.to_string()),
                    inline_cite_template: Some(meta::PAGE_INLINE_CITE_TEMPLATE.to_string()),
                    margin_prefix: None,
                }],
                toc_reviewed: toc::flat_toc_entries(),
                toc_modernized: toc_mod::flat_toc_entries(),
                // kant3-style: shared German filenames, the translated
                // files' front-matter labels are the English authority
                // (curated table: assets/hegel3/curated/translate_labels_en.tsv).
                toc_en: None,
                filenames: filenames::all_filenames(),
                position_number: filenames::position_number,
                slugify: filenames::slugify,
                modernized_dir: meta::MODERNIZED_DIR.to_string(),
                reviewed_dir: meta::REVIEWED_DIR.to_string(),
                translated_dir: meta::TRANSLATED_DIR.to_string(),
                output_file: output_file.to_string(),
                figure_label,
                printed_figure_numbers: false,
                aa_system_slug: meta::PAGE_SYSTEM_SLUG,
                // No `{{ }}` system in this corpus; the empty slug fails
                // loudly at import if such a marker ever appears.
                edition_system_slug: "",
                edition_sort_arabic_fallback: false,
                marker_labels: ("1812", "(none)"),
                source_splitter_en: false,
                strong_colon_splits: false,
                paren_protected_splits: true,
                reference_protected_splits: false,
                enum_label_splits: false,
                greek_splitter: false,
                single_layer_source: false,
                marker_sort: MarkerSort::Page,
                section_remark_sort: false,
                remark_fences: false,
                node_source: None,
                translation_slugs: Some(common::hegel3::toc_en_slugs::EN_SLUGS),
            })
        }
        "hobbes1" => {
            use common::hobbes1::{filenames, meta, toc, toc_mod};
            if translation {
                panic!("hobbes1 is a single-edition English corpus — no --translation build");
            }
            Some(Corpus {
                name: "hobbes1",
                book: book_data(BookSpec {
                    slug: meta::BOOK_SLUG,
                    title: meta::BOOK_TITLE,
                    author: meta::AUTHOR,
                    language: meta::LANGUAGE,
                    source: meta::SOURCE,
                    year: meta::YEAR,
                    about: meta::ABOUT,
                    licence: meta::LICENCE,
                    imprint: Imprint {
                        publisher: Some(meta::PUBLISHER),
                        place: Some(meta::PUBLICATION_PLACE),
                        volume: None,
                        edition: None,
                        original_year: None,
                        original_year_circa: false,
                    },
                }),
                // One system: the printed 1651 folio numbers, the scholarly
                // citation standard for the Head edition.
                reference_systems: vec![ReferenceSystemData {
                    slug: meta::PAGE_SYSTEM_SLUG.to_string(),
                    label: meta::PAGE_SYSTEM_LABEL.to_string(),
                    ref_type: meta::PAGE_SYSTEM_REF_TYPE.to_string(),
                    cite_priority: Some(meta::PAGE_CITE_PRIORITY),
                    cite_template: Some(meta::PAGE_CITE_TEMPLATE.to_string()),
                    inline_cite_template: Some(meta::PAGE_INLINE_CITE_TEMPLATE.to_string()),
                    margin_prefix: None,
                }],
                toc_reviewed: toc::flat_toc_entries(),
                toc_modernized: toc_mod::flat_toc_entries(),
                toc_en: None,
                filenames: filenames::all_filenames(),
                position_number: filenames::position_number,
                slugify: filenames::slugify,
                modernized_dir: meta::MODERNIZED_DIR.to_string(),
                reviewed_dir: meta::REVIEWED_DIR.to_string(),
                translated_dir: String::new(),
                output_file: meta::OUTPUT_FILE.to_string(),
                figure_label: "Figure",
                printed_figure_numbers: false,
                aa_system_slug: meta::PAGE_SYSTEM_SLUG,
                // No `{{ }}` system in this corpus; the empty slug fails
                // loudly at import if such a marker ever appears.
                edition_system_slug: "",
                edition_sort_arabic_fallback: false,
                marker_labels: ("1651", "(none)"),
                source_splitter_en: true,
                strong_colon_splits: true,
                paren_protected_splits: false,
                reference_protected_splits: false,
                enum_label_splits: false,
                greek_splitter: false,
                single_layer_source: false,
                marker_sort: MarkerSort::Page,
                section_remark_sort: false,
                remark_fences: false,
                node_source: None,
                translation_slugs: None,
            })
        }
        "darwin1" => {
            use common::darwin1::{filenames, meta, toc};
            let toc_entries = toc::flat_toc_entries();
            Some(Corpus {
                name: "darwin1",
                book: book_data(BookSpec {
                    slug: meta::BOOK_SLUG,
                    title: meta::BOOK_TITLE,
                    author: meta::AUTHOR,
                    language: meta::LANGUAGE,
                    source: meta::SOURCE,
                    year: meta::YEAR,
                    about: meta::ABOUT,
                    licence: meta::LICENCE,
                    imprint: Imprint {
                        publisher: Some(meta::PUBLISHER),
                        place: Some(meta::PUBLICATION_PLACE),
                        volume: None,
                        edition: None,
                        original_year: None,
                        original_year_circa: false,
                    },
                }),
                reference_systems: vec![ReferenceSystemData {
                    slug: meta::PAGE_SYSTEM_SLUG.to_string(),
                    label: meta::PAGE_SYSTEM_LABEL.to_string(),
                    ref_type: meta::PAGE_SYSTEM_REF_TYPE.to_string(),
                    cite_priority: Some(meta::PAGE_CITE_PRIORITY),
                    cite_template: Some(meta::PAGE_CITE_TEMPLATE.to_string()),
                    inline_cite_template: Some(meta::PAGE_INLINE_CITE_TEMPLATE.to_string()),
                    margin_prefix: None,
                }],
                // Single mode has one curated layer, so both TOCs are the same
                // table and `reviewed_dir` is never read.
                toc_reviewed: toc_entries.clone(),
                toc_modernized: toc_entries,
                toc_en: None,
                filenames: filenames::all_filenames(),
                position_number: filenames::position_number,
                slugify: filenames::slugify,
                modernized_dir: meta::CURATED_DIR.to_string(),
                reviewed_dir: String::new(),
                translated_dir: String::new(),
                output_file: meta::OUTPUT_FILE.to_string(),
                figure_label: "Figure",
                printed_figure_numbers: false,
                aa_system_slug: meta::PAGE_SYSTEM_SLUG,
                // No `{{ }}` system in this corpus; the empty slug fails
                // loudly at import if such a marker ever appears.
                edition_system_slug: "",
                edition_sort_arabic_fallback: false,
                marker_labels: ("1859", "(none)"),
                source_splitter_en: true,
                strong_colon_splits: false,
                paren_protected_splits: false,
                reference_protected_splits: false,
                enum_label_splits: false,
                greek_splitter: false,
                single_layer_source: false,
                marker_sort: MarkerSort::Page,
                section_remark_sort: false,
                remark_fences: false,
                node_source: None,
                translation_slugs: None,
            })
        }
        "darwin2" => {
            use common::darwin2::{filenames, meta, toc};
            let toc_entries = toc::flat_toc_entries();
            Some(Corpus {
                name: "darwin2",
                book: book_data(BookSpec {
                    slug: meta::BOOK_SLUG,
                    title: meta::BOOK_TITLE,
                    author: meta::AUTHOR,
                    language: meta::LANGUAGE,
                    source: meta::SOURCE,
                    year: meta::YEAR,
                    about: meta::ABOUT,
                    licence: meta::LICENCE,
                    imprint: Imprint {
                        publisher: Some(meta::PUBLISHER),
                        place: Some(meta::PUBLICATION_PLACE),
                        volume: None,
                        edition: Some(meta::EDITION),
                        original_year: Some(meta::ORIGINAL_YEAR),
                        original_year_circa: false,
                    },
                }),
                reference_systems: vec![ReferenceSystemData {
                    slug: meta::PAGE_SYSTEM_SLUG.to_string(),
                    label: meta::PAGE_SYSTEM_LABEL.to_string(),
                    ref_type: meta::PAGE_SYSTEM_REF_TYPE.to_string(),
                    cite_priority: Some(meta::PAGE_CITE_PRIORITY),
                    cite_template: Some(meta::PAGE_CITE_TEMPLATE.to_string()),
                    inline_cite_template: Some(meta::PAGE_INLINE_CITE_TEMPLATE.to_string()),
                    margin_prefix: None,
                }],
                // Single mode has one curated layer, so both TOCs are the same
                // table and `reviewed_dir` is never read.
                toc_reviewed: toc_entries.clone(),
                toc_modernized: toc_entries,
                toc_en: None,
                filenames: filenames::all_filenames(),
                position_number: filenames::position_number,
                slugify: filenames::slugify,
                modernized_dir: meta::CURATED_DIR.to_string(),
                reviewed_dir: String::new(),
                translated_dir: String::new(),
                output_file: meta::OUTPUT_FILE.to_string(),
                // Figures carry their printed "Fig. N." labels; only the two
                // uncaptioned data tables take this catalogue label.
                figure_label: "Table",
                printed_figure_numbers: true,
                aa_system_slug: meta::PAGE_SYSTEM_SLUG,
                // No `{{ }}` system in this corpus; the empty slug fails
                // loudly at import if such a marker ever appears.
                edition_system_slug: "",
                edition_sort_arabic_fallback: false,
                marker_labels: ("1875", "(none)"),
                source_splitter_en: true,
                strong_colon_splits: false,
                paren_protected_splits: false,
                reference_protected_splits: false,
                enum_label_splits: false,
                greek_splitter: false,
                single_layer_source: false,
                marker_sort: MarkerSort::Page,
                section_remark_sort: false,
                remark_fences: false,
                node_source: None,
                translation_slugs: None,
            })
        }
        "darwin3" => {
            use common::darwin3::{filenames, meta, toc};
            let toc_entries = toc::flat_toc_entries();
            Some(Corpus {
                name: "darwin3",
                book: book_data(BookSpec {
                    slug: meta::BOOK_SLUG,
                    title: meta::BOOK_TITLE,
                    author: meta::AUTHOR,
                    language: meta::LANGUAGE,
                    source: meta::SOURCE,
                    year: meta::YEAR,
                    about: meta::ABOUT,
                    licence: meta::LICENCE,
                    imprint: Imprint {
                        publisher: Some(meta::PUBLISHER),
                        place: Some(meta::PUBLICATION_PLACE),
                        volume: None,
                        edition: Some(meta::EDITION),
                        original_year: Some(meta::ORIGINAL_YEAR),
                        original_year_circa: false,
                    },
                }),
                reference_systems: vec![ReferenceSystemData {
                    slug: meta::PAGE_SYSTEM_SLUG.to_string(),
                    label: meta::PAGE_SYSTEM_LABEL.to_string(),
                    ref_type: meta::PAGE_SYSTEM_REF_TYPE.to_string(),
                    cite_priority: Some(meta::PAGE_CITE_PRIORITY),
                    cite_template: Some(meta::PAGE_CITE_TEMPLATE.to_string()),
                    inline_cite_template: Some(meta::PAGE_INLINE_CITE_TEMPLATE.to_string()),
                    margin_prefix: None,
                }],
                // Single mode has one curated layer, so both TOCs are the same
                // table and `reviewed_dir` is never read.
                toc_reviewed: toc_entries.clone(),
                toc_modernized: toc_entries,
                toc_en: None,
                filenames: filenames::all_filenames(),
                position_number: filenames::position_number,
                slugify: filenames::slugify,
                modernized_dir: meta::CURATED_DIR.to_string(),
                reviewed_dir: String::new(),
                translated_dir: String::new(),
                output_file: meta::OUTPUT_FILE.to_string(),
                figure_label: "Figure",
                printed_figure_numbers: false,
                aa_system_slug: meta::PAGE_SYSTEM_SLUG,
                // No `{{ }}` system in this corpus; the empty slug fails
                // loudly at import if such a marker ever appears.
                edition_system_slug: "",
                edition_sort_arabic_fallback: false,
                marker_labels: ("1860", "(none)"),
                source_splitter_en: true,
                strong_colon_splits: false,
                paren_protected_splits: false,
                reference_protected_splits: false,
                enum_label_splits: false,
                greek_splitter: false,
                single_layer_source: false,
                marker_sort: MarkerSort::Page,
                section_remark_sort: false,
                remark_fences: false,
                node_source: None,
                translation_slugs: None,
            })
        }
        "darwin4" => {
            use common::darwin4::{filenames, meta, toc};
            let toc_entries = toc::flat_toc_entries();
            Some(Corpus {
                name: "darwin4",
                book: book_data(BookSpec {
                    slug: meta::BOOK_SLUG,
                    title: meta::BOOK_TITLE,
                    author: meta::AUTHOR,
                    language: meta::LANGUAGE,
                    source: meta::SOURCE,
                    year: meta::YEAR,
                    about: meta::ABOUT,
                    licence: meta::LICENCE,
                    imprint: Imprint {
                        publisher: Some(meta::PUBLISHER),
                        place: Some(meta::PUBLICATION_PLACE),
                        volume: None,
                        edition: None,
                        original_year: Some(meta::ORIGINAL_YEAR),
                        original_year_circa: false,
                    },
                }),
                reference_systems: vec![ReferenceSystemData {
                    slug: meta::PAGE_SYSTEM_SLUG.to_string(),
                    label: meta::PAGE_SYSTEM_LABEL.to_string(),
                    ref_type: meta::PAGE_SYSTEM_REF_TYPE.to_string(),
                    cite_priority: Some(meta::PAGE_CITE_PRIORITY),
                    cite_template: Some(meta::PAGE_CITE_TEMPLATE.to_string()),
                    inline_cite_template: Some(meta::PAGE_INLINE_CITE_TEMPLATE.to_string()),
                    margin_prefix: None,
                }],
                // Single mode has one curated layer, so both TOCs are the same
                // table and `reviewed_dir` is never read.
                toc_reviewed: toc_entries.clone(),
                toc_modernized: toc_entries,
                toc_en: None,
                filenames: filenames::all_filenames(),
                position_number: filenames::position_number,
                slugify: filenames::slugify,
                modernized_dir: meta::CURATED_DIR.to_string(),
                reviewed_dir: String::new(),
                translated_dir: String::new(),
                output_file: meta::OUTPUT_FILE.to_string(),
                figure_label: "Figure",
                printed_figure_numbers: false,
                aa_system_slug: meta::PAGE_SYSTEM_SLUG,
                // No `{{ }}` system in this corpus; the empty slug fails
                // loudly at import if such a marker ever appears.
                edition_system_slug: "",
                edition_sort_arabic_fallback: false,
                marker_labels: ("1909", "(none)"),
                source_splitter_en: true,
                strong_colon_splits: false,
                paren_protected_splits: false,
                reference_protected_splits: false,
                enum_label_splits: false,
                greek_splitter: false,
                single_layer_source: false,
                marker_sort: MarkerSort::Page,
                section_remark_sort: false,
                remark_fences: false,
                node_source: None,
                translation_slugs: None,
            })
        }
        "peirce1" => {
            use common::peirce1::{filenames, meta, toc};
            let toc_entries = toc::flat_toc_entries();
            Some(Corpus {
                name: "peirce1",
                book: book_data(BookSpec {
                    slug: meta::BOOK_SLUG,
                    title: meta::BOOK_TITLE,
                    author: meta::AUTHOR,
                    language: meta::LANGUAGE,
                    source: meta::SOURCE,
                    year: meta::YEAR,
                    about: meta::ABOUT,
                    licence: meta::LICENCE,
                    // A selection spanning five periodicals has no single
                    // imprint; each paper's is carried by its page markers.
                    // The identity year is the earliest paper's (the span
                    // "1867–1908" cannot parse as a year, and would surface
                    // as "Undated" in the library); the About panel carries
                    // the full range.
                    imprint: Imprint {
                        publisher: Some(meta::PUBLISHER),
                        place: None,
                        volume: None,
                        edition: None,
                        original_year: Some(1867),
                        original_year_circa: false,
                    },
                }),
                // One system: the original printing's venue-qualified
                // volume:page, the citation standard for the journal papers.
                reference_systems: vec![ReferenceSystemData {
                    slug: meta::PAGE_SYSTEM_SLUG.to_string(),
                    label: meta::PAGE_SYSTEM_LABEL.to_string(),
                    ref_type: meta::PAGE_SYSTEM_REF_TYPE.to_string(),
                    cite_priority: Some(meta::PAGE_CITE_PRIORITY),
                    cite_template: Some(meta::PAGE_CITE_TEMPLATE.to_string()),
                    inline_cite_template: Some(meta::PAGE_INLINE_CITE_TEMPLATE.to_string()),
                    margin_prefix: None,
                }],
                // Single mode has one curated layer, so both TOCs are the same
                // table and `reviewed_dir` is never read.
                toc_reviewed: toc_entries.clone(),
                toc_modernized: toc_entries,
                toc_en: None,
                filenames: filenames::all_filenames(),
                position_number: filenames::position_number,
                slugify: filenames::slugify,
                modernized_dir: meta::CURATED_DIR.to_string(),
                reviewed_dir: String::new(),
                translated_dir: String::new(),
                output_file: meta::OUTPUT_FILE.to_string(),
                figure_label: "Figure",
                printed_figure_numbers: false,
                aa_system_slug: meta::PAGE_SYSTEM_SLUG,
                // No `{{ }}` system in this corpus; the empty slug fails
                // loudly at import if such a marker ever appears.
                edition_system_slug: "",
                edition_sort_arabic_fallback: false,
                marker_labels: ("orig-pub", "(none)"),
                source_splitter_en: true,
                // Peirce is late-19th-century American prose, not Early
                // Modern: colons point, they do not end sentences.
                strong_colon_splits: false,
                paren_protected_splits: false,
                reference_protected_splits: false,
                enum_label_splits: true,
                greek_splitter: false,
                single_layer_source: false,
                marker_sort: MarkerSort::Page,
                section_remark_sort: false,
                remark_fences: false,
                node_source: Some(peirce1_node_source),
                translation_slugs: None,
            })
        }
        "aristotle1" => {
            use common::aristotle1::{filenames, meta, toc};
            let toc_entries = toc::flat_toc_entries();
            Some(Corpus {
                name: "aristotle1",
                book: book_data(if translation {
                    BookSpec {
                        slug: meta::BOOK_SLUG_EN,
                        title: meta::BOOK_TITLE_EN,
                        author: meta::AUTHOR,
                        language: meta::LANGUAGE_EN,
                        source: meta::SOURCE_EN,
                        year: meta::YEAR_EN,
                        about: meta::ABOUT_EN,
                        licence: meta::LICENCE_EN,
                        imprint: Imprint {
                            publisher: Some(meta::PUBLISHER_EN),
                            place: None,
                            volume: None,
                            edition: None,
                            original_year: Some(meta::ORIGINAL_YEAR),
                            original_year_circa: meta::ORIGINAL_YEAR_CIRCA,
                        },
                    }
                } else {
                    BookSpec {
                        slug: meta::BOOK_SLUG,
                        title: meta::BOOK_TITLE,
                        author: meta::AUTHOR,
                        language: meta::LANGUAGE,
                        source: meta::SOURCE,
                        year: meta::YEAR,
                        about: meta::ABOUT,
                        licence: meta::LICENCE,
                        imprint: Imprint {
                            publisher: Some(meta::PUBLISHER),
                            place: Some(meta::PUBLICATION_PLACE),
                            volume: None,
                            edition: None,
                            original_year: Some(meta::ORIGINAL_YEAR),
                            original_year_circa: meta::ORIGINAL_YEAR_CIRCA,
                        },
                    }
                }),
                reference_systems: vec![ReferenceSystemData {
                    slug: meta::LINE_SYSTEM_SLUG.to_string(),
                    label: meta::LINE_SYSTEM_LABEL.to_string(),
                    ref_type: meta::LINE_SYSTEM_REF_TYPE.to_string(),
                    cite_priority: Some(meta::LINE_CITE_PRIORITY),
                    cite_template: Some(meta::LINE_CITE_TEMPLATE.to_string()),
                    inline_cite_template: None,
                    margin_prefix: None,
                }],
                toc_reviewed: toc_entries.clone(),
                toc_modernized: toc_entries,
                toc_en: None,
                filenames: filenames::all_filenames(),
                position_number: filenames::position_number,
                slugify: filenames::slugify,
                modernized_dir: meta::MODERNIZED_DIR.to_string(),
                reviewed_dir: String::new(),
                translated_dir: meta::TRANSLATED_DIR.to_string(),
                output_file: if translation {
                    meta::TRANSLATION_OUTPUT_FILE.to_string()
                } else {
                    meta::OUTPUT_FILE.to_string()
                },
                figure_label: "Figure",
                printed_figure_numbers: false,
                aa_system_slug: meta::LINE_SYSTEM_SLUG,
                edition_system_slug: "",
                edition_sort_arabic_fallback: false,
                marker_labels: ("Bekker", "(none)"),
                source_splitter_en: true,
                strong_colon_splits: false,
                paren_protected_splits: false,
                reference_protected_splits: false,
                enum_label_splits: false,
                greek_splitter: true,
                single_layer_source: true,
                marker_sort: MarkerSort::BekkerLine,
                section_remark_sort: false,
                remark_fences: false,
                node_source: None,
                translation_slugs: None,
            })
        }
        "plato1" => {
            use common::plato1::{filenames, meta, toc};
            let toc_entries = toc::flat_toc_entries();
            Some(Corpus {
                name: "plato1",
                book: book_data(if translation {
                    BookSpec {
                        slug: meta::BOOK_SLUG_EN,
                        title: meta::BOOK_TITLE_EN,
                        author: meta::AUTHOR,
                        language: meta::LANGUAGE_EN,
                        source: meta::SOURCE_EN,
                        year: meta::YEAR_EN,
                        about: meta::ABOUT_EN,
                        licence: meta::LICENCE_EN,
                        imprint: Imprint {
                            publisher: Some(meta::PUBLISHER_EN),
                            place: None,
                            volume: None,
                            edition: None,
                            original_year: Some(meta::ORIGINAL_YEAR),
                            original_year_circa: meta::ORIGINAL_YEAR_CIRCA,
                        },
                    }
                } else {
                    BookSpec {
                        slug: meta::BOOK_SLUG,
                        title: meta::BOOK_TITLE,
                        author: meta::AUTHOR,
                        language: meta::LANGUAGE,
                        source: meta::SOURCE,
                        year: meta::YEAR,
                        about: meta::ABOUT,
                        licence: meta::LICENCE,
                        imprint: Imprint {
                            publisher: Some(meta::PUBLISHER),
                            place: Some(meta::PUBLICATION_PLACE),
                            volume: Some(meta::VOLUME),
                            edition: None,
                            original_year: Some(meta::ORIGINAL_YEAR),
                            original_year_circa: meta::ORIGINAL_YEAR_CIRCA,
                        },
                    }
                }),
                // One system: Stephanus page+section (`327a`), the citation
                // standard for Plato. The book title supplies the work, so the
                // template is the bare reference.
                reference_systems: vec![ReferenceSystemData {
                    slug: meta::PAGE_SYSTEM_SLUG.to_string(),
                    label: meta::PAGE_SYSTEM_LABEL.to_string(),
                    ref_type: meta::PAGE_SYSTEM_REF_TYPE.to_string(),
                    cite_priority: Some(meta::PAGE_CITE_PRIORITY),
                    cite_template: Some(meta::PAGE_CITE_TEMPLATE.to_string()),
                    inline_cite_template: None,
                    margin_prefix: None,
                }],
                // Single-layer source: both TOCs are the same table and
                // `reviewed_dir` is never read.
                toc_reviewed: toc_entries.clone(),
                toc_modernized: toc_entries,
                toc_en: None,
                filenames: filenames::all_filenames(),
                position_number: filenames::position_number,
                slugify: filenames::slugify,
                modernized_dir: meta::MODERNIZED_DIR.to_string(),
                reviewed_dir: String::new(),
                translated_dir: meta::TRANSLATED_DIR.to_string(),
                output_file: if translation {
                    meta::TRANSLATION_OUTPUT_FILE.to_string()
                } else {
                    meta::OUTPUT_FILE.to_string()
                },
                figure_label: "Figure",
                printed_figure_numbers: false,
                aa_system_slug: meta::PAGE_SYSTEM_SLUG,
                // No `{{ }}` system in this corpus; the empty slug fails
                // loudly at import if such a marker ever appears.
                edition_system_slug: "",
                edition_sort_arabic_fallback: false,
                marker_labels: ("Stephanus", "(none)"),
                // Division headings are English editorial titles in BOTH
                // editions, so headings always split with the English
                // splitter; the Greek splitter applies to the body of the
                // source edition only.
                source_splitter_en: true,
                strong_colon_splits: false,
                paren_protected_splits: false,
                reference_protected_splits: false,
                enum_label_splits: false,
                greek_splitter: true,
                single_layer_source: true,
                marker_sort: MarkerSort::Subpage,
                section_remark_sort: false,
                remark_fences: false,
                node_source: None,
                translation_slugs: None,
            })
        }
        "hegel4" => {
            use common::hegel4::{filenames, meta, toc, toc_mod};
            let (mut book, output_file) = if translation {
                (
                    book_data(BookSpec {
                        slug: meta::BOOK_SLUG_EN,
                        title: meta::BOOK_TITLE_EN,
                        author: meta::AUTHOR,
                        language: meta::LANGUAGE_EN,
                        source: meta::SOURCE_EN,
                        year: meta::YEAR_EN,
                        about: meta::ABOUT_EN,
                        licence: meta::LICENCE_EN,
                        imprint: Imprint {
                            publisher: Some(meta::PUBLISHER_EN),
                            place: None,
                            volume: None,
                            edition: None,
                            original_year: Some(meta::ORIGINAL_YEAR),
                            original_year_circa: false,
                        },
                    }),
                    meta::TRANSLATION_OUTPUT_FILE,
                )
            } else {
                (
                    book_data(BookSpec {
                        slug: meta::BOOK_SLUG,
                        title: meta::BOOK_TITLE,
                        author: meta::AUTHOR,
                        language: meta::LANGUAGE,
                        source: meta::SOURCE,
                        year: meta::YEAR,
                        about: meta::ABOUT,
                        licence: meta::LICENCE,
                        imprint: Imprint {
                            publisher: Some(meta::PUBLISHER),
                            place: None,
                            volume: None,
                            edition: None,
                            original_year: Some(meta::ORIGINAL_YEAR),
                            original_year_circa: false,
                        },
                    }),
                    meta::OUTPUT_FILE,
                )
            };
            book.short_title = Some(
                if translation {
                    meta::BOOK_SHORT_TITLE_EN
                } else {
                    meta::BOOK_SHORT_TITLE
                }
                .to_string(),
            );
            Some(Corpus {
                name: "hegel4",
                book,
                reference_systems: vec![
                    ReferenceSystemData {
                        slug: meta::GW_SYSTEM_SLUG.to_string(),
                        label: if translation {
                            meta::GW_SYSTEM_LABEL_EN.to_string()
                        } else {
                            meta::GW_SYSTEM_LABEL.to_string()
                        },
                        ref_type: meta::GW_SYSTEM_REF_TYPE.to_string(),
                        cite_priority: Some(meta::GW_CITE_PRIORITY),
                        cite_template: Some(meta::GW_CITE_TEMPLATE.to_string()),
                        inline_cite_template: None,
                        margin_prefix: None,
                    },
                    ReferenceSystemData {
                        slug: meta::PARAGRAPH_SYSTEM_SLUG.to_string(),
                        label: if translation {
                            meta::PARAGRAPH_SYSTEM_LABEL_EN.to_string()
                        } else {
                            meta::PARAGRAPH_SYSTEM_LABEL.to_string()
                        },
                        ref_type: meta::PARAGRAPH_SYSTEM_REF_TYPE.to_string(),
                        cite_priority: Some(meta::PARAGRAPH_CITE_PRIORITY),
                        cite_template: Some(meta::PARAGRAPH_CITE_TEMPLATE.to_string()),
                        inline_cite_template: None,
                        margin_prefix: Some(meta::PARAGRAPH_MARGIN_PREFIX.to_string()),
                    },
                ],
                toc_reviewed: toc::flat_toc_entries(),
                toc_modernized: toc_mod::flat_toc_entries(),
                toc_en: None,
                filenames: filenames::all_filenames(),
                position_number: filenames::position_number,
                slugify: filenames::slugify,
                modernized_dir: meta::MODERNIZED_DIR.to_string(),
                reviewed_dir: meta::REVIEWED_DIR.to_string(),
                translated_dir: meta::TRANSLATED_DIR.to_string(),
                output_file: output_file.to_string(),
                figure_label: if translation { "Figure" } else { "Abbildung" },
                printed_figure_numbers: false,
                aa_system_slug: meta::GW_SYSTEM_SLUG,
                edition_system_slug: meta::PARAGRAPH_SYSTEM_SLUG,
                edition_sort_arabic_fallback: false,
                marker_labels: ("GW", "§"),
                source_splitter_en: false,
                strong_colon_splits: false,
                paren_protected_splits: true,
                reference_protected_splits: true,
                enum_label_splits: false,
                greek_splitter: false,
                single_layer_source: false,
                marker_sort: MarkerSort::Page,
                section_remark_sort: true,
                remark_fences: true,
                node_source: None,
                translation_slugs: Some(common::hegel4::toc_en_slugs::EN_SLUGS),
            })
        }
        _ => common::staged::narrated_by_corpus(name).map(|d| narrated_dialogue(d, translation)),
    }
}

/// One of Plato's narrated dialogues after the *Republic*, shaped like plato1:
/// a single Greek layer and a parity-locked English edition.
fn narrated_dialogue(d: &'static common::staged::Dialogue, translation: bool) -> Corpus {
    use common::staged;
    let toc: Vec<FlatEntry> = d
        .toc
        .iter()
        .enumerate()
        .map(|(i, division)| {
            (
                i,
                Some(division.stephanus.to_string()),
                division.depth,
                division.label,
                None,
            )
        })
        .collect();
    let filenames = d
        .nodes()
        .into_iter()
        .map(|n| n.filename)
        .enumerate()
        .collect();
    let reference_systems = vec![ReferenceSystemData {
        slug: staged::PAGE_SYSTEM_SLUG.to_string(),
        label: staged::PAGE_SYSTEM_LABEL.to_string(),
        ref_type: staged::PAGE_SYSTEM_REF_TYPE.to_string(),
        cite_priority: Some(staged::PAGE_CITE_PRIORITY),
        cite_template: Some(staged::PAGE_CITE_TEMPLATE.to_string()),
        inline_cite_template: None,
        margin_prefix: None,
    }];
    let mut book = book_data(BookSpec {
        slug: d.slug,
        title: if translation { d.title_en } else { d.title_grc },
        author: staged::AUTHOR,
        language: if translation { "en" } else { "grc" },
        source: if translation {
            staged::SOURCE_EN
        } else {
            d.source
        },
        year: if translation {
            staged::YEAR_EN
        } else {
            d.volume_year
        },
        about: if translation { d.about_en } else { d.about },
        licence: if translation {
            staged::LICENCE_EN
        } else {
            staged::LICENCE
        },
        imprint: Imprint {
            publisher: Some(if translation {
                staged::PUBLISHER_EN
            } else {
                staged::PUBLISHER
            }),
            place: (!translation).then_some(staged::PUBLICATION_PLACE),
            volume: (!translation).then_some(d.volume),
            edition: None,
            original_year: Some(d.original_year),
            original_year_circa: true,
        },
    });
    if !translation {
        book.slug = format!("{}-grc", d.slug);
    }
    Corpus {
        name: d.corpus,
        book,
        reference_systems,
        toc_reviewed: toc.clone(),
        toc_modernized: toc,
        toc_en: None,
        filenames,
        position_number: |flat_index| flat_index + 1,
        slugify: staged::slugify,
        modernized_dir: d.asset("curated/md_modernized"),
        reviewed_dir: String::new(),
        translated_dir: d.asset("curated/md_modernized_translated"),
        output_file: d.asset(if translation {
            "derived/translation_output.json"
        } else {
            "derived/output.json"
        }),
        figure_label: "Figure",
        printed_figure_numbers: false,
        aa_system_slug: staged::PAGE_SYSTEM_SLUG,
        edition_system_slug: "",
        edition_sort_arabic_fallback: false,
        marker_labels: ("Stephanus", "(none)"),
        // Headings are English in both editions; only the Greek body takes the
        // Greek splitter.
        source_splitter_en: true,
        strong_colon_splits: false,
        paren_protected_splits: false,
        reference_protected_splits: false,
        enum_label_splits: false,
        greek_splitter: true,
        single_layer_source: true,
        marker_sort: MarkerSort::Subpage,
        section_remark_sort: false,
        remark_fences: false,
        node_source: None,
        translation_slugs: None,
    }
}

fn book_data(spec: BookSpec) -> BookData {
    BookData {
        slug: spec.slug.to_string(),
        title: spec.title.to_string(),
        short_title: None,
        author: spec.author.to_string(),
        language: spec.language.to_string(),
        publisher: spec.imprint.publisher.map(str::to_string),
        publication_place: spec.imprint.place.map(str::to_string),
        original_year: spec.imprint.original_year,
        original_year_circa: spec.imprint.original_year_circa,
        edition: spec.imprint.edition.map(str::to_string),
        volume: spec.imprint.volume.map(str::to_string),
        url: None,
        source: spec.source.to_string(),
        source_date: spec.year.to_string(),
        about_text: spec.about.to_string(),
        licence: spec.licence.to_string(),
        nodes_per_page: None,
    }
}

#[cfg(test)]
mod plato1_tests {
    use super::*;

    #[test]
    fn greek_edition_is_single_layer_and_greek_split() {
        let c = by_name("plato1", false).expect("plato1 arm missing");
        assert_eq!(c.book.slug, "politeia");
        assert_eq!(c.book.title, "Πολιτεία");
        assert_eq!(c.book.language, "grc");
        assert!(c.single_layer_source, "Greek edition must be single-layer");
        assert!(c.greek_splitter, "Greek body must use the Greek splitter");
        assert!(
            c.reviewed_dir.is_empty(),
            "plato1 has no md_reviewed layer to read"
        );
        assert!(c.output_file.ends_with("output.json"));
    }

    #[test]
    fn translation_edition_is_english() {
        let c = by_name("plato1", true).expect("plato1 translation arm missing");
        assert_eq!(c.book.slug, "republic");
        assert_eq!(c.book.language, "en");
        assert!(c.output_file.ends_with("translation_output.json"));
        // The flag stays set; the dispatch guard (`greek_splitter && !translation`)
        // is what keeps the Greek splitter off the English text.
        assert!(c.greek_splitter);
    }

    /// Both editions share one Stephanus system citing as a bare `327a`; the
    /// book title supplies the work.
    #[test]
    fn stephanus_is_the_only_system() {
        for translation in [false, true] {
            let c = by_name("plato1", translation).unwrap();
            assert_eq!(c.reference_systems.len(), 1);
            let rs = &c.reference_systems[0];
            assert_eq!(rs.slug, "stephanus");
            assert_eq!(rs.cite_template.as_deref(), Some("{ref}"));
            assert_eq!(rs.cite_priority, Some(0));
            assert!(rs.margin_prefix.is_none());
            assert_eq!(c.edition_system_slug, "", "no secondary marker system");
        }
    }

    #[test]
    fn toc_and_filenames_cover_ten_books_and_their_divisions() {
        let c = by_name("plato1", false).unwrap();
        // 10 book nodes + 106 divisions. Book X carries two fewer than the
        // original design: `The Spindle of Necessity` held no text and `The
        // River of Forgetfulness` a single short paragraph, so both were
        // collapsed into their neighbours.
        assert_eq!(c.toc_modernized.len(), 116);
        assert_eq!(c.filenames.len(), 116);
        assert_eq!(c.toc_modernized.len(), c.toc_reviewed.len());
        let books = c.toc_modernized.iter().filter(|e| e.2 == 0).count();
        assert_eq!(books, 10);
    }

    /// Every other corpus must stay two-layer and non-Greek — this flag pair
    /// is what keeps plato1's behaviour from leaking.
    #[test]
    fn no_other_corpus_is_single_layer_or_greek() {
        for name in [
            "kant0", "kant1", "kant2", "kant3", "kant4", "kant5", "hegel1", "hegel2", "hegel3",
            "hobbes1", "darwin1", "darwin2", "darwin3", "darwin4", "peirce1",
        ] {
            let c = by_name(name, false).unwrap_or_else(|| panic!("{name} missing"));
            assert!(!c.single_layer_source, "{name} must not be single-layer");
            assert!(!c.greek_splitter, "{name} must not use the Greek splitter");
        }
    }
}

#[cfg(test)]
mod narrated_dialogue_tests {
    use super::*;

    #[test]
    fn every_narrated_dialogue_has_a_greek_and_an_english_edition() {
        for d in common::staged::NARRATED {
            let greek = by_name(d.corpus, false).expect("Greek arm missing");
            let english = by_name(d.corpus, true).expect("translation arm missing");
            assert_eq!(greek.book.slug, format!("{}-grc", english.book.slug));
            assert_eq!(greek.book.language, "grc");
            assert_eq!(english.book.language, "en");
            for c in [&greek, &english] {
                assert!(c.greek_splitter && c.single_layer_source);
                assert_eq!(c.toc_modernized.len(), d.toc.len());
                assert_eq!(c.filenames.len(), d.toc.len());
                assert_eq!(c.reference_systems.len(), 1);
            }
        }
    }
}
