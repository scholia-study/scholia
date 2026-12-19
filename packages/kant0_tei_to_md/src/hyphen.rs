//! Line-end hyphen decisions. A hyphen at a line end is joined by rule when
//! the next line continues in lower case and kept when it continues with a
//! capital. Each decision is tested against the words the source itself
//! prints unhyphenated (this TEI and the kant1 `md_reviewed` layer, after a
//! coarse spelling normalisation); a decision neither confirms needs a row
//! in `hyphen_rulings.tsv`.

use std::collections::{BTreeMap, HashSet};

use crate::Result;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    Join,
    Keep,
    Space,
}

impl Decision {
    pub fn parse(s: &str) -> Result<Decision> {
        match s {
            "join" => Ok(Decision::Join),
            "keep" => Ok(Decision::Keep),
            "space" => Ok(Decision::Space),
            other => Err(format!("unknown hyphen decision {other:?}")),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Decision::Join => "join",
            Decision::Keep => "keep",
            Decision::Space => "space",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Ruling {
    pub decision: Decision,
    pub reading: String,
    pub status: String,
    pub reason: String,
}

#[derive(Debug, Default)]
pub struct Rulings {
    pub rows: BTreeMap<(String, String, String), Ruling>,
}

impl Rulings {
    pub fn parse(tsv: &str) -> Result<Rulings> {
        let mut rows = BTreeMap::new();
        for line in tsv.lines() {
            if line.trim().is_empty() || line.starts_with('#') || line.starts_with("facs\t") {
                continue;
            }
            let f: Vec<&str> = line.split('\t').collect();
            if f.len() < 7 {
                return Err(format!("malformed hyphen ruling: {line}"));
            }
            let key = (f[0].to_string(), f[2].to_string(), f[3].to_string());
            let ruling = Ruling {
                decision: Decision::parse(f[4])?,
                reading: f[5].to_string(),
                status: f[6].to_string(),
                reason: f.get(7).copied().unwrap_or("").to_string(),
            };
            if !matches!(ruling.status.as_str(), "proposed" | "approved") {
                return Err(format!("unknown hyphen ruling status in {line}"));
            }
            rows.insert(key, ruling);
        }
        Ok(Rulings { rows })
    }

    pub fn to_tsv(&self, labels: &BTreeMap<String, String>) -> String {
        let mut out = String::from("facs\tpage\tleft\tright\tdecision\treading\tstatus\treason\n");
        for ((facs, left, right), r) in &self.rows {
            let page = labels.get(facs).map_or("", String::as_str);
            out.push_str(&format!(
                "{facs}\t{page}\t{left}\t{right}\t{}\t{}\t{}\t{}\n",
                r.decision.name(),
                r.reading,
                r.status,
                r.reason
            ));
        }
        out
    }
}

#[derive(Debug, Default)]
pub struct Oracle {
    words: HashSet<String>,
}

pub fn normalise(word: &str) -> String {
    let mut out = String::with_capacity(word.len());
    for c in word.chars() {
        let c = match c {
            'ſ' => 's',
            'ß' => 's',
            'ä' | 'Ä' => 'a',
            'ö' | 'Ö' => 'o',
            'ü' | 'Ü' => 'u',
            'ꝛ' => 'r',
            'y' | 'Y' => 'i',
            'c' | 'C' => 'k',
            '\u{0364}' | '’' | '\'' | '[' | ']' => continue,
            c => c.to_ascii_lowercase(),
        };
        if out.ends_with(c) && c.is_alphabetic() {
            continue;
        }
        out.push(c);
    }
    out.replace("th", "t")
}

fn is_word_char(c: char) -> bool {
    c.is_alphabetic() || matches!(c, '\u{0364}' | '[' | ']')
}

pub fn words_of(text: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut current = String::new();
    for c in text.chars() {
        if is_word_char(c) || (c == '-' && !current.is_empty()) {
            current.push(c);
        } else if !current.is_empty() {
            words.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        words.push(current);
    }
    words
        .into_iter()
        .map(|w| w.trim_end_matches('-').to_string())
        .filter(|w| !w.is_empty())
        .collect()
}

impl Oracle {
    pub fn add_text(&mut self, text: &str) {
        for word in words_of(text) {
            self.words.insert(normalise(&word));
            if word.contains('-') {
                for part in word.split('-').filter(|p| !p.is_empty()) {
                    self.words.insert(normalise(part));
                }
            }
        }
    }

    pub fn add_pieces(&mut self, pieces: &[crate::source::Piece]) {
        use crate::source::Piece;
        let mut flat = String::new();
        for p in pieces {
            match p {
                Piece::Text(t) => flat.push_str(t),
                Piece::Lb => flat.push('\u{1}'),
                _ => flat.push(' '),
            }
        }
        let chars: Vec<char> = flat.chars().collect();
        let mut i = 0;
        let mut skip_next = false;
        while i < chars.len() {
            if !is_word_char(chars[i]) {
                i += 1;
                continue;
            }
            let start = i;
            while i < chars.len() && (is_word_char(chars[i]) || chars[i] == '-') {
                i += 1;
            }
            let token: String = chars[start..i].iter().collect();
            let ends_line_hyphen = token.ends_with('-') && chars.get(i) == Some(&'\u{1}');
            let word = token.trim_end_matches('-');
            if !ends_line_hyphen && !skip_next && !word.is_empty() {
                self.add_text(word);
            }
            skip_next = ends_line_hyphen;
        }
    }

    pub fn contains(&self, word: &str) -> bool {
        self.words.contains(&normalise(word))
    }

    pub fn len(&self) -> usize {
        self.words.len()
    }

    pub fn is_empty(&self) -> bool {
        self.words.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Case {
    pub facs: String,
    pub left: String,
    pub right: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Via {
    Ruling,
    Oracle,
}

pub fn default_decision(right: &str) -> Decision {
    if matches!(right, "und" | "oder") {
        Decision::Space
    } else if right.chars().next().is_some_and(char::is_uppercase) {
        Decision::Keep
    } else {
        Decision::Join
    }
}

pub fn reading(decision: Decision, left: &str, right: &str) -> String {
    let stem = left.trim_end_matches('-');
    match decision {
        Decision::Join => format!("{stem}{right}"),
        Decision::Keep => format!("{stem}-{right}"),
        Decision::Space => format!("{stem}- {right}"),
    }
}

pub enum Outcome {
    Settled(Decision, Via),
    Unsettled(Decision),
}

pub fn decide(oracle: &Oracle, rulings: &Rulings, case: &Case) -> Outcome {
    let key = (case.facs.clone(), case.left.clone(), case.right.clone());
    if let Some(r) = rulings.rows.get(&key) {
        return Outcome::Settled(r.decision, Via::Ruling);
    }
    let rule = default_decision(&case.right);
    let stem = case.left.trim_end_matches('-');
    match rule {
        Decision::Join if oracle.contains(&format!("{stem}{}", case.right)) => {
            Outcome::Settled(Decision::Join, Via::Oracle)
        }
        Decision::Keep
            if oracle.contains(&format!("{stem}{}", case.right))
                && oracle.contains(stem)
                && oracle.contains(&case.right) =>
        {
            Outcome::Unsettled(rule)
        }
        _ => Outcome::Unsettled(rule),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn case(left: &str, right: &str) -> Case {
        Case {
            facs: "f0001".into(),
            left: left.into(),
            right: right.into(),
        }
    }

    #[test]
    fn a_lower_case_continuation_joins_when_the_source_prints_the_word() {
        let mut o = Oracle::default();
        o.add_text("die Erfahrung, ſehr wol");
        let rulings = Rulings::default();
        assert!(matches!(
            decide(&o, &rulings, &case("Erfah-", "rung")),
            Outcome::Settled(Decision::Join, Via::Oracle)
        ));
        assert!(matches!(
            decide(&o, &rulings, &case("Foo-", "bar")),
            Outcome::Unsettled(Decision::Join)
        ));
    }

    #[test]
    fn a_capital_continuation_keeps_the_hyphen_until_ruled() {
        let o = Oracle::default();
        assert!(matches!(
            decide(&o, &Rulings::default(), &case("tal-", "Philoſophie")),
            Outcome::Unsettled(Decision::Keep)
        ));
    }

    #[test]
    fn a_suspended_hyphen_keeps_the_space() {
        assert_eq!(default_decision("und"), Decision::Space);
    }

    #[test]
    fn spelling_normalisation_folds_long_s_umlaut_and_doubling() {
        assert_eq!(normalise("Erkentniß"), normalise("Erkenntniß"));
        assert_eq!(normalise("Gemüͤth"), normalise("Gemut"));
    }

    #[test]
    fn rulings_round_trip() {
        let tsv = "facs\tpage\tleft\tright\tdecision\treading\tstatus\treason\nf0001\tA1\tfoo-\tbar\tkeep\tfoo-bar\tproposed\t\n";
        let r = Rulings::parse(tsv).unwrap();
        assert_eq!(r.rows.len(), 1);
        let back = r.to_tsv(&BTreeMap::from([("f0001".into(), "A1".into())]));
        assert_eq!(back, tsv);
    }
}
