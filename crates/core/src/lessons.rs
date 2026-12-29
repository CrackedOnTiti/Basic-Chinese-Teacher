//! Reading lessons and answering the check of each point.

use std::collections::HashMap;

use chrono::NaiveDate;
use rusqlite::{Connection, OptionalExtension, params};
use serde::Serialize;

use crate::content::{Line, Mistake, Point};
use crate::{Error, Result};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    pub lesson: u32,
    pub title: String,
    pub title_zh: String,
    pub goal: String,
    pub points: u32,
    pub points_right: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Lesson {
    pub lesson: u32,
    pub title: String,
    pub title_zh: String,
    pub goal: String,
    pub points: Vec<LessonPoint>,
    pub dialogue: Vec<Line>,
    /// The number of the lesson after this one.
    pub next: Option<u32>,
}

#[derive(Debug, Clone, Serialize)]
pub struct LessonPoint {
    pub id: String,
    pub name: String,
    pub explain: String,
    pub examples: Vec<Line>,
    pub mistake: Mistake,
    pub question: String,
    /// The right answer is among them, in random order.
    pub options: Vec<String>,
    /// The last answer given: right, wrong or none yet.
    pub right: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Checked {
    pub right: bool,
    pub correct: String,
}

pub fn list(conn: &Connection) -> Result<Vec<Summary>> {
    let mut q = conn.prepare(
        "SELECT l.lesson, l.title, l.title_zh, l.goal, count(p.id), coalesce(sum(c.right), 0)
         FROM lessons l
         JOIN points p ON p.lesson = l.lesson
         LEFT JOIN point_checks c ON c.point = p.id
         GROUP BY l.lesson ORDER BY l.lesson",
    )?;
    let rows = q.query_map([], |r| {
        Ok(Summary {
            lesson: r.get(0)?,
            title: r.get(1)?,
            title_zh: r.get(2)?,
            goal: r.get(3)?,
            points: r.get(4)?,
            points_right: r.get(5)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

pub fn get(conn: &Connection, lesson: u32) -> Result<Lesson> {
    let (title, title_zh, goal, dialogue): (String, String, String, String) = conn
        .query_row(
            "SELECT title, title_zh, goal, dialogue FROM lessons WHERE lesson = ?1",
            [lesson],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .optional()?
        .ok_or_else(|| Error::Invalid(format!("There is no lesson {lesson}.")))?;

    let mut q = conn.prepare("SELECT point, right FROM point_checks")?;
    let checks: HashMap<String, bool> = q
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;

    let mut q = conn.prepare("SELECT body FROM points WHERE lesson = ?1 ORDER BY pos")?;
    let bodies: Vec<String> = q
        .query_map([lesson], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    let mut points = Vec::with_capacity(bodies.len());
    for body in bodies {
        let p: Point = serde_json::from_str(&body)?;
        let mut options = p.check.wrong;
        options.push(p.check.correct);
        fastrand::shuffle(&mut options);
        points.push(LessonPoint {
            right: checks.get(&p.id).copied(),
            id: p.id,
            name: p.name,
            explain: p.explain,
            examples: p.examples,
            mistake: p.mistake,
            question: p.check.question,
            options,
        });
    }
    let next = conn.query_row(
        "SELECT min(lesson) FROM lessons WHERE lesson > ?1",
        [lesson],
        |r| r.get(0),
    )?;
    Ok(Lesson {
        lesson,
        next,
        title,
        title_zh,
        goal,
        points,
        dialogue: serde_json::from_str(&dialogue)?,
    })
}

pub fn check(conn: &Connection, point: &str, choice: &str, today: NaiveDate) -> Result<Checked> {
    let body: String = conn
        .query_row("SELECT body FROM points WHERE id = ?1", [point], |r| {
            r.get(0)
        })
        .optional()?
        .ok_or_else(|| Error::Invalid(format!("There is no lesson point {point}.")))?;
    let p: Point = serde_json::from_str(&body)?;
    let right = p.check.correct == choice;
    conn.execute(
        "INSERT OR REPLACE INTO point_checks (point, right, answered_on) VALUES (?1, ?2, ?3)",
        params![point, right, today.to_string()],
    )?;
    Ok(Checked {
        right,
        correct: p.check.correct,
    })
}
