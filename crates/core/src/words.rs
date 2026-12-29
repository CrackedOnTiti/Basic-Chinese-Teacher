//! The word list and each word's progress.

use std::collections::HashMap;

use chrono::NaiveDate;
use rusqlite::{Connection, OptionalExtension, Row, params};
use serde::Serialize;

use crate::schedule::Progress;
use crate::{Result, pinyin};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Word {
    pub hanzi: String,
    pub pinyin: String,
    pub meaning: String,
    pub lesson: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ListedWord {
    #[serde(flatten)]
    pub word: Word,
    /// None when the word was never shown.
    pub level: Option<u8>,
    pub due: Option<NaiveDate>,
}

/// Every word, in course order.
pub fn all(conn: &Connection) -> Result<Vec<Word>> {
    let mut q = conn.prepare("SELECT hanzi, pinyin, meaning, lesson FROM words ORDER BY pos")?;
    let rows = q.query_map([], |r| {
        Ok(Word {
            hanzi: r.get(0)?,
            pinyin: r.get(1)?,
            meaning: r.get(2)?,
            lesson: r.get(3)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// Words matching a search in characters, English or pinyin. An empty search matches everything.
pub fn search(
    conn: &Connection,
    text: &str,
    exam: Option<NaiveDate>,
    today: NaiveDate,
) -> Result<Vec<ListedWord>> {
    let progress = all_progress(conn)?;
    let text = text.trim();
    let english = text.to_lowercase();
    let py = pinyin::query(text);
    let matches = |w: &Word| {
        text.is_empty()
            || w.hanzi.contains(text)
            || w.meaning.to_lowercase().contains(&english)
            || (!py.is_empty() && pinyin::toneless(&w.pinyin).starts_with(&py))
    };
    Ok(all(conn)?
        .into_iter()
        .filter(matches)
        .map(|word| {
            let p = progress.get(&word.hanzi);
            ListedWord {
                level: p.map(|p| p.level),
                due: p.and_then(|p| p.due(exam, today)),
                word,
            }
        })
        .collect())
}

fn read_progress(r: &Row) -> rusqlite::Result<(String, Progress)> {
    Ok((
        r.get(0)?,
        Progress {
            level: r.get(1)?,
            reviewed_on: date(r, 2)?.unwrap_or_default(),
            raised_on: date(r, 3)?,
            introduced_on: date(r, 4)?,
            pending: r.get(5)?,
        },
    ))
}

fn date(r: &Row, column: usize) -> rusqlite::Result<Option<NaiveDate>> {
    let text: Option<String> = r.get(column)?;
    text.map(|t| {
        t.parse().map_err(|e| {
            rusqlite::Error::FromSqlConversionFailure(
                column,
                rusqlite::types::Type::Text,
                Box::new(e),
            )
        })
    })
    .transpose()
}

const PROGRESS: &str =
    "SELECT hanzi, level, reviewed_on, raised_on, introduced_on, pending FROM word_progress";

pub fn progress(conn: &Connection, hanzi: &str) -> Result<Option<Progress>> {
    let sql = format!("{PROGRESS} WHERE hanzi = ?1");
    let row = conn.query_row(&sql, [hanzi], read_progress).optional()?;
    Ok(row.map(|(_, p)| p))
}

/// Progress by word, for every word that was shown at least once.
pub fn all_progress(conn: &Connection) -> Result<HashMap<String, Progress>> {
    let mut q = conn.prepare(PROGRESS)?;
    let rows = q.query_map([], read_progress)?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

pub fn save_progress(conn: &Connection, hanzi: &str, p: &Progress) -> Result<()> {
    conn.execute(
        "INSERT OR REPLACE INTO word_progress
             (hanzi, level, reviewed_on, raised_on, introduced_on, pending)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            hanzi,
            p.level,
            p.reviewed_on.to_string(),
            p.raised_on.map(|d| d.to_string()),
            p.introduced_on.map(|d| d.to_string()),
            p.pending
        ],
    )?;
    Ok(())
}
