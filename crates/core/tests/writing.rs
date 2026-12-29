//! The daily handwriting session against a real database.

mod hand;

use chrono::NaiveDate;
use fastrand::Rng;
use hand::Hand;
use practice_core::progress::Deck;
use practice_core::schedule::Progress;
use practice_core::settings::{self, Settings};
use practice_core::writing::{Card, Drawing, Session, Step, glyph};
use practice_core::{db, overview, pace};
use rusqlite::Connection;

fn day(d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2027, 1, d).unwrap()
}

fn open() -> Connection {
    let conn = db::open_in_memory().unwrap();
    let s = Settings {
        exam_date: Some(day(12)),
        ..Settings::default()
    };
    settings::set(&conn, &s).unwrap();
    conn
}

fn start(conn: &Connection, today: NaiveDate) -> Session {
    Session::start(conn, today, Rng::with_seed(4)).unwrap()
}

/// What a hurried learner draws for a character, as the screen sends it.
fn draw(conn: &Connection, char: &str, rng: &mut Rng) -> Drawing {
    let hand = Hand {
        mess: 0.8,
        points: 9,
    };
    let lines = hand.write(&glyph(conn, char).unwrap().medians, rng);
    let down = |line: Vec<(f64, f64)>| line.into_iter().map(|p| (p.0, 900.0 - p.1)).collect();
    Drawing(lines.into_iter().map(down).collect())
}

fn squares(card: &Card) -> Vec<String> {
    match card.step {
        Step::Word => card.cue.word.chars().map(String::from).collect(),
        Step::Trace | Step::Memory => vec![card.char.clone()],
    }
}

/// Writes the current card well and saves what the grader says.
fn write_well(conn: &Connection, session: &mut Session, today: NaiveDate, rng: &mut Rng) -> bool {
    let card = session.card(conn).unwrap().unwrap();
    let drawings: Vec<_> = squares(&card).iter().map(|c| draw(conn, c, rng)).collect();
    let checked = session.grade(conn, &drawings).unwrap();
    session.record(conn, checked.right, today).unwrap();
    checked.right
}

#[test]
fn a_new_character_is_traced_once_then_written_twice_from_memory() {
    let conn = open();
    let mut session = start(&conn, day(1));
    let mut rng = Rng::with_seed(1);
    let mut steps = Vec::new();
    let mut last = String::new();
    while let Some(card) = session.card(&conn).unwrap() {
        assert_eq!(card.glyph.is_some(), card.step == Step::Trace);
        if card.char == "我" {
            steps.push(card.step);
        }
        assert!(card.left < 2 || card.char != last, "no time to forget");
        last = card.char;
        write_well(&conn, &mut session, day(1), &mut rng);
    }
    assert_eq!(steps, [Step::Trace, Step::Memory, Step::Memory]);
    let progress = Deck::Writing.all(&conn).unwrap();
    assert_eq!(progress.len(), 10);
    assert!(progress.values().all(|p| p.level == 1));
}

#[test]
fn eleven_days_of_hurried_writing() {
    let conn = open();
    let mut rng = Rng::with_seed(2);
    let (mut words, mut cards) = (0, 0);
    for d in 1..=11 {
        let mut session = start(&conn, day(d));
        while let Some(card) = session.card(&conn).unwrap() {
            words += u32::from(card.step == Step::Word);
            cards += 1;
            assert!(cards < 5000, "the session never ends");
            write_well(&conn, &mut session, day(d), &mut rng);
        }
        let o = overview::get(&conn, day(d)).unwrap();
        assert_eq!((o.writing.reviews, o.writing.new), (0, 0), "day {d}");
        assert_eq!(o.characters_by_exam, Some(90), "day {d}");
    }
    assert!(words > 10, "solid characters are written in words");
    assert_eq!(Deck::Writing.all(&conn).unwrap().len(), 90);
    assert!(Deck::Words.all(&conn).unwrap().is_empty(), "separate decks");
}

#[test]
fn a_miss_is_traced_again_then_asked_from_memory() {
    let conn = open();
    Deck::Writing
        .save(&conn, "我", &Progress::known(day(1)))
        .unwrap();
    let mut session = start(&conn, day(6));
    let card = session.card(&conn).unwrap().unwrap();
    assert_eq!((card.char.as_str(), card.step), ("我", Step::Memory));
    let checked = session.grade(&conn, &[Drawing::default()]).unwrap();
    assert!(!checked.right);
    assert_eq!(checked.squares[0].verdict.missing.len(), 7);
    session.record(&conn, false, day(6)).unwrap();
    assert_eq!(Deck::Writing.get(&conn, "我").unwrap().unwrap().level, 0);
    let card = session.card(&conn).unwrap().unwrap();
    assert_eq!((card.char.as_str(), card.step), ("我", Step::Trace));
}

#[test]
fn the_learner_has_the_last_word() {
    let conn = open();
    Deck::Writing
        .save(&conn, "我", &Progress::known(day(1)))
        .unwrap();
    let mut session = start(&conn, day(6));
    assert!(session.record(&conn, true, day(6)).is_err(), "not graded");
    session.grade(&conn, &[Drawing::default()]).unwrap();
    session.record(&conn, true, day(6)).unwrap();
    assert_eq!(Deck::Writing.get(&conn, "我").unwrap().unwrap().level, 5);
    assert!(session.record(&conn, true, day(6)).is_err(), "only once");
}

#[test]
fn a_known_character_has_to_be_shown_once() {
    let conn = open();
    let mut rng = Rng::with_seed(3);
    let mut session = start(&conn, day(1));
    session.claim().unwrap();
    assert!(session.claim().is_err());
    let card = session.card(&conn).unwrap().unwrap();
    assert_eq!((card.char.as_str(), card.step), ("我", Step::Memory));
    assert!(write_well(&conn, &mut session, day(1), &mut rng));
    assert_eq!(Deck::Writing.get(&conn, "我").unwrap().unwrap().level, 4);
    assert_eq!(overview::get(&conn, day(1)).unwrap().writing.new, 10);
}

#[test]
fn a_wrong_neighbour_in_a_word_comes_back_too() {
    let conn = open();
    for c in ["我", "们"] {
        Deck::Writing
            .save(&conn, c, &Progress::known(day(1)))
            .unwrap();
    }
    let mut rng = Rng::with_seed(3);
    let mut session = start(&conn, day(6));
    let card = session.card(&conn).unwrap().unwrap();
    // Which of the two comes first depends on the shuffle.
    let (own, other) = if card.char == "我" {
        ("我", "们")
    } else {
        ("们", "我")
    };
    assert_eq!((card.step, card.cue.word.as_str()), (Step::Word, "我们"));
    let drawings = ["我", "们"].map(|c| match c == own {
        true => draw(&conn, c, &mut rng),
        false => Drawing::default(),
    });
    session.grade(&conn, &drawings).unwrap();
    session.record(&conn, false, day(6)).unwrap();
    let level = |c| Deck::Writing.get(&conn, c).unwrap().unwrap().level;
    assert_eq!((level(own), level(other)), (5, 0));
}

#[test]
fn a_right_word_counts_for_all_its_characters() {
    let conn = open();
    for c in ["我", "们"] {
        Deck::Writing
            .save(&conn, c, &Progress::known(day(1)))
            .unwrap();
    }
    let mut rng = Rng::with_seed(3);
    let mut session = start(&conn, day(6));
    assert!(write_well(&conn, &mut session, day(6), &mut rng));
    for c in ["我", "们"] {
        assert_eq!(Deck::Writing.get(&conn, c).unwrap().unwrap().level, 5);
    }
    assert!(session.card(&conn).unwrap().unwrap().new);
}

#[test]
fn bad_drawings_are_refused() {
    let conn = open();
    let mut session = start(&conn, day(1));
    assert!(session.grade(&conn, &[]).is_err());
    let huge = Drawing(vec![vec![(1.0, 1.0); 30_000]]);
    assert!(session.grade(&conn, &[huge]).is_err());
    let empty = Drawing(vec![vec![]]);
    assert!(session.grade(&conn, &[empty]).is_err());
}

#[test]
fn time_estimates_follow_the_learner() {
    let conn = open();
    let o = overview::get(&conn, day(1)).unwrap();
    assert_eq!((o.words.minutes, o.writing.minutes), (14, 12));
    for _ in 0..200 {
        pace::record(&conn, Deck::Writing, 40.0).unwrap();
        pace::record(&conn, Deck::Writing, 4000.0).unwrap();
        pace::record(&conn, Deck::Writing, f64::NAN).unwrap();
    }
    let o = overview::get(&conn, day(1)).unwrap();
    assert_eq!((o.words.minutes, o.writing.minutes), (14, 23));
}

#[test]
fn settings_from_an_older_version_still_load() {
    let conn = open();
    let old = r#"{"examDate":"2027-01-12","wordsPerDay":15,"showPinyin":false,"theme":"dark"}"#;
    conn.execute("UPDATE settings SET value = ?1 WHERE key = 'user'", [old])
        .unwrap();
    let s = settings::get(&conn).unwrap();
    assert_eq!((s.words_per_day, s.characters_per_day), (15, 10));
    assert_eq!(s.exam_date, Some(day(12)));
}
