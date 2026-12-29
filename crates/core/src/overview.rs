//! What the first screen shows.

use std::collections::HashMap;

use chrono::NaiveDate;
use rusqlite::Connection;
use serde::Serialize;

use crate::progress::Deck;
use crate::schedule::{Progress, SOLID, characters_by_exam, new_characters_left, new_words_left};
use crate::{Result, lessons, pace, settings, words, writing};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Overview {
    pub exam_date: Option<NaiveDate>,
    /// None without an exam ahead.
    pub days_left: Option<i64>,
    pub words: Daily,
    pub writing: Daily,
    /// How many characters will have been started by the exam.
    pub characters_by_exam: Option<usize>,
    /// The first lesson with a check that is not right yet.
    pub next_lesson: Option<lessons::Summary>,
}

/// One kind of daily work.
#[derive(Debug, Clone, Serialize)]
pub struct Daily {
    pub reviews: usize,
    pub new: usize,
    pub minutes: u32,
    pub solid: usize,
    /// Everything in learning order with its level, None when not seen yet.
    pub levels: Vec<(String, Option<u8>)>,
}

impl Daily {
    fn unseen(&self) -> usize {
        self.levels.iter().filter(|(_, l)| l.is_none()).count()
    }
}

/// Everything but the new items, which each deck counts in its own way.
fn daily(
    items: Vec<String>,
    progress: &HashMap<String, Progress>,
    exam: Option<NaiveDate>,
    today: NaiveDate,
) -> Daily {
    let seen: Vec<&Progress> = items.iter().filter_map(|i| progress.get(i)).collect();
    Daily {
        reviews: seen.iter().filter(|p| p.is_due(exam, today)).count(),
        new: 0,
        minutes: 0,
        solid: seen.iter().filter(|p| p.level >= SOLID).count(),
        levels: items
            .into_iter()
            .map(|i| {
                let level = progress.get(&i).map(|p| p.level);
                (i, level)
            })
            .collect(),
    }
}

pub fn get(conn: &Connection, today: NaiveDate) -> Result<Overview> {
    let settings = settings::get(conn)?;
    let exam = settings.exam_date;
    let days_left = exam.map(|e| (e - today).num_days()).filter(|d| *d >= 0);
    let introduced = |progress: &HashMap<String, Progress>| {
        let started = |p: &&Progress| p.introduced_on == Some(today);
        progress.values().filter(started).count()
    };

    let progress = Deck::Words.all(conn)?;
    let items = words::all(conn)?.into_iter().map(|w| w.hanzi).collect();
    let mut words = daily(items, &progress, exam, today);
    let (unseen, done) = (words.unseen(), introduced(&progress));
    words.new = new_words_left(unseen, done, exam, settings.words_per_day, today);
    words.minutes = pace::minutes(conn, Deck::Words, words.reviews, words.new)?;

    let progress = Deck::Writing.all(conn)?;
    let mut writing = daily(writing::all(conn)?, &progress, exam, today);
    let (unseen, done) = (writing.unseen(), introduced(&progress));
    let per_day = settings.characters_per_day;
    writing.new = new_characters_left(unseen, done, exam, per_day, today);
    writing.minutes = pace::minutes(conn, Deck::Writing, writing.reviews, writing.new)?;
    let started = writing.levels.len() - unseen;

    Ok(Overview {
        exam_date: exam,
        days_left,
        characters_by_exam: exam
            .filter(|_| days_left.is_some())
            .map(|exam| characters_by_exam(unseen, started, writing.new, exam, per_day, today)),
        words,
        writing,
        next_lesson: lessons::list(conn)?
            .into_iter()
            .find(|l| l.points_right < l.points),
    })
}
