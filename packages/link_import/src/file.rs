//! The curated link file: parsing and the checks that need no database.

use serde::Deserialize;
use uuid::Uuid;

/// A resource range may span at most this many sentences (the API's limit).
pub const MAX_RANGE: i32 = 15;

// The API's limits on the same fields.
const MAX_NOTE: usize = 5_000;
const MAX_QUOTED_TEXT: usize = 50_000;
const MAX_LOCATION: usize = 500;
const MAX_PAGE: i32 = 9_999;

/// A link file joins two books on Scholia, or a book and an external source.
#[derive(Debug)]
pub enum LinkFile {
    Internal(InternalFile),
    External(ExternalFile),
}

impl LinkFile {
    pub fn parse(yaml: &str) -> Result<Self, serde_yaml::Error> {
        let shape: serde_yaml::Value = serde_yaml::from_str(yaml)?;
        if shape.get("source").is_some() {
            serde_yaml::from_str(yaml).map(Self::External)
        } else {
            serde_yaml::from_str(yaml).map(Self::Internal)
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InternalFile {
    pub citing_book: String,
    pub cited_book: String,
    pub links: Vec<Link>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Link {
    pub id: Uuid,
    pub weight: Weight,
    pub citing: End,
    pub cited: End,
    #[serde(rename = "type")]
    pub resource_type: ResourceType,
    pub verbatim_kind: Option<VerbatimKind>,
    pub note: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExternalFile {
    pub book: String,
    /// Key of the source in the bibliography.
    pub source: String,
    pub direction: Direction,
    pub links: Vec<ExternalLink>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExternalLink {
    pub id: Uuid,
    pub weight: Weight,
    pub passage: End,
    pub pages: Option<Pages>,
    pub location: Option<String>,
    #[serde(rename = "type")]
    pub resource_type: ResourceType,
    pub verbatim_kind: Option<VerbatimKind>,
    pub quoted_text: Option<String>,
    pub note: String,
}

/// How central the cited passage is to the citing author: 1 a passing
/// mention, 2 substantive use, 3 central to the argument (ADR 0017).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(try_from = "i16")]
pub struct Weight(i16);

impl TryFrom<i16> for Weight {
    type Error = String;

    fn try_from(value: i16) -> Result<Self, Self::Error> {
        if (1..=3).contains(&value) {
            Ok(Self(value))
        } else {
            Err(format!("weight must be 1, 2 or 3, not {value}"))
        }
    }
}

impl Weight {
    pub fn get(self) -> i16 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pages {
    pub start: i32,
    pub end: Option<i32>,
}

/// Which way the reference points, seen from the passage on Scholia.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    RefersTo,
    ReferencedBy,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct End {
    pub kind: SentenceKind,
    pub start: i32,
    pub end: Option<i32>,
    /// Opening words of the start sentence, which catch a renumbered text.
    pub fp: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SentenceKind {
    Body,
    Footnote,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ResourceType {
    Verbatim,
    Paraphrase,
    Allusion,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum VerbatimKind {
    Entirety,
    Fragmentary,
}

impl SentenceKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Body => "body",
            Self::Footnote => "footnote",
        }
    }
}

impl Direction {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::RefersTo => "refers_to",
            Self::ReferencedBy => "referenced_by",
        }
    }
}

impl ResourceType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Verbatim => "verbatim",
            Self::Paraphrase => "paraphrase",
            Self::Allusion => "allusion",
        }
    }
}

impl VerbatimKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Entirety => "entirety",
            Self::Fragmentary => "fragmentary",
        }
    }
}

impl End {
    fn label(&self) -> String {
        match self.end {
            Some(end) => format!("{}:{}-{}", self.kind.as_str(), self.start, end),
            None => format!("{}:{}", self.kind.as_str(), self.start),
        }
    }

    fn check(&self, side: &str) -> Result<(), String> {
        if self.start < 1 {
            return Err(format!("{side} start must be positive"));
        }
        if let Some(end) = self.end {
            if end <= self.start {
                return Err(format!("{side} end must come after its start"));
            }
            if end - self.start + 1 > MAX_RANGE {
                return Err(format!("{side} range exceeds {MAX_RANGE} sentences"));
            }
        }
        if self.fp.trim().is_empty() {
            return Err(format!("{side} fp is empty"));
        }
        Ok(())
    }
}

impl Link {
    /// Where the link sits in its file, for messages.
    pub fn label(&self) -> String {
        format!("{} > {}", self.citing.label(), self.cited.label())
    }

    pub fn check(&self) -> Result<(), String> {
        check_id(self.id)?;
        self.citing.check("citing")?;
        self.cited.check("cited")?;
        check_comment(self.resource_type, self.verbatim_kind, &self.note)
    }
}

impl ExternalLink {
    /// Where the link sits in its file, for messages.
    pub fn label(&self) -> String {
        let place = match (self.pages, self.location()) {
            (Some(Pages { start, end: None }), _) => format!("p. {start}"),
            (
                Some(Pages {
                    start,
                    end: Some(end),
                }),
                _,
            ) => format!("pp. {start}-{end}"),
            (None, location) => location.unwrap_or_default().to_string(),
        };
        format!("{} > {place}", self.passage.label())
    }

    pub fn location(&self) -> Option<&str> {
        self.location.as_deref().map(str::trim)
    }

    pub fn check(&self) -> Result<(), String> {
        check_id(self.id)?;
        self.passage.check("passage")?;
        match (self.pages, self.location()) {
            (Some(pages), None) => pages.check(MAX_PAGE)?,
            (None, Some(location)) => {
                if location.is_empty() {
                    return Err("location is empty".into());
                }
                check_len("location", location, MAX_LOCATION)?;
            }
            _ => return Err("give either pages or location".into()),
        }
        if let Some(quoted) = &self.quoted_text {
            check_len("quoted_text", quoted, MAX_QUOTED_TEXT)?;
        }
        check_comment(self.resource_type, self.verbatim_kind, &self.note)
    }
}

impl Pages {
    pub fn check(self, max: i32) -> Result<(), String> {
        let end = self.end.unwrap_or(self.start);
        if self.start < 0 || end > max {
            return Err(format!("pages must be between 0 and {max}"));
        }
        if end < self.start {
            return Err("pages end before they start".into());
        }
        Ok(())
    }
}

/// Ids are UUIDv7, written by the drafting tools (scripts/links_ids.py).
fn check_id(id: Uuid) -> Result<(), String> {
    if id.get_version_num() != 7 {
        return Err(format!("id {id} is not a UUIDv7"));
    }
    Ok(())
}

fn check_comment(
    resource_type: ResourceType,
    verbatim_kind: Option<VerbatimKind>,
    note: &str,
) -> Result<(), String> {
    match (resource_type, verbatim_kind) {
        (ResourceType::Verbatim, None) => {
            Err("verbatim needs verbatim_kind (entirety | fragmentary)".into())
        }
        (ResourceType::Paraphrase | ResourceType::Allusion, Some(_)) => {
            Err("verbatim_kind applies to verbatim links only".into())
        }
        _ if note.trim().is_empty() => Err("note is empty".into()),
        _ => check_len("note", note, MAX_NOTE),
    }
}

pub fn check_len(field: &str, value: &str, max: usize) -> Result<(), String> {
    if value.chars().count() > max {
        return Err(format!("{field} exceeds {max} characters"));
    }
    Ok(())
}

fn collapse_whitespace(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Whether a sentence still opens with the recorded fingerprint, ignoring
/// differences in whitespace.
pub fn fingerprint_matches(text: &str, fp: &str) -> bool {
    collapse_whitespace(text).starts_with(&collapse_whitespace(fp))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(yaml: &str) -> Result<InternalFile, serde_yaml::Error> {
        match LinkFile::parse(yaml)? {
            LinkFile::Internal(file) => Ok(file),
            LinkFile::External(_) => panic!("read as external"),
        }
    }

    fn parse_external(yaml: &str) -> ExternalFile {
        match LinkFile::parse(yaml).unwrap() {
            LinkFile::External(file) => file,
            LinkFile::Internal(_) => panic!("read as internal"),
        }
    }

    const ONE_EXTERNAL: &str = r#"
book: phaenomenologie-des-geistes
source: hyppolite-genesis
direction: referenced_by
links:
  - id: 0193f5b2-7c1e-7a00-8000-000000000001
    weight: 2
    passage: { kind: body, start: 120, fp: "Das Bewusstsein" }
    pages: { start: 150, end: 152 }
    type: paraphrase
    note: Hyppolite restates the passage.
"#;

    #[test]
    fn labels_an_external_link_by_its_place() {
        let file = parse_external(ONE_EXTERNAL);
        assert_eq!(file.direction, Direction::ReferencedBy);
        assert!(file.links[0].check().is_ok());
        assert_eq!(file.links[0].label(), "body:120 > pp. 150-152");

        let by_location = ONE_EXTERNAL.replace("pages: { start: 150, end: 152 }", "location: § 12");
        let link = &parse_external(&by_location).links[0];
        assert!(link.check().is_ok());
        assert_eq!(link.label(), "body:120 > § 12");
    }

    #[test]
    fn external_links_need_exactly_one_place() {
        let neither = ONE_EXTERNAL.replace("    pages: { start: 150, end: 152 }\n", "");
        assert!(parse_external(&neither).links[0].check().is_err());
        let both = ONE_EXTERNAL.replace("    type:", "    location: ch. 2\n    type:");
        assert!(parse_external(&both).links[0].check().is_err());
        let backwards = ONE_EXTERNAL.replace("end: 152", "end: 149");
        assert!(parse_external(&backwards).links[0].check().is_err());
    }

    const ONE_LINK: &str = r#"
citing_book: wissenschaft-der-logik
cited_book: kritik-der-reinen-vernunft-b
links:
  - id: 0193f5b2-7c1e-7a00-8000-000000000002
    weight: 1
    citing: { kind: body, start: 384, fp: "Kant hat sich" }
    cited: { kind: body, start: 802, end: 803, fp: "Das: Ich denke" }
    type: paraphrase
    note: >
      Hegel restates the "I think".
"#;

    #[test]
    fn parses_a_link() {
        let file = parse(ONE_LINK).unwrap();
        let link = &file.links[0];
        assert!(link.check().is_ok());
        assert_eq!(link.weight.get(), 1);
        assert_eq!(link.label(), "body:384 > body:802-803");
    }

    #[test]
    fn needs_an_id_and_a_weight() {
        assert!(parse(&ONE_LINK.replace("    weight: 1\n", "")).is_err());
        assert!(parse(&ONE_LINK.replace("weight: 1", "weight: 4")).is_err());
        let no_id = ONE_LINK.replace("id: 0193f5b2-7c1e-7a00-8000-000000000002\n    ", "");
        assert!(parse(&no_id).is_err());
    }

    #[test]
    fn ids_are_uuid_v7() {
        let v4 = ONE_LINK.replace(
            "0193f5b2-7c1e-7a00-8000-000000000002",
            "0193f5b2-7c1e-4a00-8000-000000000002",
        );
        assert!(parse(&v4).unwrap().links[0].check().is_err());
    }

    #[test]
    fn rejects_unknown_fields() {
        assert!(parse(&ONE_LINK.replace("type:", "kind_of:")).is_err());
    }

    #[test]
    fn verbatim_needs_its_kind() {
        let file = parse(&ONE_LINK.replace("paraphrase", "verbatim")).unwrap();
        assert!(file.links[0].check().is_err());
    }

    #[test]
    fn ranges_are_ordered_and_bounded() {
        let backwards = parse(&ONE_LINK.replace("end: 803", "end: 801")).unwrap();
        assert!(backwards.links[0].check().is_err());
        let long = parse(&ONE_LINK.replace("end: 803", "end: 830")).unwrap();
        assert!(long.links[0].check().is_err());
    }

    #[test]
    fn fingerprint_ignores_whitespace_only() {
        assert!(fingerprint_matches(
            "Das:  Ich denke, muss",
            "Das: Ich denke"
        ));
        assert!(!fingerprint_matches("Das: Ich dachte", "Das: Ich denke"));
    }
}
