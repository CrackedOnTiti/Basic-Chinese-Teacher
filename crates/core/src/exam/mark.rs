//! Marking a paper.

use rusqlite::Connection;
use serde::Serialize;

use super::{Answer, Kind, Link, Part, Question, Section};
use crate::Result;
use crate::writing::{self, Drawing, Square};

#[derive(Debug, Clone, Serialize)]
pub struct Report {
    pub id: i64,
    pub kind: Kind,
    pub points: u32,
    pub max: u32,
    pub seconds: u32,
    pub parts: Vec<PartReport>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PartReport {
    pub section: Section,
    pub points: u32,
    pub max: u32,
    pub questions: Vec<Marked>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Outcome {
    Right,
    /// Gets the points, but the teacher may expect another answer.
    Accepted,
    Wrong,
    Blank,
}

impl Outcome {
    pub fn scores(self) -> bool {
        matches!(self, Outcome::Right | Outcome::Accepted)
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Marked {
    pub outcome: Outcome,
    pub prompt: String,
    pub hint: String,
    pub given: String,
    pub correct: String,
    pub why: String,
    pub pinyin: String,
    pub meaning: String,
    pub link: Link,
    /// Only for a sentence that was written by hand. Never counts for the points.
    pub handwriting: Option<Handwriting>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Handwriting {
    pub right: usize,
    /// Squares left empty are not counted.
    pub written: usize,
    pub wrong: Vec<Miss>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Miss {
    pub square: Square,
    pub drawing: Drawing,
}

/// The answer as text. For a sentence, the words in the order given.
fn given(question: &Question, answer: &Answer) -> String {
    let options = &question.asked.options;
    match &answer.choice {
        Some(choice) => choice.clone(),
        None => answer
            .order
            .iter()
            .filter_map(|i| options.get(*i))
            .map(String::as_str)
            .collect(),
    }
}

pub fn outcome(question: &Question, answer: &Answer) -> Outcome {
    let given = given(question, answer);
    let key = &question.key;
    match key.accepted.iter().position(|a| *a == given) {
        _ if given.is_empty() => Outcome::Blank,
        Some(0) => Outcome::Right,
        Some(_) if key.equal => Outcome::Right,
        Some(_) => Outcome::Accepted,
        None => Outcome::Wrong,
    }
}

