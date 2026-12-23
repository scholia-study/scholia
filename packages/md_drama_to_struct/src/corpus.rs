//! Per-corpus configuration for the shared drama parser. Canonical data lives in
//! `common::<corpus>`; this assembles it into a [`Corpus`]. A new drama corpus =
//! a new `common::<corpus>` module + a builder here — never a new parser.

use common::ibsen1;
use common::staged::{self, Dialogue};
use text_struct::model::{BookData, ReferenceSystemData};

pub struct Corpus {
    pub book: BookData,
    pub reference_systems: Vec<ReferenceSystemData>,
    /// The primary reading layer (md_modernized for the source corpus;
    /// md_modernized_translated for the translation corpus).
    pub modernized_dir: String,
    /// The secondary `original_*` layer (md_reviewed). `None` for a translation
    /// edition, which is single-layer (English only) — its node labels come from
    /// the file front matter, not the source-corpus `NodeSpec.label`.
    pub reviewed_dir: Option<String>,
    /// Default derived-struct output path (CLI `--output-file` overrides).
    pub output_file: String,
    pub nodes: Vec<NodeSpec>,
    /// Treat a page marker's single-letter suffix as a Stephanus sub-page
    /// address (`447a` → 4470 … `447e` → 4474) rather than parsing the value
    /// as a plain integer. See `md_prose_to_struct::roman::block_sort_order_subpage`,
    /// whose formula this mirrors.
    pub subpage_letter_sort: bool,
    /// Split dialogue prose with `common::sentences::split_sentences_grc`
    /// instead of the structural (paren-aware, stage-direction-peeling)
    /// splitter. Burnet's Greek carries no parenthetical stage directions, so
    /// direction peeling and paren protection don't apply under this flag.
    pub greek_splitter: bool,
}

pub struct NodeSpec {
    pub source_ref: String,
    pub slug: String,
    pub path: String,
    pub depth: i16,
    pub parent_source_ref: Option<String>,
    pub filename: String,
    pub expected_position: u32,
}

/// Resolve a corpus by CLI name + translation flag.
pub fn by_name(name: &str, translation: bool) -> Option<Corpus> {
    match (name, translation) {
        ("ibsen1" | "ibsen", false) => Some(ibsen1()),
        ("ibsen1" | "ibsen", true) => Some(ibsen1_translation()),
        _ => {
            let dialogue = staged::by_corpus(name)?;
            Some(if translation {
                staged_translation(dialogue)
            } else {
                staged_greek(dialogue)
            })
        }
    }
}

fn node_specs(nodes: Vec<common::drama::Node>) -> Vec<NodeSpec> {
    nodes
        .into_iter()
        .map(|n| NodeSpec {
            source_ref: n.source_ref,
            slug: n.slug,
            path: n.path,
            depth: n.depth,
            parent_source_ref: n.parent_source_ref,
            filename: n.filename,
            expected_position: n.position,
        })
        .collect()
}

/// The 1873 printed page is drama's default citation (`p. N`); the template
/// embeds the part + act node labels, e.g. "Cæsars Frafald, Første handling ·
/// p. 12"; inside an inline quotation's citation it is the bare page. The translation edition reuses the source book's system (the
/// importer maps markers by slug), so both corpora carry the same config.
fn page_system() -> Vec<ReferenceSystemData> {
    vec![ReferenceSystemData {
        slug: ibsen1::PAGE_SYSTEM_SLUG.into(),
        label: ibsen1::PAGE_SYSTEM_LABEL.into(),
        ref_type: "block".into(),
        cite_priority: Some(0),
        cite_template: Some("{parent}, {self} · p. {ref}".into()),
        inline_cite_template: Some("{ref}".into()),
        margin_prefix: None,
    }]
}

pub fn ibsen1() -> Corpus {
    Corpus {
        book: BookData {
            slug: ibsen1::BOOK_SLUG.into(),
            title: ibsen1::BOOK_TITLE.into(),
            short_title: None,
            author: ibsen1::AUTHOR.into(),
            language: ibsen1::LANGUAGE.into(),
            publisher: Some(ibsen1::PUBLISHER.into()),
            publication_place: None,
            original_year: Some(ibsen1::ORIGINAL_YEAR),
            original_year_circa: false,
            edition: None,
            volume: None,
            url: Some(ibsen1::SOURCE_URL.into()),
            source: ibsen1::SOURCE.into(),
            source_date: ibsen1::YEAR.to_string(),
            about_text: ibsen1::ABOUT.into(),
            licence: ibsen1::LICENCE.into(),
            // Acts are few but very large nodes (like Milton's Books) — load a
            // couple per page so an act boundary is prefetched before reached.
            nodes_per_page: Some(2),
        },
        reference_systems: page_system(),
        modernized_dir: ibsen1::MODERNIZED_DIR.into(),
        reviewed_dir: Some(ibsen1::REVIEWED_DIR.into()),
        output_file: ibsen1::OUTPUT_FILE.into(),
        nodes: node_specs(ibsen1::nodes()),
        subpage_letter_sort: false,
        greek_splitter: false,
    }
}

/// The English translation edition: single-layer (`md_modernized_translated`),
/// a separate book locked 1:1 to `ibsen1()` and imported with
/// `--source-book-slug emperor-and-galilean`.
pub fn ibsen1_translation() -> Corpus {
    Corpus {
        book: BookData {
            slug: ibsen1::BOOK_SLUG_EN.into(),
            title: ibsen1::BOOK_TITLE_EN.into(),
            short_title: None,
            author: ibsen1::AUTHOR.into(),
            language: ibsen1::LANGUAGE_EN.into(),
            publisher: Some(ibsen1::PUBLISHER_EN.into()),
            publication_place: None,
            original_year: Some(ibsen1::ORIGINAL_YEAR),
            original_year_circa: false,
            edition: None,
            volume: None,
            url: None,
            source: ibsen1::SOURCE_EN.into(),
            source_date: ibsen1::YEAR_EN.to_string(),
            about_text: ibsen1::ABOUT_EN.into(),
            licence: ibsen1::LICENCE_EN.into(),
            nodes_per_page: Some(2),
        },
        reference_systems: page_system(),
        modernized_dir: ibsen1::TRANSLATED_DIR.into(),
        reviewed_dir: None,
        output_file: ibsen1::TRANSLATION_OUTPUT_FILE.into(),
        nodes: node_specs(ibsen1::nodes()),
        subpage_letter_sort: false,
        greek_splitter: false,
    }
}

/// The translation edition reuses the source book's system (the importer maps
/// markers by slug).
fn stephanus_system() -> Vec<ReferenceSystemData> {
    vec![ReferenceSystemData {
        slug: staged::PAGE_SYSTEM_SLUG.into(),
        label: staged::PAGE_SYSTEM_LABEL.into(),
        ref_type: staged::PAGE_SYSTEM_REF_TYPE.into(),
        cite_priority: Some(staged::PAGE_CITE_PRIORITY),
        cite_template: Some(staged::PAGE_CITE_TEMPLATE.into()),
        inline_cite_template: None,
        margin_prefix: None,
    }]
}

/// A staged Platonic dialogue's Greek edition. Single-layer: Burnet's
/// constituted text has no original-orthography companion, so `reviewed_dir` is
/// `None`.
fn staged_greek(d: &Dialogue) -> Corpus {
    Corpus {
        book: BookData {
            slug: format!("{}-grc", d.slug),
            title: d.title_grc.into(),
            short_title: None,
            author: staged::AUTHOR.into(),
            language: "grc".into(),
            publisher: Some(staged::PUBLISHER.into()),
            publication_place: Some(staged::PUBLICATION_PLACE.into()),
            original_year: Some(d.original_year),
            original_year_circa: true,
            edition: None,
            volume: Some(d.volume.into()),
            url: None,
            source: d.source.into(),
            source_date: d.volume_year.into(),
            about_text: d.about.into(),
            licence: staged::LICENCE.into(),
            nodes_per_page: None,
        },
        reference_systems: stephanus_system(),
        modernized_dir: d.asset("curated/md_modernized"),
        reviewed_dir: None,
        output_file: d.asset("derived/output.json"),
        nodes: node_specs(d.nodes()),
        subpage_letter_sort: true,
        greek_splitter: true,
    }
}

/// The English translation edition: a separate book locked 1:1 to the Greek one
/// and imported with `--source-book-slug <slug>-grc`. It does NOT set
/// `greek_splitter` — the English splits on its own punctuation, and the
/// sentence-parity lock is enforced at import.
fn staged_translation(d: &Dialogue) -> Corpus {
    Corpus {
        book: BookData {
            slug: d.slug.into(),
            title: d.title_en.into(),
            short_title: None,
            author: staged::AUTHOR.into(),
            language: "en".into(),
            publisher: Some(staged::PUBLISHER_EN.into()),
            publication_place: None,
            original_year: Some(d.original_year),
            original_year_circa: true,
            edition: None,
            volume: None,
            url: None,
            source: staged::SOURCE_EN.into(),
            source_date: staged::YEAR_EN.into(),
            about_text: d.about_en.into(),
            licence: staged::LICENCE_EN.into(),
            nodes_per_page: None,
        },
        reference_systems: stephanus_system(),
        modernized_dir: d.asset("curated/md_modernized_translated"),
        reviewed_dir: None,
        output_file: d.asset("derived/translation_output.json"),
        nodes: node_specs(d.nodes()),
        subpage_letter_sort: true,
        greek_splitter: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ibsen1_corpora_default_the_new_flags_off() {
        assert!(!ibsen1().subpage_letter_sort);
        assert!(!ibsen1().greek_splitter);
        assert!(!ibsen1_translation().subpage_letter_sort);
        assert!(!ibsen1_translation().greek_splitter);
    }

    #[test]
    fn staged_greek_editions_are_single_layer_and_greek_split() {
        for d in staged::DIALOGUES {
            let c = by_name(d.corpus, false).unwrap();
            assert_eq!(c.book.slug, format!("{}-grc", d.slug));
            assert_eq!(c.book.language, "grc");
            assert!(c.reviewed_dir.is_none(), "the Greek has no second layer");
            assert!(c.greek_splitter);
            assert!(c.subpage_letter_sort);
        }
    }

    /// The English splits on its own punctuation; only the Greek is
    /// Greek-split. Both editions keep the Stephanus sort, since both carry
    /// the same markers.
    #[test]
    fn staged_translations_are_english_split_but_stephanus_sorted() {
        for d in staged::DIALOGUES {
            let c = by_name(d.corpus, true).unwrap();
            assert_eq!(c.book.slug, d.slug);
            assert_eq!(c.book.language, "en");
            assert!(!c.greek_splitter);
            assert!(c.subpage_letter_sort);
            assert_eq!(c.nodes.len(), d.toc.len());
        }
    }

    #[test]
    fn staged_editions_share_the_stephanus_system() {
        for translation in [false, true] {
            let c = by_name("plato2", translation).unwrap();
            let s = &c.reference_systems[0];
            assert_eq!(s.slug, "stephanus");
            assert_eq!(s.cite_template.as_deref(), Some("{ref}"));
            assert_eq!(s.cite_priority, Some(0));
            assert!(s.margin_prefix.is_none());
        }
    }
}
