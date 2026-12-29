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

pub fn load(conn: &Connection, id: i64) -> Result<Open> {
    let stored = read_open(conn, id)?;
    let parts = stored.parts.into_iter().zip(stored.answers);
    Ok(Open {
        id,
        kind: stored.kind,
        seconds_left: time_left(stored.kind, stored.seconds),
        parts: parts
            .map(|(p, answers)| OpenPart {
                section: p.section,
                bank: p.bank,
                passage: p.passage,
                questions: p.questions.into_iter().map(|q| q.asked).collect(),
                answers,
            })
            .collect(),
    })
}

fn time_left(kind: Kind, used: u32) -> Option<u32> {
    (kind == Kind::Mock).then(|| TIME.saturating_sub(used))
}

pub fn save_answer(
    conn: &Connection,
    id: i64,
    part: usize,
    question: usize,
    answer: &Answer,
) -> Result<()> {
    let stored = read_open(conn, id)?;
    if time_left(stored.kind, stored.seconds) == Some(0) {
        return Err(Error::Invalid("The time is up.".into()));
    }
    let unknown = || Error::Invalid("This question does not exist.".into());
    let in_part = stored.parts.get(part).ok_or_else(unknown)?;
    let asked = &in_part.questions.get(question).ok_or_else(unknown)?.asked;
    check(asked, &in_part.bank, answer)?;
    conn.execute(
        "INSERT OR REPLACE INTO paper_answers VALUES (?1, ?2, ?3, ?4)",
        params![
            id,
            part as u32,
            question as u32,
            serde_json::to_string(answer)?
        ],
    )?;
    Ok(())
}

fn check(asked: &Asked, bank: &[String], answer: &Answer) -> Result<()> {
    let known = |c: &String| asked.options.contains(c) || bank.contains(c);
    let distinct: HashSet<_> = answer.order.iter().collect();
    let words = asked.options.len();
    let valid = answer.choice.iter().all(known)
        && distinct.len() == answer.order.len()
        && answer
            .order
            .iter()
            .chain(answer.written.keys())
            .all(|i| *i < words);
    if !valid {
        return Err(Error::Invalid(
            "This answer does not fit the question.".into(),
        ));
    }
    for (word, drawings) in &answer.written {
        if drawings.len() > asked.options[*word].chars().count() {
            return Err(Error::Invalid("There are too many squares.".into()));
        }
        drawings.iter().try_for_each(|d| d.check())?;
    }
    Ok(())
}

/// Adds time spent on a mock. Returns what is left, None in practice.
pub fn add_time(conn: &Connection, id: i64, seconds: u32) -> Result<Option<u32>> {
    let (kind, used): (String, u32) = conn
        .query_row(
            "UPDATE papers SET seconds = min(seconds + ?2, ?3)
             WHERE id = ?1 AND finished_on IS NULL RETURNING kind, seconds",
            params![id, seconds, TIME],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?
        .ok_or_else(|| Error::Invalid("This paper is already finished.".into()))?;
    Ok(time_left(serde_json::from_str(&kind)?, used))
}

/// Marks a paper and remembers how each question went.
pub fn finish(conn: &mut Connection, id: i64, today: NaiveDate) -> Result<Report> {
    let stored = read_open(conn, id)?;
    let report = report_of(conn, id, &stored)?;
    let tx = conn.transaction()?;
    for (part, answers) in stored.parts.iter().zip(&stored.answers) {
        for (q, answer) in part.questions.iter().zip(answers) {
            let outcome = mark::outcome(q, answer);
            // Leaving a practice early says nothing about the questions not reached.
            if outcome == Outcome::Blank && stored.kind != Kind::Mock {
                continue;
            }
            tx.execute(
                "INSERT OR REPLACE INTO exam_history VALUES (?1, ?2, ?3, ?4)",
                params![
                    serde_json::to_string(&part.section)?,
                    q.key.item,
                    outcome.scores(),
                    id
                ],
            )?;
        }
    }
    tx.execute(
        "UPDATE papers SET finished_on = ?2, points = ?3 WHERE id = ?1",
        params![id, today.to_string(), report.points],
    )?;
    tx.commit()?;
    Ok(report)
}

/// The report of a paper that was finished before.
pub fn finished(conn: &Connection, id: i64) -> Result<Report> {
    let stored = read(conn, id)?;
    if !stored.finished {
        return Err(Error::Invalid("This paper is not finished yet.".into()));
    }
    report_of(conn, id, &stored)
}

fn report_of(conn: &Connection, id: i64, s: &Stored) -> Result<Report> {
    mark::report(conn, id, s.kind, s.seconds, &s.parts, &s.answers)
}

/// Throws away a paper that is not finished.
pub fn discard(conn: &Connection, id: i64) -> Result<()> {
    conn.execute(
        "DELETE FROM papers WHERE id = ?1 AND finished_on IS NULL",
        [id],
    )?;
    Ok(())
}

pub fn home(conn: &Connection) -> Result<Home> {
    let mut q = conn.prepare(
        "SELECT id, kind, coalesce(finished_on, started_on), points, seconds
         FROM papers ORDER BY id DESC",
    )?;
    let rows = q.query_map([], |r| {
        Ok((
            r.get::<_, i64>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, Option<u32>>(3)?,
            r.get::<_, u32>(4)?,
        ))
    })?;
    let mut home = Home {
        open: Vec::new(),
        mocks: Vec::new(),
    };
    for row in rows {
        let (id, kind, day, points, seconds) = row?;
        let summary = Summary {
            id,
            kind: serde_json::from_str(&kind)?,
            day: day.parse().unwrap_or_default(),
            points,
            seconds,
        };
        if points.is_none() {
            home.open.push(summary);
        } else if summary.kind == Kind::Mock {
            home.mocks.push(summary);
        }
    }
    Ok(home)
}

pub(super) fn history(conn: &Connection) -> Result<HashMap<(Section, String), Past>> {
    let mut q = conn.prepare("SELECT section, item, right, paper FROM exam_history")?;
    let rows = q.query_map([], |r| {
        let past = Past {
            right: r.get(2)?,
            paper: r.get(3)?,
        };
        Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, past))
    })?;
    let mut out = HashMap::new();
    for row in rows {
        let (section, item, past) = row?;
        out.insert((serde_json::from_str(&section)?, item), past);
    }
    Ok(out)
}
