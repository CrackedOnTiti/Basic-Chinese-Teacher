//! How long the daily work takes, from the learner's own pace.

use rusqlite::{Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::Result;
use crate::progress::Deck;

/// Longer than this is a break, not thinking.
const LONGEST_CARD: f64 = 90.0;
/// How much one card moves the average.
const WEIGHT: f64 = 0.05;
/// Cards for a review and for a new item, counting the ones that come back after a mistake.
const REVIEW_CARDS: f64 = 1.3;
const NEW_CARDS: f64 = 3.4;

/// Average seconds for one card.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Pace {
    words: f64,
    writing: f64,
}

impl Default for Pace {
    fn default() -> Self {
        Pace {
            words: 7.0,
            writing: 20.0,
        }
    }
}

impl Pace {
    fn of(&mut self, deck: Deck) -> &mut f64 {
        match deck {
            Deck::Words => &mut self.words,
            Deck::Writing => &mut self.writing,
        }
    }
}

fn get(conn: &Connection) -> Result<Pace> {
    let json: Option<String> = conn
        .query_row("SELECT value FROM settings WHERE key = 'pace'", [], |r| {
            r.get(0)
        })
        .optional()?;
    Ok(json
        .map(|j| serde_json::from_str(&j))
        .transpose()?
        .unwrap_or_default())
}

/// Takes the time spent on one card into account.
pub fn record(conn: &Connection, deck: Deck, seconds: f64) -> Result<()> {
    if !(0.0..=LONGEST_CARD).contains(&seconds) {
        return Ok(());
    }
    let mut pace = get(conn)?;
    let average = pace.of(deck);
    *average += (seconds - *average) * WEIGHT;
    conn.execute(
        "INSERT INTO settings VALUES ('pace', ?1)
         ON CONFLICT (key) DO UPDATE SET value = excluded.value",
        [serde_json::to_string(&pace)?],
    )?;
    Ok(())
}

/// Minutes for that many reviews and new items, rounded up.
pub fn minutes(conn: &Connection, deck: Deck, reviews: usize, new: usize) -> Result<u32> {
    let cards = reviews as f64 * REVIEW_CARDS + new as f64 * NEW_CARDS;
    Ok((cards * *get(conn)?.of(deck) / 60.0).ceil() as u32)
}
