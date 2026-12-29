//! The daily word session: reviews mixed with new words, then questions until each one is right.

use std::collections::{HashSet, VecDeque};

use chrono::NaiveDate;
use fastrand::Rng;
use rusqlite::{Connection, OptionalExtension};
use serde::Serialize;

use crate::progress::Deck;
use crate::schedule::{Progress, new_words_left};
use crate::words::{self, Word};
use crate::{Error, Result, pinyin, settings};

/// Cards between a wrong answer and the same question again.
const RETRY_AFTER: usize = 3;
/// Cards between the two questions on a new word.
const NEXT_STEP_AFTER: usize = 4;
const OPTIONS: usize = 4;

/// What a question shows and what its options are.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Mode {
    /// Characters, pick the meaning.
    Meaning,
    /// Characters and meaning, pick the pinyin.
    Pinyin,
    /// Pinyin, pick the characters.
    FromPinyin,
    /// Meaning, pick the characters.
    FromMeaning,
}

impl Mode {
    /// Questions get harder as the word gets more solid.
    fn for_level(level: u8) -> Mode {
        match level {
            0 => Mode::Meaning,
            1 | 4 => Mode::Pinyin,
            2 => Mode::FromPinyin,
            _ => Mode::FromMeaning,
        }
    }

    fn label(self, w: &Word) -> &str {
        match self {
            Mode::Meaning => &w.meaning,
            Mode::Pinyin => &w.pinyin,
            Mode::FromPinyin | Mode::FromMeaning => &w.hanzi,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Choice {
    pub hanzi: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Example {
    pub zh: String,
    pub pinyin: String,
    pub en: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Card {
    /// A word shown for the first time.
    New {
        word: Word,
        example: Option<Example>,
        left: usize,
    },
    Question {
        word: Word,
        mode: Mode,
        choices: Vec<Choice>,
        left: usize,
    },
}

#[derive(Debug, Clone, Serialize)]
pub struct Feedback {
    pub right: bool,
    pub word: Word,
    pub example: Option<Example>,
}

struct Item {
    word: Word,
    /// Not shown yet.
    new: bool,
    /// Questions still to answer, next one first.
    modes: VecDeque<Mode>,
}

pub struct Session {
    queue: VecDeque<Item>,
    words: Vec<Word>,
    similar: HashSet<(String, String)>,
    rng: Rng,
}

impl Session {
    pub fn start(conn: &Connection, today: NaiveDate, mut rng: Rng) -> Result<Session> {
        let words = words::all(conn)?;
        let progress = Deck::Words.all(conn)?;
        let settings = settings::get(conn)?;

        let mut reviews = Vec::new();
        let mut unseen = Vec::new();
        for word in &words {
            match progress.get(&word.hanzi) {
                None => unseen.push(Item {
                    word: word.clone(),
                    new: true,
                    modes: [Mode::Meaning, Mode::FromPinyin].into(),
                }),
                Some(p) if p.is_due(settings.exam_date, today) => reviews.push(Item {
                    word: word.clone(),
                    new: false,
                    modes: [Mode::for_level(p.level)].into(),
                }),
                Some(_) => {}
            }
        }
        let introduced = progress
            .values()
            .filter(|p| p.introduced_on == Some(today))
            .count();
        unseen.truncate(new_words_left(
            unseen.len(),
            introduced,
            settings.exam_date,
            settings.words_per_day,
            today,
        ));
        rng.shuffle(&mut reviews);

        let mut q = conn.prepare("SELECT a, b FROM similar")?;
        let similar = q
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?;
        Ok(Session {
            queue: mix(reviews, unseen),
            words,
            similar,
            rng,
        })
    }

    /// The card to show now, or None when the session is over.
    pub fn card(&mut self, conn: &Connection) -> Result<Option<Card>> {
        let left = self.queue.len();
        let Some(item) = self.queue.front() else {
            return Ok(None);
        };
        let word = item.word.clone();
        if item.new {
            let example = example(conn, &word.hanzi)?;
            return Ok(Some(Card::New {
                word,
                example,
                left,
            }));
        }
        let mode = item.modes[0];
        Ok(Some(Card::Question {
            choices: self.choices(&word, mode),
            word,
            mode,
            left,
        }))
    }

    /// The learner has read a new word: ask about it a few cards later.
    pub fn learn(&mut self, conn: &Connection, hanzi: &str, today: NaiveDate) -> Result<()> {
        self.expect(hanzi, true)?;
        Deck::Words.save(conn, hanzi, &Progress::introduced(today))?;
        if let Some(mut item) = self.queue.pop_front() {
            item.new = false;
            self.requeue(item, RETRY_AFTER);
        }
        Ok(())
    }

    /// "I already know this" on a new word.
    pub fn know(&mut self, conn: &Connection, hanzi: &str, today: NaiveDate) -> Result<()> {
        self.expect(hanzi, true)?;
        Deck::Words.save(conn, hanzi, &Progress::known(today))?;
        self.queue.pop_front();
        Ok(())
    }

    /// `choice` is the word picked, or None for "I don't know".
    pub fn answer(
        &mut self,
        conn: &Connection,
        hanzi: &str,
        choice: Option<&str>,
        today: NaiveDate,
    ) -> Result<Feedback> {
        self.expect(hanzi, false)?;
        let right = choice == Some(hanzi);
        let last_question = self.queue[0].modes.len() == 1;
        if !right || last_question {
            let mut progress = Deck::Words
                .get(conn, hanzi)?
                .unwrap_or_else(|| Progress::introduced(today));
            progress.answer(right, today);
            Deck::Words.save(conn, hanzi, &progress)?;
        }
        let feedback = Feedback {
            right,
            word: self.queue[0].word.clone(),
            example: example(conn, hanzi)?,
        };
        if let Some(mut item) = self.queue.pop_front() {
            if !right {
                self.requeue(item, RETRY_AFTER);
            } else if !last_question {
                item.modes.pop_front();
                self.requeue(item, NEXT_STEP_AFTER);
            }
        }
        Ok(feedback)
    }

    /// Guards against a double click answering the next card.
    fn expect(&self, hanzi: &str, new: bool) -> Result<()> {
        match self.queue.front() {
            Some(item) if item.word.hanzi == hanzi && item.new == new => Ok(()),
            _ => Err(Error::Invalid(format!("{hanzi} is not the current card."))),
        }
    }

    fn requeue(&mut self, item: Item, after: usize) {
        self.queue.insert(after.min(self.queue.len()), item);
    }

    /// The right word and three others that look or sound close, but can't also be right.
    fn choices(&mut self, word: &Word, mode: Mode) -> Vec<Choice> {
        let sound = pinyin::joined(&word.pinyin);
        let mut others: Vec<(u32, &Word)> = self
            .words
            .iter()
            .filter(|w| w.hanzi != word.hanzi)
            .filter(|w| w.meaning != word.meaning && pinyin::joined(&w.pinyin) != sound)
            .filter(|w| {
                !self
                    .similar
                    .contains(&(word.hanzi.clone(), w.hanzi.clone()))
            })
            .map(|w| (closeness(word, w) + self.rng.u32(0..4), w))
            .collect();
        others.sort_by_key(|(score, _)| std::cmp::Reverse(*score));

        let mut picked = vec![word];
        let mut labels = HashSet::from([mode.label(word).to_lowercase()]);
        for (_, w) in others {
            if picked.len() == OPTIONS {
                break;
            }
            if labels.insert(mode.label(w).to_lowercase()) {
                picked.push(w);
            }
        }
        let mut choices: Vec<Choice> = picked
            .into_iter()
            .map(|w| Choice {
                hanzi: w.hanzi.clone(),
                label: mode.label(w).to_string(),
            })
            .collect();
        self.rng.shuffle(&mut choices);
        choices
    }
}

fn closeness(a: &Word, b: &Word) -> u32 {
    let shares_character = a.hanzi.chars().any(|c| b.hanzi.contains(c));
    let same_length = a.hanzi.chars().count() == b.hanzi.chars().count();
    let (pa, pb) = (pinyin::toneless(&a.pinyin), pinyin::toneless(&b.pinyin));
    let same_start = pa.chars().next() == pb.chars().next();
    3 * u32::from(shares_character)
        + 3 * u32::from(same_length)
        + 4 * u32::from(pa == pb)
        + u32::from(same_start)
}

/// Spreads the new words evenly between the reviews.
fn mix(reviews: Vec<Item>, new: Vec<Item>) -> VecDeque<Item> {
    let (r, n) = (reviews.len(), new.len());
    let mut out = VecDeque::with_capacity(r + n);
    let mut reviews = reviews.into_iter();
    for (i, item) in new.into_iter().enumerate() {
        out.extend(reviews.by_ref().take((i + 1) * r / n - i * r / n));
        out.push_back(item);
    }
    out.extend(reviews);
    out
}

fn example(conn: &Connection, hanzi: &str) -> Result<Option<Example>> {
    Ok(conn
        .query_row(
            "SELECT zh, pinyin, en FROM examples WHERE hanzi = ?1",
            [hanzi],
            |r| {
                Ok(Example {
                    zh: r.get(0)?,
                    pinyin: r.get(1)?,
                    en: r.get(2)?,
                })
            },
        )
        .optional()?)
}
