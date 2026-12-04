//! Inline quotations, rebuilt for the fabricated-quote guard.
//!
//! A stored article holds only a `span.quotation-inline` placeholder; the
//! reader fetches the passage and applies the directive's trim edits in the
//! browser (`apps/web/src/modules/quotation/quotationEdits.ts`). A saved
//! article quotation spanning one carries the quoted text, so the guard
//! needs the same text: same passage, same layer choice, same trims.
//!
//! Only the text is reproduced, not the HTML. The guard compares
//! alphanumerics, so seam spacing and where a bracket lands don't matter —
//! but which text a trim cuts and what replaces it must match `applyEdits`
//! exactly. Offsets are UTF-16 code units, as in JavaScript.

use std::sync::OnceLock;

use base64::Engine;
use regex::Regex;
use serde::Deserialize;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::corpus::SentenceKind;
use crate::modules::writing::articles::db::{SentenceRange, batch_get_sentences};
use crate::modules::writing::articles::models::BatchSentenceResponseItem;

const EDITS_VERSION: u32 = 1;
const OMISSION_MARKER: &str = "[...]";
/// Beyond this many inline quotations an article is not expanded (each
/// one is a passage fetch), so a selection spanning one is rejected.
const MAX_INLINE_QUOTATIONS: usize = 100;

#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
enum Layer {
    Translation,
    Source,
}

#[derive(Deserialize, Debug)]
struct EditPoint {
    sid: String,
    offset: usize,
}

#[derive(Deserialize, Debug)]
struct Edit {
    layer: Layer,
    from: EditPoint,
    to: EditPoint,
    exact: String,
    text: String,
    /// Absent, or a string: `isEdit` rejects `null`, which renders the
    /// passage untrimmed, so it must fail decoding here too.
    #[serde(default, deserialize_with = "present_string")]
    context: Option<String>,
}

fn present_string<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    String::deserialize(d).map(Some)
}

#[derive(Deserialize)]
struct Envelope {
    v: u32,
    e: Vec<Edit>,
}

/// `Some(vec![])` when the attribute is absent, `None` when it can't be
/// read — which renders untrimmed, as `decodeEdits` does.
fn decode_edits(attr: Option<&str>) -> Option<Vec<Edit>> {
    let Some(attr) = attr.filter(|a| !a.is_empty()) else {
        return Some(Vec::new());
    };
    let bytes = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(attr.trim_end_matches('='))
        .ok()?;
    let envelope: Envelope = serde_json::from_slice(&bytes).ok()?;
    (envelope.v == EDITS_VERSION).then_some(envelope.e)
}

/// The TS table, so offsets agree. Any other named entity stays raw here
/// while the browser decodes it in the text it sends, so such a quote
/// fails the guard rather than passing it; the corpus HTML only uses
/// these.
fn decode_entity(entity: &str) -> Result<Option<Vec<u16>>, InvalidEntity> {
    let body = &entity[1..entity.len() - 1];
    let code = if let Some(hex) = body.strip_prefix("#x").or_else(|| body.strip_prefix("#X")) {
        parse_int_prefix(hex, 16)
    } else if let Some(dec) = body.strip_prefix('#') {
        parse_int_prefix(dec, 10)
    } else {
        let named = match body {
            "amp" => "&",
            "lt" => "<",
            "gt" => ">",
            "quot" => "\"",
            "apos" => "'",
            "nbsp" => "\u{a0}",
            _ => return Ok(None),
        };
        return Ok(Some(named.encode_utf16().collect()));
    };
    // `String.fromCodePoint`: a lone surrogate is one code unit; past
    // U+10FFFF (or no digits at all) it throws.
    match code.filter(|&c| c <= 0x10FFFF) {
        Some(c) => Ok(Some(match char::from_u32(c) {
            Some(ch) => ch.encode_utf16(&mut [0; 2]).to_vec(),
            None => vec![c as u16],
        })),
        None => Err(InvalidEntity),
    }
}

/// A numeric character reference the browser cannot decode.
#[derive(Debug)]
struct InvalidEntity;

/// `Number.parseInt`: the leading run of digits in `radix`; `None` (NaN)
/// when there is none.
fn parse_int_prefix(digits: &str, radix: u32) -> Option<u32> {
    let end = digits
        .find(|c: char| !c.is_digit(radix))
        .unwrap_or(digits.len());
    if end == 0 {
        return None;
    }
    Some(u32::from_str_radix(&digits[..end], radix).unwrap_or(u32::MAX))
}

/// Text content of sentence HTML without `<sup>` footnote markers, as
/// UTF-16 — `plainText` in the TS.
fn plain_text(html: &str) -> Result<Vec<u16>, InvalidEntity> {
    static TOKEN_RE: OnceLock<Regex> = OnceLock::new();
    static TAG_RE: OnceLock<Regex> = OnceLock::new();
    static UNIT_RE: OnceLock<Regex> = OnceLock::new();
    let token_re = TOKEN_RE.get_or_init(|| Regex::new(r"<[^>]*>|[^<]+").unwrap());
    let tag_re = TAG_RE.get_or_init(|| Regex::new(r"^<\s*(/)?\s*([a-zA-Z0-9]+)").unwrap());
    let unit_re = UNIT_RE.get_or_init(|| Regex::new(r"(?s)&#?[a-zA-Z0-9]+;|.").unwrap());

    let mut text: Vec<u16> = Vec::new();
    let mut sup_depth = 0i32;
    for token in token_re.find_iter(html).map(|m| m.as_str()) {
        if token.starts_with('<') {
            if let Some(caps) = tag_re.captures(token)
                && caps[2].eq_ignore_ascii_case("sup")
            {
                sup_depth += if caps.get(1).is_some() { -1 } else { 1 };
            }
            continue;
        }
        if sup_depth > 0 {
            continue;
        }
        for unit in unit_re.find_iter(token).map(|m| m.as_str()) {
            let decoded = if unit.starts_with('&') && unit.len() > 1 {
                decode_entity(unit)?
            } else {
                None
            };
            match decoded {
                Some(units) => text.extend(units),
                None => text.extend(unit.encode_utf16()),
            }
        }
    }
    Ok(text)
}

/// A layer's sentences with footnote markers dropped — `layerSentences`.
fn strip_footnote_markers(html: &str) -> String {
    static SUP_RE: OnceLock<Regex> = OnceLock::new();
    SUP_RE
        .get_or_init(|| Regex::new(r"(?s)<sup\b[^>]*>.*?</sup>").unwrap())
        .replace_all(html, "")
        .into_owned()
}

struct Passage {
    text: Vec<u16>,
    starts: Vec<usize>,
    lengths: Vec<usize>,
    ids: Vec<String>,
}

/// Sentences' plain texts joined with `\n`.
fn build_passage(sentences: &[(String, String)]) -> Result<Passage, InvalidEntity> {
    let mut passage = Passage {
        text: Vec::new(),
        starts: Vec::new(),
        lengths: Vec::new(),
        ids: Vec::new(),
    };
    for (i, (id, html)) in sentences.iter().enumerate() {
        if i > 0 {
            passage.text.push(u16::from(b'\n'));
        }
        let plain = plain_text(html)?;
        passage.starts.push(passage.text.len());
        passage.lengths.push(plain.len());
        passage.ids.push(id.clone());
        passage.text.extend(plain);
    }
    Ok(passage)
}

fn global_offset(passage: &Passage, point: &EditPoint) -> Option<usize> {
    // Last match wins, like the TS Map built in sentence order.
    let i = passage.ids.iter().rposition(|id| *id == point.sid)?;
    (point.offset <= passage.lengths[i]).then(|| passage.starts[i] + point.offset)
}

fn find_from(haystack: &[u16], needle: &[u16], from: usize) -> Option<usize> {
    if needle.is_empty() {
        return Some(from.min(haystack.len()));
    }
    haystack
        .get(from..)?
        .windows(needle.len())
        .position(|w| w == needle)
        .map(|p| p + from)
}

fn unique_index(haystack: &[u16], needle: &[u16]) -> Option<usize> {
    let first = find_from(haystack, needle, 0)?;
    find_from(haystack, needle, first + 1)
        .is_none()
        .then_some(first)
}

struct Resolved {
    from: usize,
    to: usize,
    replacement: Vec<u16>,
}

fn resolve_edit(passage: &Passage, edit: &Edit) -> Option<Resolved> {
    let from = global_offset(passage, &edit.from);
    let to = global_offset(passage, &edit.to);
    let marker: Vec<u16> = if edit.text.is_empty() {
        OMISSION_MARKER.encode_utf16().collect()
    } else {
        format!("[{}]", edit.text).encode_utf16().collect()
    };
    let at = |from: usize, to: usize| Resolved {
        from,
        to,
        replacement: marker.clone(),
    };

    if edit.exact.is_empty() {
        if edit.text.is_empty() {
            return None;
        }
        let context: Vec<u16> = edit
            .context
            .as_deref()
            .unwrap_or("")
            .encode_utf16()
            .collect();
        if let Some(f) = from
            && Some(f) == to
            && passage.text[..f].ends_with(&context)
            && (!context.is_empty() || f == 0)
        {
            return Some(at(f, f));
        }
        if context.is_empty() {
            return None;
        }
        let point = unique_index(&passage.text, &context)? + context.len();
        return Some(at(point, point));
    }

    let exact: Vec<u16> = edit.exact.encode_utf16().collect();
    if let (Some(f), Some(t)) = (from, to)
        && f < t
        && passage.text[f..t] == exact[..]
    {
        return Some(at(f, t));
    }
    let start = unique_index(&passage.text, &exact)?;
    Some(at(start, start + exact.len()))
}

/// Every edit resolved, overlaps rejected (`resolveAll`); `None` = the
/// layer renders untrimmed.
fn resolve_all(passage: &Passage, edits: &[&Edit]) -> Option<Vec<Resolved>> {
    let mut resolved = edits
        .iter()
        .map(|e| resolve_edit(passage, e))
        .collect::<Option<Vec<_>>>()?;
    resolved.sort_by_key(|r| (r.from, r.to));
    for pair in resolved.windows(2) {
        let (prev, cur) = (&pair[0], &pair[1]);
        let both_insertions = prev.from == prev.to && cur.from == cur.to;
        if cur.from < prev.to || (cur.from == prev.to && both_insertions && cur.from == prev.from) {
            return None;
        }
    }
    Some(resolved)
}

/// The passage text with one layer's edits applied; `None` where the
/// browser fails on the passage's markup.
fn trimmed_text(sentences: &[(String, String)], edits: &[&Edit]) -> Option<String> {
    let passage = build_passage(sentences).ok()?;
    let Some(resolved) = (!edits.is_empty())
        .then(|| resolve_all(&passage, edits))
        .flatten()
    else {
        return Some(String::from_utf16_lossy(&passage.text));
    };
    let mut out: Vec<u16> = Vec::with_capacity(passage.text.len());
    let mut pos = 0;
    for r in &resolved {
        out.extend_from_slice(&passage.text[pos..r.from]);
        out.extend_from_slice(&r.replacement);
        pos = r.to;
    }
    out.extend_from_slice(&passage.text[pos..]);
    Some(String::from_utf16_lossy(&out))
}

/// The text an inline quotation shows (`InlineQuotation`): the chosen
/// layer, trimmed; `None` where it shows "quotation not found". Source
/// mode falls back to the translation for a passage without a source
/// layer.
fn quoted_text(
    item: &BatchSentenceResponseItem,
    mode: Option<&str>,
    edits_attr: Option<&str>,
) -> Option<String> {
    if item.figure_html.is_some() {
        return None;
    }
    let layer_sentences = |layer: Layer| -> Vec<(String, String)> {
        item.sentences
            .iter()
            .filter_map(|s| {
                let raw = match layer {
                    Layer::Source => s.original_html.as_deref()?,
                    Layer::Translation => s.html.as_str(),
                };
                (!raw.is_empty()).then(|| (s.id.clone(), strip_footnote_markers(raw)))
            })
            .collect()
    };
    let source = layer_sentences(Layer::Source);
    let (layer, sentences) = if mode == Some("source") && !source.is_empty() {
        (Layer::Source, source)
    } else {
        (Layer::Translation, layer_sentences(Layer::Translation))
    };
    let edits = decode_edits(edits_attr).unwrap_or_default();
    let layer_edits: Vec<&Edit> = edits.iter().filter(|e| e.layer == layer).collect();
    let text = trimmed_text(&sentences, &layer_edits)?;
    (!text.trim().is_empty()).then_some(text)
}

fn unescape_attr(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

fn escape_text(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// The article's rendered HTML with every inline quotation placeholder
/// filled with the text it shows readers; `None` when it has none.
pub async fn expand_inline_quotations(pool: &PgPool, article_html: &str) -> Option<String> {
    static SPAN_RE: OnceLock<Regex> = OnceLock::new();
    static ATTR_RE: OnceLock<Regex> = OnceLock::new();
    let span_re = SPAN_RE.get_or_init(|| Regex::new(r"<span\b([^>]*)>\s*</span>").unwrap());
    let attr_re = ATTR_RE.get_or_init(|| Regex::new(r#"([\w-]+)="([^"]*)""#).unwrap());

    if article_html.matches("quotation-inline").count() > MAX_INLINE_QUOTATIONS {
        return None;
    }

    let mut out = String::with_capacity(article_html.len());
    let mut last = 0;
    let mut expanded_any = false;
    for caps in span_re.captures_iter(article_html) {
        let attrs: std::collections::HashMap<String, String> = attr_re
            .captures_iter(&caps[1])
            .map(|a| (a[1].to_string(), unescape_attr(&a[2])))
            .collect();
        let is_inline = attrs
            .get("class")
            .is_some_and(|c| c.split_whitespace().any(|c| c == "quotation-inline"));
        if !is_inline {
            continue;
        }
        let whole = caps.get(0).unwrap();
        out.push_str(&article_html[last..whole.start()]);
        last = whole.end();
        expanded_any = true;

        let attr = |key: &str| {
            attrs
                .get(&format!("data-quotation-{key}"))
                .map(String::as_str)
        };
        let range = SentenceRange {
            start_number: attr("start").and_then(|v| v.parse().ok()).unwrap_or(0),
            end_number: attr("end").and_then(|v| v.parse().ok()),
            start_id: attr("sid").and_then(|v| v.parse::<Uuid>().ok()),
            end_id: attr("sid_end").and_then(|v| v.parse::<Uuid>().ok()),
            kind: attr("kind")
                .and_then(SentenceKind::parse)
                .unwrap_or(SentenceKind::Body),
        };
        let item = batch_get_sentences(
            pool,
            attr("book").unwrap_or_default(),
            attr("node").unwrap_or_default(),
            &range,
        )
        .await
        .ok();
        if let Some(text) = item.and_then(|i| quoted_text(&i, attr("mode"), attr("edits"))) {
            out.push_str(&escape_text(&text));
        }
    }
    out.push_str(&article_html[last..]);
    expanded_any.then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sentences(items: &[(&str, &str)]) -> Vec<(String, String)> {
        items
            .iter()
            .map(|(id, html)| (id.to_string(), html.to_string()))
            .collect()
    }

    fn edit(sid: &str, from: usize, to: usize, exact: &str, text: &str) -> Edit {
        Edit {
            layer: Layer::Translation,
            from: EditPoint {
                sid: sid.into(),
                offset: from,
            },
            to: EditPoint {
                sid: sid.into(),
                offset: to,
            },
            exact: exact.into(),
            text: text.into(),
            context: None,
        }
    }

    const PASSAGE: &[(&str, &str)] = &[
        ("s1", "In the <em>beginning</em><sup>1</sup> was the Word,"),
        ("s2", "and the Word was God."),
    ];

    #[test]
    fn untrimmed_without_edits() {
        assert_eq!(
            trimmed_text(&sentences(PASSAGE), &[]).unwrap(),
            "In the beginning was the Word,\nand the Word was God."
        );
    }

    #[test]
    fn omission_and_alteration() {
        let omit = edit("s1", 0, 7, "In the ", "");
        let alter = edit("s2", 8, 12, "Word", "Logos");
        assert_eq!(
            trimmed_text(&sentences(PASSAGE), &[&omit, &alter]).unwrap(),
            "[...]beginning was the Word,\nand the [Logos] was God."
        );
    }

    #[test]
    fn insertion_by_context() {
        let mut insert = edit("s2", 3, 3, "", "indeed");
        insert.context = Some("and".into());
        assert_eq!(
            trimmed_text(&sentences(PASSAGE), &[&insert]).unwrap(),
            "In the beginning was the Word,\nand[indeed] the Word was God."
        );
    }

    #[test]
    fn stale_offsets_fall_back_to_a_unique_exact_match() {
        let stale = edit("s1", 0, 3, "beginning", "");
        assert_eq!(
            trimmed_text(&sentences(PASSAGE), &[&stale]).unwrap(),
            "In the [...] was the Word,\nand the Word was God."
        );
    }

    #[test]
    fn unresolvable_or_overlapping_edits_render_untrimmed() {
        let ambiguous = edit("s1", 0, 1, "Word", "");
        let untrimmed = "In the beginning was the Word,\nand the Word was God.";
        assert_eq!(
            trimmed_text(&sentences(PASSAGE), &[&ambiguous]).unwrap(),
            untrimmed
        );
        let a = edit("s1", 0, 6, "In the", "");
        let b = edit("s1", 3, 10, "the beg", "");
        assert_eq!(
            trimmed_text(&sentences(PASSAGE), &[&a, &b]).unwrap(),
            untrimmed
        );
    }

    #[test]
    fn offsets_count_utf16_units_and_decoded_entities() {
        let s = sentences(&[("s1", "&#x1D11E; &amp; the rest")]);
        // 𝄞 is two UTF-16 units, &amp; one: "the" starts at offset 5.
        let cut = edit("s1", 5, 9, "the ", "");
        assert_eq!(trimmed_text(&s, &[&cut]).unwrap(), "\u{1D11E} & [...]rest");
    }

    #[test]
    fn decodes_edits_encoded_by_the_frontend() {
        // encodeEdits([{ layer: "translation", from: { sid: "s1", offset: 0 },
        //   to: { sid: "s1", offset: 7 }, exact: "In the ", text: "" }])
        let attr = "eyJ2IjoxLCJlIjpbeyJsYXllciI6InRyYW5zbGF0aW9uIiwiZnJvbSI6eyJzaWQiOiJzMSIsIm9mZnNldCI6MH0sInRvIjp7InNpZCI6InMxIiwib2Zmc2V0Ijo3fSwiZXhhY3QiOiJJbiB0aGUgIiwidGV4dCI6IiJ9XX0";
        let edits = decode_edits(Some(attr)).expect("decodes");
        assert_eq!(edits.len(), 1);
        assert_eq!(edits[0].exact, "In the ");
        assert_eq!(edits[0].to.offset, 7);
        assert!(decode_edits(None).is_some_and(|e| e.is_empty()));
        assert!(decode_edits(Some("not-base64!")).is_none());
    }

    fn encode(json: &str) -> String {
        base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(json)
    }

    #[test]
    fn null_context_fails_decoding_like_is_edit() {
        let edit = r##"{"layer":"translation","from":{"sid":"a","offset":0},"to":{"sid":"a","offset":1},"exact":"x","text":"""##;
        let absent = encode(&format!(r#"{{"v":1,"e":[{edit}}}]}}"#));
        let null = encode(&format!(r#"{{"v":1,"e":[{edit},"context":null}}]}}"#));
        assert_eq!(decode_edits(Some(&absent)).map(|e| e.len()), Some(1));
        assert!(decode_edits(Some(&null)).is_none());
    }

    #[test]
    fn numeric_entities_decode_as_string_from_code_point() {
        assert_eq!(plain_text("&#x1D11E;").unwrap().len(), 2);
        assert_eq!(plain_text("&#xD800;").unwrap(), vec![0xD800]);
        assert_eq!(plain_text("&#65abc;").unwrap(), vec![65]);
        assert_eq!(plain_text("&bogus;").unwrap().len(), "&bogus;".len());
        assert!(plain_text("&#x110000;").is_err());
        assert!(plain_text("&#xZZ;").is_err());
        assert!(trimmed_text(&sentences(&[("a", "bad &#xZZ;")]), &[]).is_none());
    }
}
