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

#[test]
fn a_mock_survives_closing_the_app() {
    let folder = std::env::temp_dir().join(format!("practice-exam-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let path = folder.join("practice.db");
    let mut conn = db::open(&path).unwrap();
    let id = start(&mut conn, Kind::Mock, 1);
    let before = exam::load(&conn, id).unwrap();
    let picked = before.parts[3].questions[4].options[1].clone();
    exam::save_answer(&conn, id, 3, 4, &choice(&picked)).unwrap();
    assert_eq!(exam::add_time(&conn, id, 100).unwrap(), Some(TIME - 100));
    drop(conn);

    let mut conn = db::open(&path).unwrap();
    assert_eq!(
        start(&mut conn, Kind::Mock, 9),
        id,
        "goes on with the same one"
    );
    let after = exam::load(&conn, id).unwrap();
    assert_eq!(after.seconds_left, Some(TIME - 100));
    assert_eq!(after.parts[3].answers[4].choice, Some(picked));
    for (a, b) in before.parts.iter().zip(&after.parts) {
        assert_eq!((&a.questions, &a.bank), (&b.questions, &b.bank));
    }
    drop(conn);
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn the_clock_stops_at_two_hours() {
    let mut conn = db::open_in_memory().unwrap();
    let id = start(&mut conn, Kind::Mock, 1);
    assert_eq!(exam::add_time(&conn, id, TIME + 50).unwrap(), Some(0));
    let option = exam::load(&conn, id).unwrap().parts[3].questions[0].options[0].clone();
    assert!(exam::save_answer(&conn, id, 3, 0, &choice(&option)).is_err());
    let report = exam::finish(&mut conn, id, day()).unwrap();
    assert_eq!(report.seconds, TIME);
    assert!(exam::finish(&mut conn, id, day()).is_err());
    assert!(exam::add_time(&conn, id, 1).is_err());
    let practice = start(&mut conn, Kind::Practice(Section::Reading), 1);
    assert_eq!(exam::add_time(&conn, practice, 50).unwrap(), None);
}

#[test]
fn answers_that_do_not_fit_are_refused() {
    let mut conn = db::open_in_memory().unwrap();
    let id = start(&mut conn, Kind::Mock, 1);
    let save = |part, question, answer: &Answer| {
        exam::save_answer(&conn, id, part, question, answer).is_err()
    };
    let order = |order: &[usize]| Answer {
        order: order.to_vec(),
        ..Answer::default()
    };
    assert!(save(3, 0, &choice("something else")));
    assert!(save(9, 0, &Answer::default()) && save(0, 99, &Answer::default()));
    assert!(save(5, 0, &order(&[0, 0])) && save(5, 0, &order(&[50])));
    let written = Answer {
        written: BTreeMap::from([(0, vec![Drawing(vec![vec![]])])]),
        ..Answer::default()
    };
    assert!(save(5, 0, &written));
    assert!(!save(5, 0, &order(&[1])), "half a sentence is saved too");
}

#[test]
fn handwriting_is_marked_apart_from_the_points() {
    let mut conn = db::open_in_memory().unwrap();
    let id = start(&mut conn, Kind::Practice(Section::Order), 1);
    let question = &key(&conn, id)[0].questions[0];
    let words = &question.asked.options;
    let draw = |c: char| {
        let medians = glyph(&conn, &c.to_string()).unwrap().medians;
        let down = |line: Vec<(f64, f64)>| line.into_iter().map(|p| (p.0, 900.0 - p.1)).collect();
        Drawing(medians.into_iter().map(down).collect())
    };
    let mut written: BTreeMap<usize, Vec<Drawing>> = words
        .iter()
        .enumerate()
        .map(|(i, w)| (i, w.chars().map(draw).collect()))
        .collect();
    let count: usize = written.values().map(Vec::len).sum();
    // One character is only a dash, and the words are in the wrong order.
    written.get_mut(&0).unwrap()[0] = Drawing(vec![vec![(100.0, 100.0), (900.0, 100.0)]]);
    let answer = Answer {
        choice: None,
        order: (0..words.len()).collect(),
        written,
    };
    exam::save_answer(&conn, id, 0, 0, &answer).unwrap();
    let report = exam::finish(&mut conn, id, day()).unwrap();
    assert_eq!(report.points, 0);
    let marked = &report.parts[0].questions;
    let hand = marked[0].handwriting.as_ref().unwrap();
    assert_eq!(
        (hand.right, hand.written, hand.wrong.len()),
        (count - 1, count, 1)
    );
    assert!(marked[1].handwriting.is_none(), "skipped");
}

#[test]
fn many_papers_have_one_answer_to_everything() {
    let conn = db::open_in_memory().unwrap();
    let words = content::words().unwrap();
    for seed in 0..300 {
        let parts = exam::draw(&conn, Kind::Mock, &mut Rng::with_seed(seed)).unwrap();
        let bank: HashSet<String> = parts[0].bank.iter().map(|p| joined(p)).collect();
        assert_eq!(bank.len(), 10, "{:?}", parts[0].bank);
        // Whatever goes in the blank, only one choice makes a word with that pinyin.
        assert_eq!(parts[1].bank.len(), 12);
        for q in &parts[1].questions {
            let fits = |c: &&String| {
                let word = q.asked.prompt.replace('_', c);
                let same = |w: &&content::Word| joined(&w.pinyin) == joined(&q.asked.hint);
                words.iter().filter(same).any(|w| w.hanzi == word)
            };
            let fitting: Vec<_> = parts[1].bank.iter().filter(fits).collect();
            assert_eq!(fitting, [&q.key.accepted[0]], "{}", q.asked.hint);
            let same = |p: &practice_core::exam::Question| p.key.item == q.key.item;
            assert!(
                !parts[0].questions.iter().any(same),
                "given away in part one"
            );
        }
        for q in &parts[5].questions {
            assert!(!q.key.accepted.contains(&q.asked.options.concat()));
            assert!(
                q.key
                    .accepted
                    .iter()
                    .all(|a| order(&q.asked.options, a).is_some())
            );
        }
    }
}

#[test]
fn every_section_can_be_practised_alone() {
    let mut conn = db::open_in_memory().unwrap();
    for section in Section::EXAM.into_iter().chain([Section::Lookalikes]) {
        let id = start(&mut conn, Kind::Practice(section), 3);
        let (count, points) = section.size();
        let open = exam::load(&conn, id).unwrap();
        assert_eq!(
            (open.parts.len(), open.parts[0].questions.len()),
            (1, count)
        );
        assert_eq!(open.seconds_left, None);
        answer_all(&conn, id, 0);
        let report = exam::finish(&mut conn, id, day()).unwrap();
        assert_eq!(report.points, count as u32 * points);
    }
}

#[test]
fn look_alikes_do_not_show_the_answer() {
    let conn = db::open_in_memory().unwrap();
    for seed in 0..50 {
        let kind = Kind::Practice(Section::Lookalikes);
        let parts = exam::draw(&conn, kind, &mut Rng::with_seed(seed)).unwrap();
        for q in &parts[0].questions {
            assert!(!q.asked.prompt.contains(&q.key.accepted[0]));
            assert!(!q.key.link.name.is_empty());
        }
    }
}

#[test]
fn mistakes_come_back_first_then_new_questions() {
    let mut conn = db::open_in_memory().unwrap();
    let kind = Kind::Practice(Section::Choices);
    let mut seen: HashMap<String, usize> = HashMap::new();
    let items = |conn: &Connection, id| -> HashSet<String> {
        let part = &key(conn, id)[0];
        part.questions.iter().map(|q| q.key.item.clone()).collect()
    };
    let first = start(&mut conn, kind, 1);
    answer_all(&conn, first, 0);
    let wrong = key(&conn, first)[0].questions[0].clone();
    let other = wrong
        .asked
        .options
        .iter()
        .find(|o| !wrong.key.accepted.contains(o));
    exam::save_answer(&conn, first, 0, 0, &choice(other.unwrap())).unwrap();
    // A question left blank in practice counts as not seen.
    let blank = key(&conn, first)[0].questions[1].key.item.clone();
    exam::save_answer(&conn, first, 0, 1, &Answer::default()).unwrap();
    let before = items(&conn, first);
    exam::finish(&mut conn, first, day()).unwrap();
    let second = start(&mut conn, kind, 2);
    let after = items(&conn, second);
    assert!(after.contains(&wrong.key.item));
    let again: Vec<_> = after.intersection(&before).collect();
    assert!(again.iter().all(|i| **i == wrong.key.item || **i == blank));
    exam::discard(&conn, second).unwrap();
    // Every choice comes up within five papers.
    for seed in 0..5 {
        let id = start(&mut conn, kind, seed);
        answer_all(&conn, id, 0);
        items(&conn, id)
            .into_iter()
            .for_each(|i| *seen.entry(i).or_default() += 1);
        exam::finish(&mut conn, id, day()).unwrap();
    }
    assert_eq!(seen.len(), content::choices().unwrap().len());
}
