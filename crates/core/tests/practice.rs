//! Whole flows against a real database.

use std::collections::{HashMap, HashSet};

use chrono::{Days, NaiveDate};
use fastrand::Rng;
use practice_core::progress::Deck;
use practice_core::session::{Card, Session};
use practice_core::settings::{self, Settings};
use practice_core::words::Word;
use practice_core::{Error, db, lessons, overview, pinyin, words};
use rusqlite::Connection;

fn day(d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2027, 1, d).unwrap()
}

fn with_exam(conn: &Connection, exam: Option<NaiveDate>) {
    let s = Settings {
        exam_date: exam,
        ..Settings::default()
    };
    settings::set(conn, &s).unwrap();
}

fn start(conn: &Connection, today: NaiveDate) -> Session {
    Session::start(conn, today, Rng::with_seed(7)).unwrap()
}

/// Goes through a whole session with right answers and returns the number of cards.
fn finish(conn: &Connection, today: NaiveDate) -> usize {
    let mut session = start(conn, today);
    let mut cards = 0;
    while let Some(card) = session.card(conn).unwrap() {
        cards += 1;
        assert!(cards < 5000, "the session never ends");
        match card {
            Card::New { word, .. } => session.learn(conn, &word.hanzi, today).unwrap(),
            Card::Question { word, .. } => {
                let f = session.answer(conn, &word.hanzi, Some(&word.hanzi), today);
                assert!(f.unwrap().right);
            }
        }
    }
    cards
}

#[test]
fn eleven_days_are_enough_to_make_every_word_solid() {
    let conn = db::open_in_memory().unwrap();
    with_exam(&conn, Some(day(12)));
    for d in 1..=11 {
        finish(&conn, day(d));
        let o = overview::get(&conn, day(d)).unwrap();
        assert_eq!(
            (o.words.reviews, o.words.new),
            (0, 0),
            "day {d} is not finished"
        );
    }
    let o = overview::get(&conn, day(11)).unwrap();
    assert_eq!(o.words.solid, o.words.levels.len());
}

#[test]
fn a_wrong_word_comes_back_a_few_cards_later() {
    let conn = db::open_in_memory().unwrap();
    let mut session = start(&conn, day(1));
    let mut missed: Option<String> = None;
    let mut since = 0;
    loop {
        match session.card(&conn).unwrap().unwrap() {
            Card::New { word, .. } => session.learn(&conn, &word.hanzi, day(1)).unwrap(),
            Card::Question { word, .. } if missed.as_ref() == Some(&word.hanzi) => break,
            Card::Question { word, .. } if missed.is_none() => {
                session.answer(&conn, &word.hanzi, None, day(1)).unwrap();
                missed = Some(word.hanzi);
                since = 0;
                continue;
            }
            Card::Question { word, .. } => {
                let choice = Some(word.hanzi.as_str());
                session.answer(&conn, &word.hanzi, choice, day(1)).unwrap();
            }
        }
        since += 1;
    }
    assert_eq!(since, 3);
}

#[test]
fn a_card_can_only_be_answered_once() {
    let conn = db::open_in_memory().unwrap();
    let mut session = start(&conn, day(1));
    let Some(Card::New { word, .. }) = session.card(&conn).unwrap() else {
        panic!("a new word comes first");
    };
    session.know(&conn, &word.hanzi, day(1)).unwrap();
    let again = session.know(&conn, &word.hanzi, day(1));
    assert!(matches!(again, Err(Error::Invalid(_))));
    assert_eq!(Deck::Words.all(&conn).unwrap()[&word.hanzi].level, 4);
}

#[test]
fn an_interrupted_session_keeps_its_place() {
    let conn = db::open_in_memory().unwrap();
    let mut session = start(&conn, day(1));
    let Some(Card::New { word, .. }) = session.card(&conn).unwrap() else {
        panic!("a new word comes first");
    };
    session.learn(&conn, &word.hanzi, day(1)).unwrap();
    let o = overview::get(&conn, day(1)).unwrap();
    assert_eq!((o.words.reviews, o.words.new), (1, 9));
}

/// Asks every word in every mode many times and looks for a second right option.
#[test]
fn questions_have_exactly_one_right_option() {
    let conn = db::open_in_memory().unwrap();
    let all = words::all(&conn).unwrap();
    let by_hanzi: HashMap<&str, &Word> = all.iter().map(|w| (w.hanzi.as_str(), w)).collect();
    let similar: HashSet<(String, String)> = practice_core::content::similar()
        .unwrap()
        .into_iter()
        .flat_map(|g| {
            let words = g.words;
            let pairs = words
                .iter()
                .flat_map(|a| words.iter().map(|b| (a.clone(), b.clone())));
            pairs.collect::<Vec<_>>()
        })
        .collect();
    let mut seen = HashSet::new();
    for seed in 0..5 {
        for level in 0..=5u8 {
            for w in &all {
                conn.execute(
                    "INSERT OR REPLACE INTO word_progress VALUES (?1, ?2, '2026-01-01', NULL, NULL, 0)",
                    rusqlite::params![w.hanzi, level],
                )
                .unwrap();
            }
            let mut session = Session::start(&conn, day(1), Rng::with_seed(seed)).unwrap();
            while let Some(card) = session.card(&conn).unwrap() {
                let Card::Question {
                    word,
                    mode,
                    choices,
                    ..
                } = card
                else {
                    panic!("no new words here");
                };
                let labels: HashSet<_> = choices.iter().map(|c| c.label.to_lowercase()).collect();
                assert_eq!((choices.len(), labels.len()), (4, 4), "{}", word.hanzi);
                for c in choices.iter().filter(|c| c.hanzi != word.hanzi) {
                    let other = by_hanzi[c.hanzi.as_str()];
                    assert_ne!(pinyin::joined(&other.pinyin), pinyin::joined(&word.pinyin));
                    assert_ne!(other.meaning, word.meaning);
                    assert!(!similar.contains(&(word.hanzi.clone(), c.hanzi.clone())));
                }
                seen.insert((word.hanzi.clone(), format!("{mode:?}")));
                session
                    .answer(&conn, &word.hanzi, Some(&word.hanzi), day(1))
                    .unwrap();
            }
        }
    }
    assert_eq!(seen.len(), all.len() * 4);
}

#[test]
fn search_finds_characters_english_and_plain_pinyin() {
    let conn = db::open_in_memory().unwrap();
    let find = |text: &str| -> Vec<String> {
        let found = words::search(&conn, text, None, day(1)).unwrap();
        found.into_iter().map(|w| w.word.hanzi).collect()
    };
    assert_eq!(find("tushuguan"), ["图书馆"]);
    assert_eq!(find("nver"), ["女儿"]);
    assert_eq!(find("Library"), ["图书馆"]);
    assert_eq!(find("图书"), ["图书馆"]);
    assert_eq!(find("").len(), 264);
    assert!(find("zzz").is_empty());
}

#[test]
fn progress_survives_a_content_update() {
    let dir = std::env::temp_dir().join(format!("practice-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("practice.db");
    let before = {
        let conn = db::open(&path).unwrap();
        finish(&conn, day(1));
        lessons::check(&conn, "l2-ma", "她渴吗？", day(1)).unwrap();
        // As if the last run had an older version of the content.
        conn.execute_batch(
            "UPDATE settings SET value = 'old' WHERE key = 'content';
             UPDATE words SET meaning = 'old';
             DELETE FROM points;",
        )
        .unwrap();
        Deck::Words.all(&conn).unwrap()
    };
    let conn = db::open(&path).unwrap();
    assert_eq!(Deck::Words.all(&conn).unwrap(), before);
    assert_eq!(before.len(), 10);
    assert!(
        words::all(&conn)
            .unwrap()
            .iter()
            .all(|w| w.meaning != "old")
    );
    let lesson = lessons::get(&conn, 2).unwrap();
    let ma = lesson.points.iter().find(|p| p.id == "l2-ma").unwrap();
    assert_eq!(ma.right, Some(true));
    drop(conn);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_newer_database_is_refused() {
    let dir = std::env::temp_dir().join(format!("practice-newer-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("practice.db");
    let conn = db::open(&path).unwrap();
    conn.pragma_update(None, "user_version", 99).unwrap();
    drop(conn);
    assert!(matches!(db::open(&path), Err(Error::NewerDatabase)));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn lesson_checks_are_graded_and_counted() {
    let conn = db::open_in_memory().unwrap();
    let wrong = lessons::check(&conn, "l2-ma", "吗她渴？", day(1)).unwrap();
    assert!(!wrong.right);
    assert_eq!(wrong.correct, "她渴吗？");
    let count = || {
        lessons::list(&conn)
            .unwrap()
            .iter()
            .map(|l| l.points_right)
            .sum::<u32>()
    };
    assert_eq!(count(), 0);
    assert!(
        lessons::check(&conn, "l2-ma", "她渴吗？", day(1))
            .unwrap()
            .right
    );
    assert_eq!(count(), 1);
    assert!(lessons::check(&conn, "nope", "", day(1)).is_err());
    assert_eq!(lessons::get(&conn, 0).unwrap().next, Some(1));
    assert_eq!(lessons::get(&conn, 10).unwrap().next, None);
}

#[test]
fn moving_the_exam_moves_the_reviews() {
    let conn = db::open_in_memory().unwrap();
    let p = practice_core::schedule::Progress::known(day(1));
    Deck::Words.save(&conn, "你", &p).unwrap();
    let due = |exam| words::search(&conn, "你", exam, day(1)).unwrap()[0].due;
    assert_eq!(due(None), Some(day(6)));
    assert_eq!(due(Some(day(4))), Some(day(3)));
    assert_eq!(due(Some(day(1) + Days::new(60))), Some(day(6)));
}

#[test]
fn settings_are_checked() {
    let conn = db::open_in_memory().unwrap();
    let bad = Settings {
        words_per_day: 0,
        ..Settings::default()
    };
    assert!(settings::set(&conn, &bad).is_err());
    assert_eq!(settings::get(&conn).unwrap(), Settings::default());
}

#[test]
fn every_word_has_an_example() {
    let conn = db::open_in_memory().unwrap();
    let missing: Vec<String> = conn
        .prepare("SELECT hanzi FROM words WHERE hanzi NOT IN (SELECT hanzi FROM examples)")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert!(missing.is_empty(), "{missing:?}");
}

#[test]
fn word_progress_survives_the_handwriting_migration() {
    let dir = std::env::temp_dir().join(format!("practice-v1-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("practice.db");
    let conn = db::open(&path).unwrap();
    finish(&conn, day(1));
    let before = Deck::Words.all(&conn).unwrap();
    conn.execute_batch(
        "DROP TABLE characters; DROP TABLE cues; DROP TABLE writing_progress;
         DROP TABLE paper_answers; DROP TABLE papers; DROP TABLE exam_history;
         PRAGMA user_version = 1;",
    )
    .unwrap();
    drop(conn);
    let conn = db::open(&path).unwrap();
    assert_eq!(Deck::Words.all(&conn).unwrap(), before);
    let characters: u32 = conn
        .query_row("SELECT count(*) FROM characters", [], |r| r.get(0))
        .unwrap();
    assert_eq!(characters, 295);
    std::fs::remove_dir_all(&dir).unwrap();
}
