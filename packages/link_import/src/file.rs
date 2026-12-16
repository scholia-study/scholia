//! The curated link file: parsing and the checks that need no database.

use serde::Deserialize;

/// A resource range may span at most this many sentences (the API's limit).
pub const MAX_RANGE: i32 = 15;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LinkFile {
    pub citing_book: String,
    pub cited_book: String,
    pub links: Vec<Link>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Link {
    pub citing: End,
    pub cited: End,
    #[serde(rename = "type")]
    pub resource_type: ResourceType,
    pub verbatim_kind: Option<VerbatimKind>,
    pub note: String,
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
    /// Names the row this link owns. It is built from both ends, so a link
    /// whose passages change becomes a new row and the old one is removed.
    pub fn import_key(&self, prefix: &str) -> String {
        format!("{prefix}:{}>{}", self.citing.label(), self.cited.label())
    }

    pub fn check(&self) -> Result<(), String> {
        self.citing.check("citing")?;
        self.cited.check("cited")?;
        match (self.resource_type, self.verbatim_kind) {
            (ResourceType::Verbatim, None) => {
                Err("verbatim needs verbatim_kind (entirety | fragmentary)".into())
            }
            (ResourceType::Paraphrase | ResourceType::Allusion, Some(_)) => {
                Err("verbatim_kind applies to verbatim links only".into())
            }
            _ if self.note.trim().is_empty() => Err("note is empty".into()),
            _ => Ok(()),
        }
    }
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

    fn parse(yaml: &str) -> Result<LinkFile, serde_yaml::Error> {
        serde_yaml::from_str(yaml)
    }

    const ONE_LINK: &str = r#"
citing_book: wissenschaft-der-logik
cited_book: kritik-der-reinen-vernunft-b
links:
  - citing: { kind: body, start: 384, fp: "Kant hat sich" }
    cited: { kind: body, start: 802, end: 803, fp: "Das: Ich denke" }
    type: paraphrase
    note: >
      Hegel restates the "I think".
"#;

    #[test]
    fn parses_and_keys_a_link() {
        let file = parse(ONE_LINK).unwrap();
        let link = &file.links[0];
        assert!(link.check().is_ok());
        assert_eq!(
            link.import_key("hegel2-kant1"),
            "hegel2-kant1:body:384>body:802-803"
        );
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
