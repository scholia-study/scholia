//! Shared construction of `figure` content blocks.
//!
//! A figure is a diagram-like insertion (e.g. Kant's table of judgments)
//! authored as verbatim `<figure>` HTML. Unlike prose blocks it bypasses the
//! markdown → sentence pipeline: the HTML is preserved as-is on the block, and
//! a single anchor sentence carries the `<figcaption>` label so the figure is
//! selectable, quotable, alignable across translations, and can hold page
//! markers. The anchor gets `sentence_number = None`, keeping it out of the
//! body-text enumeration (the same treatment headings and footnotes receive).
//!
//! Both ingestion pipelines build figures identically; the only difference is
//! whether a reviewed/original layer exists (German has one, the translation
//! does not), expressed via the `reviewed` argument.

use crate::model::{ContentBlockData, PageMarkerData, SentenceData};
use crate::parse::{
    MarkerKind, ParsedBlock, RawMarker, figure_caption, prepend_figcaption_label, strip_html_tags,
};
use crate::roman::{block_sort_order, roman_to_int};
use regex::Regex;
use std::sync::LazyLock;

// A printing's own figure label opening a figcaption: "Fig. 12.", "Figs. 6
// and 7." (the number taken is the first), or as some woodcuts print it,
// "Fig 28" without stops.
static PRINTED_LABEL_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?s)(<figcaption[^>]*>\s*)(Figs?\.?\s*(\d+)(?:\s*(?:and|,|&)\s*\d+)*\.?)").unwrap()
});

/// How a figure's caption is labelled.
pub enum FigureLabel<'a> {
    /// The pipeline numbers figures in book order and prepends
    /// "{word} {N}." — the word is language-specific ("Figure", "Abbildung").
    Catalogue(&'a str),
    /// The caption opens with the printing's own label ("Fig. 12."), which is
    /// set in bold where it stands. A caption without one (a data table the
    /// printing leaves unnumbered) is shown as written.
    Printed,
}

/// The number of the printing's own label opening a figure's caption.
pub fn printed_figure_number(figure_html: &str) -> Option<i32> {
    PRINTED_LABEL_RE
        .captures(figure_html)
        .map(|caps| caps[3].parse().expect("figure label number fits i32"))
}

/// The corpus's own reference-system slugs. They travel together because a
/// marker is routed to one or the other; hardcoding kant1's here once sent a
/// peirce figure marker into a phantom "aa_iii" system.
pub struct SystemSlugs<'a> {
    pub aa: &'a str,
    pub edition: &'a str,
}

/// Map a raw page marker to its DB-ready form, resolving the reference-system
/// slug and a numeric sort order.
pub fn marker_to_page_marker(marker: &RawMarker, slugs: &SystemSlugs<'_>) -> PageMarkerData {
    let (system, sort_order) = match marker.kind {
        MarkerKind::Aa => (slugs.aa, block_sort_order(&marker.value)),
        MarkerKind::BEdition => (
            slugs.edition,
            roman_to_int(&marker.value).map(|v| v as i32).unwrap_or(0),
        ),
        // strip_markers panics on any `$m` token in figure text before a
        // Margin marker can reach here.
        MarkerKind::Margin => unreachable!("figures do not carry margin notes"),
    };
    PageMarkerData {
        system: system.to_string(),
        ref_value: marker.value.clone(),
        sort_order,
        // A figure has no meaningful intra-unit position, so every marker
        // attaches to the anchor at offset 0.
        char_offset: 0,
    }
}

/// Build a `figure` content block from the primary (modernized/translation)
/// figure and, when present, the reviewed/original figure.
///
/// The label is baked into the figcaption here (see [`FigureLabel`]) because
/// the pipeline, not the renderer, knows the language and the printing.
///
/// Panics if either layer lacks a `<figcaption>` — every figure must carry a
/// label, and a missing one is an authoring error worth failing the build for.
pub fn build_figure_block(
    primary: &ParsedBlock,
    reviewed: Option<&ParsedBlock>,
    block_pos: usize,
    flat_index: usize,
    figure_number: i32,
    label: &FigureLabel<'_>,
    slugs: &SystemSlugs<'_>,
) -> ContentBlockData {
    let caption = figure_caption(&primary.text).unwrap_or_else(|| {
        panic!(
            "file index {}, block {}: <figure> has no <figcaption>",
            flat_index + 1,
            block_pos,
        )
    });

    let orig_caption = reviewed.map(|r| {
        figure_caption(&r.text).unwrap_or_else(|| {
            panic!(
                "file index {}, block {}: reviewed <figure> has no <figcaption>",
                flat_index + 1,
                block_pos,
            )
        })
    });

    let prefix = match label {
        FigureLabel::Catalogue(word) => Some(format!("{word} {figure_number}.")),
        FigureLabel::Printed => None,
    };
    let labelled = |html: &str| match &prefix {
        Some(prefix) => prepend_figcaption_label(html, prefix),
        None => PRINTED_LABEL_RE.replace(html, "$1<b>$2</b>").into_owned(),
    };
    let html = labelled(&primary.text);
    let original_html = reviewed.map(|r| labelled(&r.text));

    let page_markers = primary
        .markers
        .iter()
        .map(|m| marker_to_page_marker(m, slugs))
        .collect();

    // An empty caption means the figure is labelled by its number alone, so
    // the anchor sentence carries the catalogue prefix rather than nothing.
    let anchor_text = |caption: String| match &prefix {
        Some(prefix) if caption.is_empty() => prefix.clone(),
        None if caption.is_empty() => panic!(
            "file index {}, block {}: a figure without a catalogue number needs caption text",
            flat_index + 1,
            block_pos,
        ),
        _ => caption,
    };
    let anchor_caption = anchor_text(caption);
    let orig_anchor = orig_caption.map(anchor_text);

    let anchor = SentenceData {
        position: 0,
        sentence_number: None,
        segment: None,
        indent: None,
        text: anchor_caption.clone(),
        html: anchor_caption,
        original_text: orig_anchor.clone(),
        original_html: orig_anchor,
        page_markers,
        footnotes: Vec::new(),
        margin_notes: Vec::new(),
    };

    ContentBlockData {
        position: block_pos as i16,
        block_type: "figure".to_string(),
        paragraph_number: None,
        figure_number: Some(figure_number),
        text: strip_html_tags(&html),
        original_text: original_html.as_deref().map(strip_html_tags),
        html,
        original_html,
        sentences: vec![anchor],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::ParsedBlockType;

    fn figure(text: &str) -> ParsedBlock {
        ParsedBlock {
            block_type: ParsedBlockType::Figure,
            text: text.to_string(),
            markers: Vec::new(),
        }
    }

    #[test]
    fn dual_layer_figure_has_one_anchor_with_both_captions() {
        let primary =
            figure("<figure><figcaption>Table of Judgments</figcaption><table></table></figure>");
        let reviewed =
            figure("<figure><figcaption>Tafel der Urtheile</figcaption><table></table></figure>");
        let block = build_figure_block(
            &primary,
            Some(&reviewed),
            2,
            28,
            3,
            &FigureLabel::Catalogue("Figure"),
            &SystemSlugs {
                aa: "aa_iii",
                edition: "b_edition",
            },
        );

        assert_eq!(block.block_type, "figure");
        assert_eq!(block.position, 2);
        assert_eq!(block.figure_number, Some(3));
        assert!(block.html.contains("<table>"));
        assert_eq!(block.sentences.len(), 1);

        // The catalogue prefix is injected into the figcaption HTML, but the
        // anchor sentence keeps the bare caption for clean quoting/search.
        assert!(
            block
                .html
                .contains("<figcaption><b>Figure 3.</b> Table of Judgments</figcaption>")
        );

        let anchor = &block.sentences[0];
        assert_eq!(anchor.position, 0);
        assert_eq!(anchor.sentence_number, None);
        assert_eq!(anchor.text, "Table of Judgments");
        assert_eq!(anchor.original_text.as_deref(), Some("Tafel der Urtheile"));
    }

    #[test]
    fn empty_caption_anchors_on_the_catalogue_number() {
        // peirce1 authors most figures with an empty figcaption: the figure is
        // labelled "Figure N." alone, and that prefix must be the anchor
        // sentence rather than an empty string.
        let primary = figure("<figure><table></table><figcaption></figcaption></figure>");
        let block = build_figure_block(
            &primary,
            None,
            0,
            0,
            6,
            &FigureLabel::Catalogue("Figure"),
            &SystemSlugs {
                aa: "orig-pub",
                edition: "",
            },
        );
        assert_eq!(block.sentences[0].text, "Figure 6.");
        assert!(block.html.contains("<b>Figure 6.</b>"));
    }

    #[test]
    fn single_layer_figure_has_no_original() {
        let primary = figure("<figure><figcaption>Table of Judgments</figcaption></figure>");
        let block = build_figure_block(
            &primary,
            None,
            0,
            0,
            1,
            &FigureLabel::Catalogue("Figure"),
            &SystemSlugs {
                aa: "aa_iii",
                edition: "b_edition",
            },
        );
        assert_eq!(block.figure_number, Some(1));
        assert_eq!(block.original_html, None);
        assert_eq!(block.sentences[0].original_text, None);
    }

    #[test]
    fn printed_label_keeps_its_place_and_number() {
        let primary = figure(
            "<figure><img src=\"x\" alt=\"\"><figcaption>Fig. 12. Head of <i>Cebus</i> capucinus.</figcaption></figure>",
        );
        let n = printed_figure_number(&primary.text).unwrap();
        assert_eq!(n, 12);
        let block = build_figure_block(
            &primary,
            None,
            0,
            0,
            n,
            &FigureLabel::Printed,
            &SystemSlugs {
                aa: "appleton-1875",
                edition: "",
            },
        );
        assert_eq!(block.figure_number, Some(12));
        assert!(
            block.html.contains(
                "<figcaption><b>Fig. 12.</b> Head of <i>Cebus</i> capucinus.</figcaption>"
            )
        );
        assert_eq!(block.sentences[0].text, "Fig. 12. Head of Cebus capucinus.");
    }

    #[test]
    fn printed_label_spanning_two_numbers_takes_the_first() {
        let html = "<figure><figcaption>Figs. 6 and 7. Ears.</figcaption></figure>";
        assert_eq!(printed_figure_number(html), Some(6));
        assert_eq!(
            printed_figure_number("<figure><figcaption>Table.</figcaption></figure>"),
            None
        );
        let unstopped = "<figure><figcaption>Fig 28 Head of female salmon.</figcaption></figure>";
        assert_eq!(printed_figure_number(unstopped), Some(28));
    }

    #[test]
    #[should_panic(expected = "needs caption text")]
    fn unlabelled_printed_figure_needs_a_caption() {
        let primary = figure("<figure><table></table><figcaption></figcaption></figure>");
        build_figure_block(
            &primary,
            None,
            0,
            0,
            79,
            &FigureLabel::Printed,
            &SystemSlugs {
                aa: "appleton-1875",
                edition: "",
            },
        );
    }
}
