//! The daily handwriting session: trace a new character, then write it from memory.

use std::collections::{HashMap, VecDeque};

use chrono::NaiveDate;
use fastrand::Rng;
use rusqlite::{Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::geometry::{Line, Point};
use crate::grading::{self, Verdict};
use crate::progress::Deck;
use crate::schedule::{Progress, SOLID, new_characters_left};
use crate::{Error, Result, settings};

/// Characters between tracing one and writing it from memory.
const RECALL_AFTER: usize = 3;
/// Characters before writing a new one from memory a second time.
const AGAIN_AFTER: usize = 6;
/// More than any character needs, so a runaway drawing is refused.
const MAX_LINES: usize = 200;
const MAX_POINTS: usize = 20_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Step {
    /// Over the outline, next to the stroke order.
    Trace,
    /// From pinyin and meaning, on an empty square.
    Memory,
    /// A whole word from pinyin and meaning, one square for each character.
    Word,
}

/// The word that tells which character to write.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Cue {
    pub word: String,
    pub pinyin: String,
    pub meaning: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Glyph {
    pub char: String,
    /// Outlines as SVG paths, with y going up from a baseline at 900.
    pub strokes: Vec<String>,
    pub medians: Vec<Vec<Point>>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Card {
    pub char: String,
    pub step: Step,
    pub cue: Cue,
    /// Not shown before today.
    pub new: bool,
    /// Only when tracing: from memory, the answer stays hidden.
    pub glyph: Option<Glyph>,
    pub squares: usize,
    pub left: usize,
}

/// Lines in a square 1024 wide, with y going down as on screen.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Drawing(pub Vec<Vec<Point>>);

impl Drawing {
    pub fn check(&self) -> Result<()> {
        let points: usize = self.0.iter().map(Vec::len).sum();
        if self.0.len() > MAX_LINES || points > MAX_POINTS {
            return Err(Error::Invalid("That is too much to be a character.".into()));
        }
        if self.0.iter().any(Vec::is_empty) {
            return Err(Error::Invalid("A line has no points.".into()));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Square {
    pub glyph: Glyph,
    pub verdict: Verdict,
    /// Another character that this looks like.
    pub reads_as: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Checked {
    pub right: bool,
    pub squares: Vec<Square>,
}

struct Item {
    char: String,
    new: bool,
    /// Marked as already known, to be shown once from memory.
    claimed: bool,
    steps: VecDeque<Step>,
    cue: Cue,
}

pub struct Session {
    queue: VecDeque<Item>,
    /// Characters that the grader found wrong on the current card. None until it is graded.
    graded: Option<Vec<String>>,
}

impl Session {
    pub fn start(conn: &Connection, today: NaiveDate, mut rng: Rng) -> Result<Session> {
        let settings = settings::get(conn)?;
        let progress = Deck::Writing.all(conn)?;
        let (mut reviews, mut unseen) = (VecDeque::new(), Vec::new());
        for char in all(conn)? {
            match progress.get(&char) {
                None => unseen.push(char),
                Some(p) if p.is_due(settings.exam_date, today) => {
                    reviews.push_back(review(conn, char, p, &progress, &mut rng)?);
                }
                Some(_) => {}
            }
        }
        rng.shuffle(reviews.make_contiguous());
        let started = |p: &&Progress| p.introduced_on == Some(today);
        let introduced = progress.values().filter(started).count();
        unseen.truncate(new_characters_left(
            unseen.len(),
            introduced,
            settings.exam_date,
            settings.characters_per_day,
            today,
        ));
        for char in unseen {
            reviews.push_back(Item {
                new: true,
                claimed: false,
                steps: [Step::Trace, Step::Memory, Step::Memory].into(),
                cue: main_cue(conn, &char)?,
                char,
            });
        }
        Ok(Session {
            queue: reviews,
            graded: None,
        })
    }

    /// The card to show now, or None when the session is over.
    pub fn card(&self, conn: &Connection) -> Result<Option<Card>> {
        let Some(item) = self.queue.front() else {
            return Ok(None);
        };
        let step = item.steps[0];
        Ok(Some(Card {
            glyph: match step {
                Step::Trace => Some(glyph(conn, &item.char)?),
                Step::Memory | Step::Word => None,
            },
            squares: item.targets().len(),
            char: item.char.clone(),
            step,
            cue: item.cue.clone(),
            new: item.new,
            left: self.queue.len(),
        }))
    }

    /// "I can write this": skips the tracing, but it still has to be shown once.
    pub fn claim(&mut self) -> Result<()> {
        match self.queue.front_mut() {
            Some(item) if item.new && item.steps[0] == Step::Trace => {
                item.claimed = true;
                item.steps = [Step::Memory].into();
                self.graded = None;
                Ok(())
            }
            _ => Err(Error::Invalid("This is not a new character.".into())),
        }
    }

    /// Grades the current card. Nothing is stored until [`Session::record`].
    pub fn grade(&mut self, conn: &Connection, drawings: &[Drawing]) -> Result<Checked> {
        let item = self.queue.front().ok_or_else(no_card)?;
        let targets = item.targets();
        if drawings.len() != targets.len() {
            return Err(Error::Invalid("Fill in every square.".into()));
        }
        let squares = targets
            .iter()
            .zip(drawings)
            .map(|(char, drawing)| grade_square(conn, char, drawing))
            .collect::<Result<Vec<_>>>()?;
        let mut wrong: Vec<String> = squares
            .iter()
            .filter(|s| !s.verdict.right)
            .map(|s| s.glyph.char.clone())
            .collect();
        wrong.dedup();
        let right = wrong.is_empty();
        self.graded = Some(wrong);
        Ok(Checked { right, squares })
    }

    /// Stores the result of the graded card and moves on. The learner has the last word, so
    /// `right` can differ from what the grader said.
    pub fn record(&mut self, conn: &Connection, right: bool, today: NaiveDate) -> Result<()> {
        let mut wrong = self.graded.take().ok_or_else(no_card)?;
        let mut item = self.queue.pop_front().ok_or_else(no_card)?;
        let word = item.steps[0] == Step::Word;
        if right {
            wrong.clear();
        } else if wrong.is_empty() {
            wrong.push(item.char.clone());
        }
        if item.steps[0] == Step::Trace {
            // Tracing is only the way in: however it went, the test is from memory.
            if Deck::Writing.get(conn, &item.char)?.is_none() {
                Deck::Writing.save(conn, &item.char, &Progress::introduced(today))?;
            }
            item.steps.pop_front();
            self.requeue(item, RECALL_AFTER);
            return Ok(());
        }
        for char in wrong.iter().filter(|c| **c != item.char) {
            self.fail_other(conn, char, today)?;
        }
        if wrong.contains(&item.char) {
            answer(conn, &item.char, false, today)?;
            item.claimed = false;
            item.new = false;
            item.steps = [Step::Trace, Step::Memory].into();
            item.cue = main_cue(conn, &item.char)?;
            self.queue.push_front(item);
        } else if item.claimed {
            Deck::Writing.save(conn, &item.char, &Progress::known(today))?;
        } else if item.steps.len() > 1 {
            item.steps.pop_front();
            self.requeue(item, AGAIN_AFTER);
        } else {
            answer(conn, &item.char, true, today)?;
            if word && wrong.is_empty() {
                self.pass_others(conn, &item, today)?;
            }
        }
        Ok(())
    }

    /// The whole word was right, so its other characters don't need a review of their own today.
    fn pass_others(&mut self, conn: &Connection, word: &Item, today: NaiveDate) -> Result<()> {
        for char in word.targets() {
            let waits = |i: &Item| i.char == char && !i.new && i.steps.len() == 1;
            if let Some(at) = self.queue.iter().position(waits) {
                self.queue.remove(at);
                answer(conn, &char, true, today)?;
            }
        }
        Ok(())
    }

    /// Another character of the word went wrong: it comes back today too.
    fn fail_other(&mut self, conn: &Connection, char: &str, today: NaiveDate) -> Result<()> {
        answer(conn, char, false, today)?;
        if !self.queue.iter().any(|i| i.char == char) {
            let item = Item {
                char: char.to_string(),
                new: false,
                claimed: false,
                steps: [Step::Memory].into(),
                cue: main_cue(conn, char)?,
            };
            self.requeue(item, RECALL_AFTER);
        }
        Ok(())
    }

    fn requeue(&mut self, item: Item, after: usize) {
        self.queue.insert(after.min(self.queue.len()), item);
    }
}

impl Item {
    /// The characters to write, one for each square.
    fn targets(&self) -> Vec<String> {
        match self.steps[0] {
            Step::Word => self.cue.word.chars().map(String::from).collect(),
            Step::Trace | Step::Memory => vec![self.char.clone()],
        }
    }
}

fn no_card() -> Error {
    Error::Invalid("There is no graded character to save.".into())
}

fn answer(conn: &Connection, char: &str, right: bool, today: NaiveDate) -> Result<()> {
    let mut progress = Deck::Writing
        .get(conn, char)?
        .unwrap_or_else(|| Progress::introduced(today));
    progress.answer(right, today);
    Deck::Writing.save(conn, char, &progress)
}

/// Every character, in the order to learn them.
pub fn all(conn: &Connection) -> Result<Vec<String>> {
    let mut q = conn.prepare("SELECT char FROM characters ORDER BY pos")?;
    let rows = q.query_map([], |r| r.get(0))?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

fn cues(conn: &Connection, char: &str) -> Result<Vec<Cue>> {
    let mut q =
        conn.prepare("SELECT word, pinyin, meaning FROM cues WHERE char = ?1 ORDER BY pos")?;
    let rows = q.query_map([char], |r| {
        Ok(Cue {
            word: r.get(0)?,
            pinyin: r.get(1)?,
            meaning: r.get(2)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

fn main_cue(conn: &Connection, char: &str) -> Result<Cue> {
    let first = cues(conn, char)?.into_iter().next();
    first.ok_or_else(|| Error::Invalid(format!("There is no word for {char}.")))
}

/// Solid characters are written inside a word, once every character of it was started.
fn review(
    conn: &Connection,
    char: String,
    own: &Progress,
    progress: &HashMap<String, Progress>,
    rng: &mut Rng,
) -> Result<Item> {
    let words: Vec<Cue> = cues(conn, &char)?
        .into_iter()
        .filter(|c| {
            c.word != char
                && c.word
                    .chars()
                    .all(|c| progress.contains_key(&c.to_string()))
        })
        .collect();
    let (step, cue) = match rng.choice(words) {
        Some(cue) if own.level >= SOLID => (Step::Word, cue),
        _ => (Step::Memory, main_cue(conn, &char)?),
    };
    Ok(Item {
        char,
        new: false,
        claimed: false,
        steps: [step].into(),
        cue,
    })
}

pub fn glyph(conn: &Connection, char: &str) -> Result<Glyph> {
    let (strokes, medians): (String, String) = conn
        .query_row(
            "SELECT strokes, medians FROM characters WHERE char = ?1",
            [char],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?
        .ok_or_else(|| Error::Invalid(format!("There is no stroke data for {char}.")))?;
    Ok(Glyph {
        char: char.to_string(),
        strokes: serde_json::from_str(&strokes)?,
        medians: serde_json::from_str(&medians)?,
    })
}

pub fn grade_square(conn: &Connection, char: &str, drawing: &Drawing) -> Result<Square> {
    const BASELINE: f64 = 900.0;
    drawing.check()?;
    let glyph = glyph(conn, char)?;
    // Every line keeps its place, so the marks match what was drawn.
    let drawn: Vec<Line> = drawing
        .0
        .iter()
        .map(|line| {
            let up: Vec<Point> = line.iter().map(|p| (p.0, BASELINE - p.1)).collect();
            Line::new(&up).ok_or_else(|| Error::Invalid("A line has no points.".into()))
        })
        .collect::<Result<_>>()?;
    let strokes = grading::lines(&glyph.medians);
    let mut verdict = grading::grade(&drawn, &strokes);
    let others = same_count(conn, char, strokes.len())?;
    let candidates = others.iter().map(|(name, lines)| (name, lines.as_slice()));
    let reads_as = grading::reads_as(&drawn, &strokes, candidates).cloned();
    verdict.right &= reads_as.is_none();
    Ok(Square {
        glyph,
        verdict,
        reads_as,
    })
}

/// The other characters with as many strokes.
fn same_count(conn: &Connection, char: &str, strokes: usize) -> Result<Vec<(String, Vec<Line>)>> {
    let mut q = conn
        .prepare("SELECT char, medians FROM characters WHERE stroke_count = ?1 AND char <> ?2")?;
    let rows = q.query_map((strokes as u32, char), |r| {
        Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
    })?;
    rows.map(|row| {
        let (char, medians) = row?;
        let medians: Vec<Vec<Point>> = serde_json::from_str(&medians)?;
        Ok((char, grading::lines(&medians)))
    })
    .collect()
}
