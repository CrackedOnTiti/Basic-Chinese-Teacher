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
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(transparent)]
pub struct Drawing(pub Vec<Vec<Point>>);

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

fn grade_square(conn: &Connection, char: &str, drawing: &Drawing) -> Result<Square> {
    const BASELINE: f64 = 900.0;
    let points: usize = drawing.0.iter().map(Vec::len).sum();
    if drawing.0.len() > MAX_LINES || points > MAX_POINTS {
        return Err(Error::Invalid("That is too much to be a character.".into()));
    }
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
