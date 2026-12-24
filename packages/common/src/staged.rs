//! Plato's dialogues after the *Republic* (plato1). Each is one [`Dialogue`]
//! record in its own `common::<corpus>` module; filenames, nodes and asset paths
//! all derive from it, so a new dialogue is data and nothing else.
//!
//! [`DIALOGUES`] are staged, with a speaker's name before every speech, and go
//! through the drama parser. [`NARRATED`] are told by one voice throughout, and
//! go through the prose parser.

use crate::drama::Node;

/// One heading of the contents list. All of them are Scholia's apparatus.
pub struct Division {
    /// The section **in force** where the division opens — not necessarily one
    /// whose milestone sits at that point, since a section opened mid-speech has
    /// its marker in the preceding division's file.
    pub stephanus: &'static str,
    pub depth: u16,
    pub label: &'static str,
    pub opens: Opening,
}

/// Where in its section a division opens. The words are matched against the
/// Greek and must pick out exactly one place.
pub enum Opening {
    /// The first speech of the section.
    Section,
    /// The speech that begins with these words.
    Speech(&'static str),
    /// The sentence that begins with these words, inside a long speech. It must
    /// be the first of one of Burnet's paragraphs (`ed="P" unit="para"`), so
    /// that no division breaks a paragraph. The file then opens without a
    /// speaker line, because the speaker has not changed.
    Sentence(&'static str),
}

pub struct Dialogue {
    pub corpus: &'static str,
    /// Filename under `assets/<corpus>/raw/`.
    pub tei_file: &'static str,
    /// The English edition's slug. `books.slug` is unique and both editions
    /// transliterate alike, so the Greek one carries a `-grc` suffix.
    pub slug: &'static str,
    pub title_grc: &'static str,
    pub title_en: &'static str,
    /// Approximate year of composition; negative is BC.
    pub original_year: i16,
    /// The volume of Burnet's *Platonis Opera*, and its year.
    pub volume: &'static str,
    pub volume_year: &'static str,
    pub source: &'static str,
    pub about: &'static str,
    pub about_en: &'static str,
    pub toc: &'static [Division],
}

pub const DIALOGUES: &[&Dialogue] = &[
    &crate::plato2::DIALOGUE,
    &crate::plato3::DIALOGUE,
    &crate::plato4::DIALOGUE,
    &crate::plato5::DIALOGUE,
    &crate::plato6::DIALOGUE,
    &crate::plato7::DIALOGUE,
    &crate::plato8::DIALOGUE,
    &crate::plato9::DIALOGUE,
    &crate::plato10::DIALOGUE,
    &crate::plato11::DIALOGUE,
    &crate::plato12::DIALOGUE,
    &crate::plato13::DIALOGUE,
    &crate::plato14::DIALOGUE,
    &crate::plato15::DIALOGUE,
    &crate::plato16::DIALOGUE,
    &crate::plato17::DIALOGUE,
    &crate::plato18::DIALOGUE,
    &crate::plato19::DIALOGUE,
    &crate::plato20::DIALOGUE,
    &crate::plato21::DIALOGUE,
    &crate::plato22::DIALOGUE,
    &crate::plato23::DIALOGUE,
    &crate::plato24::DIALOGUE,
    &crate::plato30::DIALOGUE,
    &crate::plato31::DIALOGUE,
    &crate::plato32::DIALOGUE,
    &crate::plato33::DIALOGUE,
    &crate::plato34::DIALOGUE,
    &crate::plato36::DIALOGUE,
];

pub const NARRATED: &[&Dialogue] = &[
    &crate::plato25::DIALOGUE,
    &crate::plato26::DIALOGUE,
    &crate::plato27::DIALOGUE,
    &crate::plato28::DIALOGUE,
    &crate::plato29::DIALOGUE,
    &crate::plato35::DIALOGUE,
];

pub const AUTHOR: &str = "Plato";
pub const PUBLISHER: &str = "Clarendon Press";
pub const PUBLICATION_PLACE: &str = "Oxford";
pub const LICENCE: &str = "Public Domain";
pub const YEAR_EN: &str = "2026";
pub const PUBLISHER_EN: &str = "Scholia Sodalitas";
pub const SOURCE_EN: &str = "An English reading translation prepared from Burnet's Greek text \
by Scholia Sodalitas.";
pub const LICENCE_EN: &str = "CC BY-NC-ND 4.0";

/// Stephanus pagination — page and section together (`447a`), which is how
/// Plato is cited. The book title supplies the work, so the template is the
/// bare reference and there is no margin prefix.
pub const PAGE_SYSTEM_SLUG: &str = "stephanus";
pub const PAGE_SYSTEM_LABEL: &str = "Stephanus";
pub const PAGE_SYSTEM_REF_TYPE: &str = "block";
pub const PAGE_CITE_PRIORITY: i16 = 0;
pub const PAGE_CITE_TEMPLATE: &str = "{ref}";

pub fn by_corpus(corpus: &str) -> Option<&'static Dialogue> {
    DIALOGUES.iter().copied().find(|d| d.corpus == corpus)
}

pub fn narrated_by_corpus(corpus: &str) -> Option<&'static Dialogue> {
    NARRATED.iter().copied().find(|d| d.corpus == corpus)
}

impl Dialogue {
    pub fn asset(&self, path: &str) -> String {
        format!("assets/{}/{path}", self.corpus)
    }

    /// A heading that only groups the divisions beneath it, and so has no text
    /// of its own.
    pub fn is_container(&self, index: usize) -> bool {
        self.toc
            .get(index + 1)
            .is_some_and(|next| next.depth > self.toc[index].depth)
    }

    /// The curated file set. `source_ref` is the position string, not a slug:
    /// the division titles may be reworded, and the reconciler matches nodes on
    /// `source_ref`.
    pub fn nodes(&self) -> Vec<Node> {
        let mut out: Vec<Node> = Vec::with_capacity(self.toc.len());
        let mut parent: Option<(String, String)> = None;

        for (index, division) in self.toc.iter().enumerate() {
            let position = index + 1;
            let source_ref = format!("{position:03}");
            let slug = node_slug(division);
            let (path, filename, parent_source_ref) = match &parent {
                Some((parent_ref, parent_slug)) if division.depth > 0 => (
                    format!("{parent_slug}.{slug}"),
                    format!("{source_ref}_{parent_slug}_{slug}.md"),
                    Some(parent_ref.clone()),
                ),
                _ => (slug.clone(), format!("{source_ref}_{slug}.md"), None),
            };
            if division.depth == 0 {
                parent = Some((source_ref.clone(), slug.clone()));
            }
            out.push(Node {
                source_ref,
                slug,
                path,
                depth: division.depth as i16,
                parent_source_ref,
                filename,
                position: position as u32,
            });
        }
        out
    }
}

/// `The Conversation with Polus` is slugged `polus`: the slug is a URL segment,
/// an ltree label and a filename prefix, and the bare name serves all three.
/// `Book I` is slugged `bk_i`, as in the *Republic*.
fn node_slug(division: &Division) -> String {
    let slug = slugify(division.label);
    if division.depth > 0 {
        return slug;
    }
    if let Some(name) = slug.strip_prefix("the_conversation_with_") {
        return name.to_string();
    }
    match slug.strip_prefix("book_") {
        Some(number) => format!("bk_{number}"),
        None => slug,
    }
}

/// Lowercase, apostrophes dropped so `Callicles' Speech` reads
/// `callicles_speech`, everything else non-alphanumeric collapsed to a single
/// underscore.
pub fn slugify(label: &str) -> String {
    let mut slug = String::with_capacity(label.len());
    for ch in label.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
        } else if ch == '\'' || ch == '\u{2019}' {
            continue;
        } else if !slug.ends_with('_') {
            slug.push('_');
        }
    }
    slug.trim_matches('_').to_string()
}

/// Sort key for a Stephanus reference: page, then section letter.
pub fn stephanus_key(reference: &str) -> (u32, u32) {
    let digits: String = reference.chars().take_while(char::is_ascii_digit).collect();
    let letter = reference[digits.len()..].chars().next();
    (
        digits.parse().unwrap_or(0),
        letter.map_or(0, |c| c as u32 - 'a' as u32),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn all() -> impl Iterator<Item = &'static Dialogue> {
        DIALOGUES.iter().chain(NARRATED).copied()
    }

    #[test]
    fn slugify_drops_apostrophes_and_collapses_punctuation() {
        assert_eq!(
            slugify("Callicles' Speech: Nature against Convention"),
            "callicles_speech_nature_against_convention"
        );
        assert_eq!(slugify("Is Rhetoric a Craft?"), "is_rhetoric_a_craft");
    }

    #[test]
    fn group_headings_are_slugged_short() {
        let slug = |label, depth| {
            node_slug(&Division {
                stephanus: "1a",
                depth,
                label,
                opens: Opening::Section,
            })
        };
        assert_eq!(slug("The Conversation with Polus", 0), "polus");
        assert_eq!(slug("Book IV", 0), "bk_iv");
        assert_eq!(slug("Book Learning", 1), "book_learning");
    }

    #[test]
    fn stephanus_key_orders_within_and_across_pages() {
        assert!(stephanus_key("447a") < stephanus_key("447b"));
        assert!(stephanus_key("447d") < stephanus_key("448a"));
        assert!(stephanus_key("9e") < stephanus_key("10a"));
    }

    #[test]
    fn anchors_ascend_and_shared_anchors_name_their_opening_words() {
        for d in all() {
            assert!(!d.toc.is_empty(), "{}", d.corpus);
            for (i, pair) in d.toc.windows(2).enumerate() {
                let (a, b) = (
                    stephanus_key(pair[0].stephanus),
                    stephanus_key(pair[1].stephanus),
                );
                if d.is_container(i) {
                    assert_eq!(a, b, "{}: {}", d.corpus, pair[1].label);
                } else {
                    assert!(
                        a < b || (a == b && !matches!(pair[1].opens, Opening::Section)),
                        "{}: {} is out of order",
                        d.corpus,
                        pair[1].label
                    );
                }
            }
        }
    }

    #[test]
    fn node_identities_are_unique_and_children_have_parents() {
        for d in all() {
            let nodes = d.nodes();
            assert_eq!(nodes[0].depth, 0, "{}", d.corpus);
            let paths: HashSet<_> = nodes.iter().map(|n| &n.path).collect();
            let files: HashSet<_> = nodes.iter().map(|n| &n.filename).collect();
            assert_eq!(paths.len(), nodes.len(), "{}", d.corpus);
            assert_eq!(files.len(), nodes.len(), "{}", d.corpus);
            for n in &nodes {
                assert_eq!(n.depth > 0, n.parent_source_ref.is_some(), "{}", n.path);
                assert_eq!(n.depth > 0, n.path.contains('.'), "{}", n.path);
            }
        }
    }

    #[test]
    fn corpora_and_slugs_are_unique() {
        let corpora: HashSet<_> = all().map(|d| d.corpus).collect();
        let slugs: HashSet<_> = all().map(|d| d.slug).collect();
        assert_eq!(corpora.len(), all().count());
        assert_eq!(slugs.len(), all().count());
    }
}
