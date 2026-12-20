//! Page labels. A TEI page break with a printed `n` is labelled by it; the
//! thirty-three without one are listed in `page_numbers.tsv`.

use std::collections::BTreeMap;

use crate::Result;
use crate::source::PbRef;

#[derive(Debug, Clone)]
pub struct Row {
    pub label: String,
    pub status: String,
    pub first_words: String,
}

#[derive(Debug, Default)]
pub struct Pages {
    pub rows: BTreeMap<String, Row>,
}

pub fn roman(mut n: u32) -> String {
    let table = [
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ];
    let mut s = String::new();
    for (value, text) in table {
        while n >= value {
            s.push_str(text);
            n -= value;
        }
    }
    s
}

impl Pages {
    pub fn parse(tsv: &str) -> Result<Pages> {
        let mut rows = BTreeMap::new();
        for line in tsv.lines() {
            if line.trim().is_empty() || line.starts_with("facs\t") {
                continue;
            }
            let f: Vec<&str> = line.split('\t').collect();
            if f.len() < 4 {
                return Err(format!("malformed page row: {line}"));
            }
            if !matches!(f[2], "derived" | "unnumbered") {
                return Err(format!("unknown page status in {line}"));
            }
            rows.insert(
                f[0].to_string(),
                Row {
                    label: f[1].to_string(),
                    status: f[2].to_string(),
                    first_words: f[3].to_string(),
                },
            );
        }
        Ok(Pages { rows })
    }

    pub fn to_tsv(&self) -> String {
        let mut out = String::from("facs\tlabel\tstatus\tfirst_words\n");
        for (facs, r) in &self.rows {
            out.push_str(&format!(
                "{facs}\t{}\t{}\t{}\n",
                r.label, r.status, r.first_words
            ));
        }
        out
    }

    pub fn label_for(&self, pb: &PbRef) -> Result<Option<String>> {
        if let Some(n) = &pb.n {
            return Ok(Some(n.clone()));
        }
        match self.rows.get(&pb.facs) {
            Some(r) if r.status == "derived" && !r.label.is_empty() => Ok(Some(r.label.clone())),
            Some(_) => Ok(None),
            None => Err(format!(
                "unnumbered page {} has no row in page_numbers.tsv",
                pb.facs
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roman_numerals() {
        assert_eq!(roman(7), "VII");
        assert_eq!(roman(22), "XXII");
        assert_eq!(roman(24), "XXIV");
    }
}
