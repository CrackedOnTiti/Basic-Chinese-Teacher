//! Stored progress. Words and handwriting are scheduled the same way, but never together.

use std::collections::HashMap;

use chrono::NaiveDate;
use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::Result;
use crate::schedule::Progress;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Deck {
    /// Recognising words.
    Words,
    /// Writing characters by hand.
    Writing,
}

impl Deck {
    /// The table and its key column.
    fn table(self) -> (&'static str, &'static str) {
        match self {
            Deck::Words => ("word_progress", "hanzi"),
            Deck::Writing => ("writing_progress", "char"),
        }
    }

    fn select(self) -> String {
        let (table, key) = self.table();
        format!("SELECT {key}, level, reviewed_on, raised_on, introduced_on, pending FROM {table}")
    }

    /// None when the item was never shown.
    pub fn get(self, conn: &Connection, item: &str) -> Result<Option<Progress>> {
        let sql = format!("{} WHERE {} = ?1", self.select(), self.table().1);
        let row = conn.query_row(&sql, [item], read).optional()?;
        Ok(row.map(|(_, p)| p))
    }

    /// Progress of every item that was shown at least once.
    pub fn all(self, conn: &Connection) -> Result<HashMap<String, Progress>> {
        let mut q = conn.prepare(&self.select())?;
        let rows = q.query_map([], read)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn save(self, conn: &Connection, item: &str, p: &Progress) -> Result<()> {
        let (table, key) = self.table();
        conn.execute(
            &format!(
                "INSERT OR REPLACE INTO {table}
                     ({key}, level, reviewed_on, raised_on, introduced_on, pending)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)"
            ),
            params![
                item,
                p.level,
                p.reviewed_on.to_string(),
                p.raised_on.map(|d| d.to_string()),
                p.introduced_on.map(|d| d.to_string()),
                p.pending
            ],
        )?;
        Ok(())
    }
}

fn read(r: &Row) -> rusqlite::Result<(String, Progress)> {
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
