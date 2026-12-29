//! What the first screen shows.

use chrono::NaiveDate;
use rusqlite::Connection;
use serde::Serialize;

use crate::progress::Deck;
use crate::schedule::{SOLID, new_words_left};
use crate::{Result, lessons, settings, words};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Overview {
    pub exam_date: Option<NaiveDate>,
    /// None without an exam ahead.
    pub days_left: Option<i64>,
    pub reviews: usize,
    pub new_words: usize,
    pub solid: usize,
    /// Every word in course order with its level, None when not seen yet.
    pub words: Vec<(String, Option<u8>)>,
    /// The first lesson with a check that is not right yet.
    pub next_lesson: Option<lessons::Summary>,
}

pub fn get(conn: &Connection, today: NaiveDate) -> Result<Overview> {
    let settings = settings::get(conn)?;
    let exam = settings.exam_date;
    let progress = Deck::Words.all(conn)?;
    let words: Vec<_> = words::all(conn)?
        .into_iter()
        .map(|w| {
            let level = progress.get(&w.hanzi).map(|p| p.level);
            (w.hanzi, level)
        })
        .collect();
    let seen = words.iter().filter_map(|(h, _)| progress.get(h));
    Ok(Overview {
        exam_date: exam,
        days_left: exam.map(|e| (e - today).num_days()).filter(|d| *d >= 0),
        reviews: seen.filter(|p| p.is_due(exam, today)).count(),
        new_words: new_words_left(
            words.iter().filter(|(_, level)| level.is_none()).count(),
            progress
                .values()
                .filter(|p| p.introduced_on == Some(today))
                .count(),
            exam,
            settings.words_per_day,
            today,
        ),
        solid: words
            .iter()
            .filter(|(_, level)| level.is_some_and(|l| l >= SOLID))
            .count(),
        words,
        next_lesson: lessons::list(conn)?
            .into_iter()
            .find(|l| l.points_right < l.points),
    })
}
