//! The learner's settings.

use chrono::NaiveDate;
use rusqlite::{Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::{Error, Result};

const MAX_PER_DAY: usize = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
// The default fills in what an older version did not store yet.
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub exam_date: Option<NaiveDate>,
    /// New words a day when there is no exam ahead.
    pub words_per_day: usize,
    /// New characters to write a day.
    pub characters_per_day: usize,
    pub show_pinyin: bool,
    pub theme: Theme,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            exam_date: None,
            words_per_day: 10,
            characters_per_day: 10,
            show_pinyin: true,
            theme: Theme::System,
        }
    }
}

pub fn get(conn: &Connection) -> Result<Settings> {
    let json: Option<String> = conn
        .query_row("SELECT value FROM settings WHERE key = 'user'", [], |r| {
            r.get(0)
        })
        .optional()?;
    Ok(match json {
        Some(json) => serde_json::from_str(&json)?,
        None => Settings::default(),
    })
}

pub fn set(conn: &Connection, settings: &Settings) -> Result<()> {
    for (name, n) in [
        ("words", settings.words_per_day),
        ("characters", settings.characters_per_day),
    ] {
        if !(1..=MAX_PER_DAY).contains(&n) {
            return Err(Error::Invalid(format!(
                "New {name} a day must be between 1 and {MAX_PER_DAY}."
            )));
        }
    }
    conn.execute(
        "INSERT INTO settings VALUES ('user', ?1)
         ON CONFLICT (key) DO UPDATE SET value = excluded.value",
        [serde_json::to_string(settings)?],
    )?;
    Ok(())
}
