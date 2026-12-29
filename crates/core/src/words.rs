//! The word list and each word's progress.

use chrono::NaiveDate;
use rusqlite::Connection;
use serde::Serialize;

use crate::progress::Deck;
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
    let progress = Deck::Words.all(conn)?;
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
