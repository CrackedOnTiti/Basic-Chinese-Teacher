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

fn handwriting(
    conn: &Connection,
    question: &Question,
    answer: &Answer,
) -> Result<Option<Handwriting>> {
    let mut out = Handwriting {
        right: 0,
        written: 0,
        wrong: Vec::new(),
    };
    for (word, drawings) in &answer.written {
        let Some(word) = question.asked.options.get(*word) else {
            continue;
        };
        for (char, drawing) in word.chars().zip(drawings) {
            if drawing.0.is_empty() {
                continue;
            }
            out.written += 1;
            let square = writing::grade_square(conn, &char.to_string(), drawing)?;
            if square.verdict.right {
                out.right += 1;
            } else {
                let drawing = drawing.clone();
                out.wrong.push(Miss { square, drawing });
            }
        }
    }
    Ok((out.written > 0).then_some(out))
}

pub fn report(
    conn: &Connection,
    id: i64,
    kind: Kind,
    seconds: u32,
    parts: &[Part],
    answers: &[Vec<Answer>],
) -> Result<Report> {
    let mut reports = Vec::with_capacity(parts.len());
    for (part, answers) in parts.iter().zip(answers) {
        let each = part.section.size().1;
        let mut questions = Vec::with_capacity(part.questions.len());
        for (q, answer) in part.questions.iter().zip(answers) {
            let key = q.key.clone();
            questions.push(Marked {
                outcome: outcome(q, answer),
                prompt: q.asked.prompt.clone(),
                hint: q.asked.hint.clone(),
                given: given(q, answer),
                correct: key.accepted.into_iter().next().unwrap_or_default(),
                why: key.why,
                pinyin: key.pinyin,
                meaning: key.meaning,
                link: key.link,
                handwriting: handwriting(conn, q, answer)?,
            });
        }
        let right = questions.iter().filter(|m| m.outcome.scores()).count();
        reports.push(PartReport {
            section: part.section,
            points: right as u32 * each,
            max: questions.len() as u32 * each,
            questions,
        });
    }
    Ok(Report {
        id,
        kind,
        points: reports.iter().map(|p| p.points).sum(),
        max: reports.iter().map(|p| p.max).sum(),
        seconds,
        parts: reports,
    })
}
