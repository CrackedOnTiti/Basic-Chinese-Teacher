//! Drawing, answering and marking exam papers against a real database.

use std::collections::{BTreeMap, HashMap, HashSet};

use chrono::NaiveDate;
use fastrand::Rng;
use practice_core::exam::{self, Answer, Kind, Outcome, Part, Section, TIME};
use practice_core::pinyin::joined;
use practice_core::writing::{Drawing, glyph};
use practice_core::{content, db};
use rusqlite::Connection;

fn day() -> NaiveDate {
    NaiveDate::from_ymd_opt(2027, 1, 5).unwrap()
}

fn start(conn: &mut Connection, kind: Kind, seed: u64) -> i64 {
    exam::start(conn, kind, day(), &mut Rng::with_seed(seed)).unwrap()
}

/// The answers as stored in the database, which the screen never gets.
fn key(conn: &Connection, id: i64) -> Vec<Part> {
    let parts: String = conn
        .query_row("SELECT parts FROM papers WHERE id = ?1", [id], |r| r.get(0))
        .unwrap();
    serde_json::from_str(&parts).unwrap()
}

fn choice(text: &str) -> Answer {
    Answer {
        choice: Some(text.into()),
        ..Answer::default()
    }
}

/// Puts words in an order that gives the sentence.
fn order(words: &[String], sentence: &str) -> Option<Vec<usize>> {
    fn go(words: &[String], rest: &str, used: &mut Vec<usize>) -> bool {
        if used.len() == words.len() {
            return rest.is_empty();
        }
        for (i, word) in words.iter().enumerate() {
            if let Some(rest) = rest
                .strip_prefix(word.as_str())
                .filter(|_| !used.contains(&i))
            {
                used.push(i);
                if go(words, rest, used) {
                    return true;
                }
                used.pop();
            }
        }
        false
    }
    let mut used = Vec::new();
    go(words, sentence, &mut used).then_some(used)
}

/// Gives the accepted answer at that position everywhere, or the last one there is.
fn answer_all(conn: &Connection, id: i64, nth: usize) {
    for (p, part) in key(conn, id).iter().enumerate() {
        for (q, question) in part.questions.iter().enumerate() {
            let accepted = &question.key.accepted;
            let text = &accepted[nth.min(accepted.len() - 1)];
            let answer = match part.section {
                Section::Order => Answer {
                    order: order(&question.asked.options, text).unwrap(),
                    ..Answer::default()
                },
                _ => choice(text),
            };
            exam::save_answer(conn, id, p, q, &answer).unwrap();
        }
    }
}

#[test]
fn a_perfect_mock_scores_100_and_an_empty_one_0() {
    let mut conn = db::open_in_memory().unwrap();
    for (seed, answered) in [(1, true), (2, false)] {
        let id = start(&mut conn, Kind::Mock, seed);
        if answered {
            answer_all(&conn, id, 0);
        }
        let report = exam::finish(&mut conn, id, day()).unwrap();
        assert_eq!(
            (report.points, report.max),
            (if answered { 100 } else { 0 }, 100)
        );
        let max: Vec<u32> = report.parts.iter().map(|p| p.max).collect();
        assert_eq!(max, [10, 20, 16, 20, 14, 20]);
        let outcome = if answered {
            Outcome::Right
        } else {
            Outcome::Blank
        };
        let mut marked = report.parts.iter().flat_map(|p| &p.questions);
        assert!(marked.all(|m| m.outcome == outcome));
    }
    let home = exam::home(&conn).unwrap();
    assert!(home.open.is_empty());
    let points: Vec<_> = home.mocks.iter().map(|m| m.points).collect();
    assert_eq!(points, [Some(0), Some(100)]);
}

#[test]
fn a_second_best_measure_word_gets_the_points_with_a_warning() {
    let mut conn = db::open_in_memory().unwrap();
    let mut warned = 0;
    for seed in 0..6 {
        let id = start(&mut conn, Kind::Practice(Section::Measures), seed);
        answer_all(&conn, id, 1);
        let report = exam::finish(&mut conn, id, day()).unwrap();
        assert_eq!(report.points, 16);
        for m in &report.parts[0].questions {
            let family = m.correct == "口" || m.correct == "位";
            assert!(!family || (m.outcome == Outcome::Accepted && m.given == "个"));
            // A bottle or a glass of beer: neither is better.
            let equal = m.prompt.contains("啤酒") || m.prompt.contains("可乐");
            assert!(!equal || m.outcome == Outcome::Right);
            warned += u32::from(m.outcome == Outcome::Accepted);
        }
    }
    assert!(warned > 10);
}
