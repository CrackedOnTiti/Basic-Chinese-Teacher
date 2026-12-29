//! Papers in the database. Every answer is saved at once, so closing the app loses nothing.

use std::collections::{HashMap, HashSet};

use chrono::NaiveDate;
use fastrand::Rng;
use rusqlite::{Connection, OptionalExtension, params};
use serde::Serialize;

use super::mark::{self, Outcome, Report};
use super::{Answer, Asked, Kind, Part, Passage, Section, TIME, draw};
use crate::{Error, Result};

/// The last time a question was asked.
#[derive(Debug, Clone, Copy)]
pub struct Past {
    pub right: bool,
    pub paper: i64,
}

/// A paper to work on, without its answers.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Open {
    pub id: i64,
    pub kind: Kind,
    /// None in practice: only a mock runs against the clock.
    pub seconds_left: Option<u32>,
    pub parts: Vec<OpenPart>,
}

#[derive(Debug, Clone, Serialize)]
pub struct OpenPart {
    pub section: Section,
    pub bank: Vec<String>,
    pub passage: Option<Passage>,
    pub questions: Vec<Asked>,
    pub answers: Vec<Answer>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Home {
    /// Papers that were started and not finished, newest first.
    pub open: Vec<Summary>,
    /// Finished mocks, newest first.
    pub mocks: Vec<Summary>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    pub id: i64,
    pub kind: Kind,
    /// The day it was started, or finished.
    pub day: NaiveDate,
    pub points: Option<u32>,
    pub seconds: u32,
}

struct Stored {
    kind: Kind,
    seconds: u32,
    finished: bool,
    parts: Vec<Part>,
    answers: Vec<Vec<Answer>>,
}

/// Starts a paper, or goes on with the one of this kind that is still open.
pub fn start(conn: &mut Connection, kind: Kind, today: NaiveDate, rng: &mut Rng) -> Result<i64> {
    let kind_json = serde_json::to_string(&kind)?;
    let tx = conn.transaction()?;
    let open: Option<i64> = tx
        .query_row(
            "SELECT id FROM papers WHERE kind = ?1 AND finished_on IS NULL",
            [&kind_json],
            |r| r.get(0),
        )
        .optional()?;
    if let Some(id) = open {
        return Ok(id);
    }
    let parts = serde_json::to_string(&draw(&tx, kind, rng)?)?;
    tx.execute(
        "INSERT INTO papers (kind, started_on, seconds, parts) VALUES (?1, ?2, 0, ?3)",
        params![kind_json, today.to_string(), parts],
    )?;
    let id = tx.last_insert_rowid();
    tx.commit()?;
    Ok(id)
}

fn read(conn: &Connection, id: i64) -> Result<Stored> {
    let (kind, seconds, finished, parts): (String, u32, bool, String) = conn
        .query_row(
            "SELECT kind, seconds, finished_on IS NOT NULL, parts FROM papers WHERE id = ?1",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .optional()?
        .ok_or_else(|| Error::Invalid("This paper does not exist any more.".into()))?;
    let parts: Vec<Part> = serde_json::from_str(&parts)?;
    let blank = |p: &Part| vec![Answer::default(); p.questions.len()];
    let mut answers: Vec<Vec<Answer>> = parts.iter().map(blank).collect();
    let mut q =
        conn.prepare("SELECT part, question, answer FROM paper_answers WHERE paper = ?1")?;
    let rows = q.query_map([id], |r| {
        Ok((
            r.get::<_, u32>(0)?,
            r.get::<_, u32>(1)?,
            r.get::<_, String>(2)?,
        ))
    })?;
    for row in rows {
        let (part, question, answer) = row?;
        let slot = answers.get_mut(part as usize);
        if let Some(slot) = slot.and_then(|p| p.get_mut(question as usize)) {
            *slot = serde_json::from_str(&answer)?;
        }
    }
    Ok(Stored {
        kind: serde_json::from_str(&kind)?,
        seconds,
        finished,
        parts,
        answers,
    })
}

fn read_open(conn: &Connection, id: i64) -> Result<Stored> {
    let stored = read(conn, id)?;
    if stored.finished {
        return Err(Error::Invalid("This paper is already finished.".into()));
    }
    Ok(stored)
}
