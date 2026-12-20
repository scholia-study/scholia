//! The curated bibliography (`assets/links/external/bibliography.yaml`) and the
//! `sources` rows it keeps in step for external references.

use std::collections::BTreeMap;

use dataduct::seed::SYSTEM_USER_ID;
use serde::Deserialize;
use sqlx::{FromRow, Postgres, Transaction};
use uuid::Uuid;

use crate::Error;
use crate::file::{Pages, check_len};

// The API's limits on the same fields.
const YEARS: std::ops::RangeInclusive<i16> = -3000..=2100;
const MAX_PAGE: i32 = 999_999;
const MAX_ISBNS: usize = 5;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bibliography {
    #[serde(default)]
    persons: BTreeMap<String, Person>,
    sources: BTreeMap<String, Source>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Person {
    name: String,
    sort_name: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Source {
    #[serde(rename = "type")]
    source_type: SourceType,
    title: String,
    title_display: Option<String>,
    year: Option<i16>,
    original_year: Option<i16>,
    original_year_circa: Option<bool>,
    publisher: Option<String>,
    place: Option<String>,
    edition: Option<String>,
    volume: Option<String>,
    journal: Option<String>,
    isbn: Option<Vec<String>>,
    doi: Option<String>,
    url: Option<String>,
    pages: Option<Pages>,
    /// Key of the source this one is part of.
    parent: Option<String>,
    persons: Option<Vec<Credit>>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Credit {
    person: String,
    role: Role,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum SourceType {
    Book,
    Article,
    Chapter,
    Journal,
    Web,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Role {
    Author,
    Editor,
    Translator,
    Contributor,
}

impl SourceType {
    fn as_str(self) -> &'static str {
        match self {
            Self::Book => "book",
            Self::Article => "article",
            Self::Chapter => "chapter",
            Self::Journal => "journal",
            Self::Web => "web",
        }
    }
}

impl Role {
    fn as_str(self) -> &'static str {
        match self {
            Self::Author => "author",
            Self::Editor => "editor",
            Self::Translator => "translator",
            Self::Contributor => "contributor",
        }
    }
}

impl Source {
    fn check(&self) -> Result<(), String> {
        if self.title.trim().is_empty() {
            return Err("title is empty".into());
        }
        for (field, value, max) in [
            ("title", Some(&self.title), 500),
            ("title_display", self.title_display.as_ref(), 500),
            ("publisher", self.publisher.as_ref(), 255),
            ("place", self.place.as_ref(), 255),
            ("journal", self.journal.as_ref(), 255),
            ("edition", self.edition.as_ref(), 100),
            ("volume", self.volume.as_ref(), 50),
            ("doi", self.doi.as_ref(), 255),
            ("url", self.url.as_ref(), 2_048),
        ] {
            if let Some(value) = value {
                check_len(field, value, max)?;
            }
        }
        for (field, value) in [("doi", &self.doi), ("url", &self.url)] {
            if let Some(value) = value
                && has_foreign_scheme(value)
            {
                return Err(format!("{field} must be an http(s) address"));
            }
        }
        for year in [self.year, self.original_year].into_iter().flatten() {
            if !YEARS.contains(&year) {
                return Err(format!("year {year} is out of range"));
            }
        }
        if let Some(isbn) = &self.isbn {
            if isbn.len() > MAX_ISBNS {
                return Err(format!("more than {MAX_ISBNS} ISBNs"));
            }
            for value in isbn {
                check_len("isbn", value, 17)?;
            }
        }
        if let Some(pages) = self.pages {
            pages.check(MAX_PAGE)?;
        }
        match (self.source_type, &self.parent) {
            (SourceType::Chapter, None) => Err("a chapter needs a parent".into()),
            (SourceType::Web, Some(_)) => Err("a web source cannot have a parent".into()),
            _ => Ok(()),
        }
    }
}

/// A bare DOI has no scheme and is fine, as in the API.
fn has_foreign_scheme(value: &str) -> bool {
    value.split_once(':').is_some_and(|(scheme, _)| {
        scheme.starts_with(|c: char| c.is_ascii_alphabetic())
            && scheme
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c))
            && !scheme.eq_ignore_ascii_case("http")
            && !scheme.eq_ignore_ascii_case("https")
    })
}

impl Bibliography {
    pub fn parse(yaml: &str) -> Result<Self, serde_yaml::Error> {
        // Typed maps let a repeated key win silently; `Value` refuses it.
        let _: serde_yaml::Value = serde_yaml::from_str(yaml)?;
        serde_yaml::from_str(yaml)
    }

    /// The source and the sources it is part of, outermost first, all checked.
    fn chain(&self, key: &str) -> Result<Vec<(&str, &Source)>, String> {
        let mut chain: Vec<(&str, &Source)> = Vec::new();
        let mut next = Some(key);
        while let Some(key) = next {
            let (key, source) = self
                .sources
                .get_key_value(key)
                .ok_or_else(|| format!("source {key} is not in the bibliography"))?;
            if chain.iter().any(|(seen, _)| seen == key) {
                return Err(format!("source {key} is part of itself"));
            }
            source.check().map_err(|e| format!("source {key}: {e}"))?;
            for credit in source.persons.iter().flatten() {
                let person = self.persons.get(&credit.person).ok_or_else(|| {
                    format!(
                        "source {key}: person {} is not in the bibliography",
                        credit.person
                    )
                })?;
                if person.name.trim().is_empty() {
                    return Err(format!("person {}: name is empty", credit.person));
                }
                check_len("name", &person.name, 255)?;
                check_len(
                    "sort_name",
                    person.sort_name.as_deref().unwrap_or_default(),
                    255,
                )?;
            }
            chain.push((key, source));
            next = source.parent.as_deref();
        }
        chain.reverse();
        Ok(chain)
    }

    /// Brings the source, its parents and its persons into the database and
    /// returns the source's id.
    pub async fn sync(&self, tx: &mut Transaction<'_, Postgres>, key: &str) -> Result<Uuid, Error> {
        let mut parent = None;
        for (key, source) in self.chain(key)? {
            parent = Some(self.sync_source(tx, key, source, parent).await?);
        }
        Ok(parent.expect("a chain holds at least its own source"))
    }

    async fn sync_source(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        key: &str,
        source: &Source,
        parent: Option<Uuid>,
    ) -> Result<Uuid, Error> {
        let wanted = Columns::from_entry(source, parent);
        let (id, adopted) = match find(tx, key, &wanted).await? {
            Found::None => {
                let id = insert(tx, key, &wanted).await?;
                println!("new source {key}: {}", source.title);
                self.sync_persons(tx, id, source).await?;
                return Ok(id);
            }
            Found::Keyed(id) => (id, false),
            Found::Unkeyed(id) => (id, true),
        };
        refuse_hosted(tx, key, id).await?;

        let stored: Columns = sqlx::query_as(
            "SELECT source_type::text, title, title_display, publication_year, original_year,
                    original_year_circa, publisher, publication_place, edition, volume,
                    journal_name, isbn, doi, url, page_start, page_end, parent_source_id
             FROM sources WHERE id = $1",
        )
        .bind(id)
        .fetch_one(&mut **tx)
        .await?;
        let mut changed = wanted.changes(&stored);
        if adopted || !changed.is_empty() {
            update(tx, id, key, &wanted).await?;
        }
        if self.sync_persons(tx, id, source).await? {
            changed.push("persons");
        }

        let changes = if changed.is_empty() {
            "no fields changed".to_string()
        } else {
            format!("changed {}", changed.join(", "))
        };
        if adopted {
            eprintln!(
                "warning: source {key} re-uses an existing source, {id} \"{}\" ({changes})",
                stored.title.unwrap_or_default()
            );
        } else if !changed.is_empty() {
            println!("updated source {key}: {changes}");
        }
        Ok(id)
    }

    /// Returns whether the source's credits changed. An entry that lists no
    /// persons leaves them alone.
    async fn sync_persons(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        source_id: Uuid,
        source: &Source,
    ) -> Result<bool, Error> {
        let Some(credits) = &source.persons else {
            return Ok(false);
        };
        let mut wanted: Vec<(Uuid, String, i16)> = Vec::with_capacity(credits.len());
        for (position, credit) in credits.iter().enumerate() {
            let person = person_id(tx, &self.persons[&credit.person]).await?;
            wanted.push((
                person,
                credit.role.as_str().to_string(),
                i16::try_from(position)?,
            ));
        }
        let stored: Vec<(Uuid, String, i16)> = sqlx::query_as(
            "SELECT person_id, role::text, position FROM source_persons
             WHERE source_id = $1 ORDER BY position, role, person_id",
        )
        .bind(source_id)
        .fetch_all(&mut **tx)
        .await?;
        if stored == wanted {
            return Ok(false);
        }
        sqlx::query("DELETE FROM source_persons WHERE source_id = $1")
            .bind(source_id)
            .execute(&mut **tx)
            .await?;
        for (person, role, position) in &wanted {
            sqlx::query(
                "INSERT INTO source_persons (source_id, person_id, role, position)
                 VALUES ($1, $2, $3::source_person_role, $4)",
            )
            .bind(source_id)
            .bind(person)
            .bind(role)
            .bind(position)
            .execute(&mut **tx)
            .await?;
        }
        Ok(true)
    }
}

/// The `sources` columns an entry controls. `None` in an entry means the
/// YAML does not mention the field, so the stored value stands.
#[derive(Debug, Default, PartialEq, FromRow)]
struct Columns {
    source_type: Option<String>,
    title: Option<String>,
    title_display: Option<String>,
    publication_year: Option<i16>,
    original_year: Option<i16>,
    original_year_circa: Option<bool>,
    publisher: Option<String>,
    publication_place: Option<String>,
    edition: Option<String>,
    volume: Option<String>,
    journal_name: Option<String>,
    isbn: Option<Vec<String>>,
    doi: Option<String>,
    url: Option<String>,
    page_start: Option<i32>,
    page_end: Option<i32>,
    parent_source_id: Option<Uuid>,
}

impl Columns {
    fn from_entry(source: &Source, parent: Option<Uuid>) -> Self {
        Self {
            source_type: Some(source.source_type.as_str().to_string()),
            title: Some(source.title.trim().to_string()),
            title_display: source.title_display.clone(),
            publication_year: source.year,
            original_year: source.original_year,
            original_year_circa: source.original_year_circa,
            publisher: source.publisher.clone(),
            publication_place: source.place.clone(),
            edition: source.edition.clone(),
            volume: source.volume.clone(),
            journal_name: source.journal.clone(),
            isbn: source.isbn.clone(),
            doi: source.doi.clone(),
            url: source.url.clone(),
            page_start: source.pages.map(|p| p.start),
            page_end: source.pages.and_then(|p| p.end),
            parent_source_id: parent,
        }
    }

    fn changes(&self, stored: &Self) -> Vec<&'static str> {
        fn differs<T: PartialEq>(wanted: &Option<T>, stored: &Option<T>) -> bool {
            wanted.is_some() && wanted != stored
        }
        [
            ("type", differs(&self.source_type, &stored.source_type)),
            ("title", differs(&self.title, &stored.title)),
            (
                "title_display",
                differs(&self.title_display, &stored.title_display),
            ),
            (
                "year",
                differs(&self.publication_year, &stored.publication_year),
            ),
            (
                "original_year",
                differs(&self.original_year, &stored.original_year),
            ),
            (
                "original_year_circa",
                differs(&self.original_year_circa, &stored.original_year_circa),
            ),
            ("publisher", differs(&self.publisher, &stored.publisher)),
            (
                "place",
                differs(&self.publication_place, &stored.publication_place),
            ),
            ("edition", differs(&self.edition, &stored.edition)),
            ("volume", differs(&self.volume, &stored.volume)),
            ("journal", differs(&self.journal_name, &stored.journal_name)),
            ("isbn", differs(&self.isbn, &stored.isbn)),
            ("doi", differs(&self.doi, &stored.doi)),
            ("url", differs(&self.url, &stored.url)),
            (
                "pages",
                differs(&self.page_start, &stored.page_start)
                    || (self.page_start.is_some() && self.page_end != stored.page_end),
            ),
            (
                "parent",
                differs(&self.parent_source_id, &stored.parent_source_id),
            ),
        ]
        .into_iter()
        .filter_map(|(name, changed)| changed.then_some(name))
        .collect()
    }
}

enum Found {
    None,
    Keyed(Uuid),
    Unkeyed(Uuid),
}

async fn find(
    tx: &mut Transaction<'_, Postgres>,
    key: &str,
    wanted: &Columns,
) -> Result<Found, Error> {
    let keyed: Option<Uuid> = sqlx::query_scalar("SELECT id FROM sources WHERE import_key = $1")
        .bind(key)
        .fetch_optional(&mut **tx)
        .await?;
    if let Some(id) = keyed {
        return Ok(Found::Keyed(id));
    }
    let same: Vec<(Uuid, Option<String>)> = sqlx::query_as(
        "SELECT id, import_key FROM sources
         WHERE title = $1 AND source_type = $2::source_type
           AND publication_year IS NOT DISTINCT FROM $3",
    )
    .bind(&wanted.title)
    .bind(&wanted.source_type)
    .bind(wanted.publication_year)
    .fetch_all(&mut **tx)
    .await?;
    match same.as_slice() {
        [] => Ok(Found::None),
        [(id, None)] => Ok(Found::Unkeyed(*id)),
        [(id, Some(other))] => Err(format!(
            "source {key}: {id} has the same title, type and year but belongs to key {other}"
        )
        .into()),
        several => Err(format!(
            "source {key}: {} existing sources have the same title, type and year ({})",
            several.len(),
            several
                .iter()
                .map(|(id, _)| id.to_string())
                .collect::<Vec<_>>()
                .join(", ")
        )
        .into()),
    }
}

async fn refuse_hosted(
    tx: &mut Transaction<'_, Postgres>,
    key: &str,
    id: Uuid,
) -> Result<(), Error> {
    let hosted: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM books WHERE source_id = $1)
             OR EXISTS (SELECT 1 FROM toc_nodes WHERE source_id = $1)",
    )
    .bind(id)
    .fetch_one(&mut **tx)
    .await?;
    if hosted {
        return Err(format!(
            "source {key} is a text on Scholia ({id}); cite it from assets/links/internal"
        )
        .into());
    }
    Ok(())
}

async fn insert(
    tx: &mut Transaction<'_, Postgres>,
    key: &str,
    wanted: &Columns,
) -> Result<Uuid, Error> {
    Ok(sqlx::query_scalar(
        "INSERT INTO sources (
             import_key, source_type, title, title_display, publication_year, original_year,
             original_year_circa, publisher, publication_place, edition, volume, journal_name,
             isbn, doi, url, page_start, page_end, parent_source_id, protected, created_by
         ) VALUES (
             $1, $2::source_type, $3, $4, $5, $6, COALESCE($7, false), $8, $9, $10, $11, $12,
             $13, $14, $15, $16, $17, $18, true, $19
         )
         RETURNING id",
    )
    .bind(key)
    .bind(&wanted.source_type)
    .bind(&wanted.title)
    .bind(&wanted.title_display)
    .bind(wanted.publication_year)
    .bind(wanted.original_year)
    .bind(wanted.original_year_circa)
    .bind(&wanted.publisher)
    .bind(&wanted.publication_place)
    .bind(&wanted.edition)
    .bind(&wanted.volume)
    .bind(&wanted.journal_name)
    .bind(&wanted.isbn)
    .bind(&wanted.doi)
    .bind(&wanted.url)
    .bind(wanted.page_start)
    .bind(wanted.page_end)
    .bind(wanted.parent_source_id)
    .bind(SYSTEM_USER_ID)
    .fetch_one(&mut **tx)
    .await?)
}

async fn update(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    key: &str,
    wanted: &Columns,
) -> Result<(), Error> {
    sqlx::query(
        "UPDATE sources SET
             import_key = $2,
             source_type = $3::source_type,
             title = $4,
             title_display = COALESCE($5, title_display),
             publication_year = COALESCE($6, publication_year),
             original_year = COALESCE($7, original_year),
             original_year_circa = COALESCE($8, original_year_circa),
             publisher = COALESCE($9, publisher),
             publication_place = COALESCE($10, publication_place),
             edition = COALESCE($11, edition),
             volume = COALESCE($12, volume),
             journal_name = COALESCE($13, journal_name),
             isbn = COALESCE($14, isbn),
             doi = COALESCE($15, doi),
             url = COALESCE($16, url),
             page_start = COALESCE($17, page_start),
             page_end = CASE WHEN $17 IS NULL THEN page_end ELSE $18 END,
             parent_source_id = COALESCE($19, parent_source_id)
         WHERE id = $1",
    )
    .bind(id)
    .bind(key)
    .bind(&wanted.source_type)
    .bind(&wanted.title)
    .bind(&wanted.title_display)
    .bind(wanted.publication_year)
    .bind(wanted.original_year)
    .bind(wanted.original_year_circa)
    .bind(&wanted.publisher)
    .bind(&wanted.publication_place)
    .bind(&wanted.edition)
    .bind(&wanted.volume)
    .bind(&wanted.journal_name)
    .bind(&wanted.isbn)
    .bind(&wanted.doi)
    .bind(&wanted.url)
    .bind(wanted.page_start)
    .bind(wanted.page_end)
    .bind(wanted.parent_source_id)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

async fn person_id(tx: &mut Transaction<'_, Postgres>, person: &Person) -> Result<Uuid, Error> {
    let name = person.name.trim();
    let existing: Option<Uuid> = sqlx::query_scalar("SELECT id FROM persons WHERE name = $1")
        .bind(name)
        .fetch_optional(&mut **tx)
        .await?;
    if let Some(id) = existing {
        return Ok(id);
    }
    println!("new person: {name}");
    Ok(sqlx::query_scalar(
        "INSERT INTO persons (name, sort_name, protected, created_by)
         VALUES ($1, $2, true, $3) RETURNING id",
    )
    .bind(name)
    .bind(&person.sort_name)
    .bind(SYSTEM_USER_ID)
    .fetch_one(&mut **tx)
    .await?)
}

#[cfg(test)]
mod tests {
    use super::*;

    const BIBLIOGRAPHY: &str = r#"
persons:
  ada: { name: Ada Example, sort_name: "Example, Ada" }
sources:
  volume: { type: book, title: Collected Studies, year: 1990 }
  study:
    type: chapter
    title: A Study
    year: 1990
    parent: volume
    persons: [{ person: ada, role: author }]
"#;

    fn chain_of(yaml: &str, key: &str) -> Result<Vec<String>, String> {
        let bibliography = Bibliography::parse(yaml).unwrap();
        let chain = bibliography.chain(key)?;
        Ok(chain.iter().map(|(key, _)| key.to_string()).collect())
    }

    #[test]
    fn parents_come_before_their_parts() {
        assert_eq!(
            chain_of(BIBLIOGRAPHY, "study").unwrap(),
            ["volume", "study"]
        );
    }

    #[test]
    fn unknown_keys_are_refused() {
        assert!(chain_of(BIBLIOGRAPHY, "missing").is_err());
        let no_person = BIBLIOGRAPHY.replace("person: ada", "person: bob");
        assert!(chain_of(&no_person, "study").is_err());
        let no_parent = BIBLIOGRAPHY.replace("parent: volume", "parent: other");
        assert!(chain_of(&no_parent, "study").is_err());
    }

    #[test]
    fn a_source_cannot_contain_itself() {
        let cycle = BIBLIOGRAPHY.replace("parent: volume", "parent: study");
        assert!(chain_of(&cycle, "study").is_err());
    }

    #[test]
    fn a_chapter_needs_a_parent() {
        let orphan = BIBLIOGRAPHY.replace("    parent: volume\n", "");
        assert!(chain_of(&orphan, "study").is_err());
    }

    #[test]
    fn repeated_keys_are_refused() {
        let repeated = format!("{BIBLIOGRAPHY}  volume: {{ type: book, title: Other }}\n");
        assert!(Bibliography::parse(&repeated).is_err());
    }

    #[test]
    fn only_fields_the_entry_gives_count_as_changes() {
        let stored = Columns {
            title: Some("Old".into()),
            publisher: Some("Press".into()),
            ..Default::default()
        };
        let wanted = Columns {
            title: Some("New".into()),
            ..Default::default()
        };
        assert_eq!(wanted.changes(&stored), ["title"]);
    }

    #[test]
    fn a_page_range_is_replaced_whole() {
        let stored = Columns {
            page_start: Some(10),
            page_end: Some(20),
            ..Default::default()
        };
        let single = Columns {
            page_start: Some(10),
            ..Default::default()
        };
        assert_eq!(single.changes(&stored), ["pages"]);
        assert!(Columns::default().changes(&stored).is_empty());
    }

    #[test]
    fn addresses_are_web_addresses_or_bare_dois() {
        assert!(!has_foreign_scheme("10.1000/182"));
        assert!(!has_foreign_scheme("https://doi.org/10.1000/182"));
        assert!(has_foreign_scheme("javascript:alert(1)"));
    }
}
