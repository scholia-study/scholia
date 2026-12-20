//! Checks on the pictures a text shows.
//!
//! The image files are kept out of git (ADR 0018). What git holds is the list
//! `curated/images.tsv`, so the build can vouch for every `<img>` without the
//! files: the picture is listed, its size is right, and it is described.

use std::collections::HashSet;
use std::fs;
use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;

use crate::parse::{ParsedBlock, ParsedBlockType};

const HEADER: &str = "file\twidth\theight\tbytes\tsource";

static IMG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<img\b[^>]*>").unwrap());
static ATTR_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?s)\s([a-zA-Z-]+)="([^"]*)""#).unwrap());
/// A description, then the first 16 hex digits of the file's SHA-256.
static FILE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[a-z0-9]+(-[a-z0-9]+)*\.[0-9a-f]{16}\.webp$").unwrap());

struct ListedImage {
    file: String,
    width: String,
    height: String,
}

pub struct ImageList {
    url_prefix: String,
    images: Vec<ListedImage>,
}

impl ImageList {
    /// A corpus without a list has no pictures.
    pub fn load(corpus: &str, path: &Path) -> Result<Self, String> {
        if !path.exists() {
            return Self::parse(corpus, HEADER);
        }
        let tsv =
            fs::read_to_string(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        Self::parse(corpus, &tsv).map_err(|e| format!("{}: {e}", path.display()))
    }

    fn parse(corpus: &str, tsv: &str) -> Result<Self, String> {
        let mut lines = tsv.lines();
        if lines.next() != Some(HEADER) {
            return Err(format!("the first line must be {HEADER:?}"));
        }
        let mut images: Vec<ListedImage> = Vec::new();
        for line in lines {
            let fields: Vec<&str> = line.split('\t').collect();
            let [file, width, height, _bytes, _source] = fields[..] else {
                return Err(format!("expected 5 columns in {line:?}"));
            };
            if !FILE_RE.is_match(file) {
                return Err(format!("{file:?} is not named <description>.<hash>.webp"));
            }
            if images.iter().any(|i| i.file == file) {
                return Err(format!("{file} is listed twice"));
            }
            images.push(ListedImage {
                file: file.to_string(),
                width: width.to_string(),
                height: height.to_string(),
            });
        }
        Ok(Self {
            url_prefix: format!("/media/books/{corpus}/"),
            images,
        })
    }

    /// Every problem with the pictures in `blocks`. `require_all` also reports
    /// listed pictures that no block shows.
    pub fn problems<'a>(
        &self,
        blocks: impl IntoIterator<Item = &'a ParsedBlock>,
        require_all: bool,
    ) -> Vec<String> {
        let mut problems = Vec::new();
        let mut shown: HashSet<String> = HashSet::new();

        for block in blocks {
            for tag in IMG_RE.find_iter(&block.text) {
                let tag = tag.as_str();
                if block.block_type != ParsedBlockType::Figure {
                    problems.push(format!("picture outside a <figure>: {tag}"));
                }
                match self.check_tag(tag) {
                    Ok(file) => {
                        shown.insert(file);
                    }
                    Err(e) => problems.push(format!("{e}: {tag}")),
                }
            }
        }

        if require_all {
            for image in &self.images {
                if !shown.contains(&image.file) {
                    problems.push(format!("{} is listed but never shown", image.file));
                }
            }
        }
        problems
    }

    fn check_tag(&self, tag: &str) -> Result<String, String> {
        let attr = |name: &str| {
            ATTR_RE
                .captures_iter(tag)
                .find(|c| &c[1] == name)
                .map(|c| c[2].trim().to_string())
                .filter(|value| !value.is_empty())
                .ok_or_else(|| format!("no {name}"))
        };
        let src = attr("src")?;
        let file = src
            .strip_prefix(&self.url_prefix)
            .ok_or_else(|| format!("src must start with {}", self.url_prefix))?;
        let listed = self
            .images
            .iter()
            .find(|i| i.file == file)
            .ok_or_else(|| format!("{file} is not in images.tsv"))?;
        attr("alt")?;
        if attr("width")? != listed.width || attr("height")? != listed.height {
            return Err(format!(
                "size must be {}x{}, as in images.tsv",
                listed.width, listed.height
            ));
        }
        Ok(file.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::parse_blocks;

    const FILE: &str = "whitsunday-island.0123456789abcdef.webp";

    fn list() -> ImageList {
        ImageList::parse("darwin3", &format!("{HEADER}\n{FILE}\t900\t400\t5\tscan")).unwrap()
    }

    fn problems(img: &str) -> Vec<String> {
        let md = format!("<figure>\n{img}\n<figcaption></figcaption>\n</figure>\n");
        list().problems(&parse_blocks(&md), true)
    }

    fn img(src: &str, rest: &str) -> String {
        format!(r#"<img src="{src}" {rest}>"#)
    }

    #[test]
    fn accepts_a_listed_picture() {
        let tag = img(
            &format!("/media/books/darwin3/{FILE}"),
            r#"alt="A ring of land" width="900" height="400""#,
        );
        assert_eq!(problems(&tag), Vec::<String>::new());
    }

    #[test]
    fn rejects_each_kind_of_bad_tag() {
        let good_src = format!("/media/books/darwin3/{FILE}");
        let size = r#"width="900" height="400""#;
        for (tag, expected) in [
            (img(&good_src, size), "no alt"),
            (img(&good_src, &format!(r#"alt=" " {size}"#)), "no alt"),
            (
                img(&good_src, r#"alt="x" width="900" height="401""#),
                "size must be 900x400",
            ),
            (img(&good_src, r#"alt="x""#), "no width"),
            (
                img("https://example.org/a.webp", r#"alt="x""#),
                "src must start with /media/books/darwin3/",
            ),
            (
                img(&format!("/media/books/darwin2/{FILE}"), r#"alt="x""#),
                "src must start with",
            ),
            (
                img("/media/books/darwin3/other.webp", r#"alt="x""#),
                "other.webp is not in images.tsv",
            ),
        ] {
            let found = problems(&tag);
            assert!(found[0].contains(expected), "{tag}: {found:?}");
        }
    }

    #[test]
    fn rejects_a_picture_outside_a_figure() {
        let tag = img(
            &format!("/media/books/darwin3/{FILE}"),
            r#"alt="x" width="900" height="400""#,
        );
        let found = list().problems(&parse_blocks(&format!("Some text {tag} and more.")), true);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].starts_with("picture outside a <figure>"));
    }

    #[test]
    fn reports_unused_pictures_only_when_asked() {
        let blocks = parse_blocks("No picture here.");
        assert_eq!(list().problems(&blocks, true).len(), 1);
        assert!(list().problems(&blocks, false).is_empty());
    }

    #[test]
    fn rejects_a_malformed_list() {
        for tsv in [
            "file\twidth",
            &format!("{HEADER}\nisland.webp\t1\t1\t1\tx"),
            &format!("{HEADER}\n{FILE}\t1\t1"),
            &format!("{HEADER}\n{FILE}\t1\t1\t1\tx\n{FILE}\t1\t1\t1\tx"),
        ] {
            assert!(ImageList::parse("darwin3", tsv).is_err(), "{tsv:?}");
        }
    }
}
