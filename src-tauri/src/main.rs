#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::error::Error;
use std::path::Path;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use chrono::{Local, NaiveDate, TimeDelta};
use practice_core::exam::{self, Answer, Kind};
use practice_core::progress::Deck;
use practice_core::session::{Card, Feedback, Session};
use practice_core::settings::Settings;
use practice_core::words::ListedWord;
use practice_core::{db, lessons, overview, pace, settings, words, writing};
use rusqlite::Connection;
use tauri::{Manager, State};

/// Studying after midnight still counts for the evening before.
const DAY_STARTS_AT: TimeDelta = TimeDelta::hours(4);

fn today() -> NaiveDate {
    (Local::now() - DAY_STARTS_AT).date_naive()
}

struct Open {
    conn: Connection,
    session: Option<Session>,
    writing: Option<writing::Session>,
    /// When the current card was shown.
    shown: Option<Instant>,
    /// The paper on screen, and up to when its time was counted.
    exam: Option<(i64, Instant)>,
}

impl Open {
    /// Counts the time since the last card, then starts on the next one.
    fn next_card(&mut self, deck: Deck) -> practice_core::Result<()> {
        if let Some(shown) = self.shown.replace(Instant::now()) {
            pace::record(&self.conn, deck, shown.elapsed().as_secs_f64())?;
        }
        Ok(())
    }
}

impl Open {
    /// Counts the time spent on the paper on screen. Returns what is left of a mock.
    fn count_time(&mut self, id: i64) -> practice_core::Result<Option<u32>> {
        /// The screen calls every few seconds. After a longer gap it was not running.
        const LONGEST: Duration = Duration::from_secs(90);
        let spent = match &mut self.exam {
            Some((paper, until)) if *paper == id => {
                // Whole seconds only, the rest counts the next time.
                let spent = Duration::from_secs(until.elapsed().as_secs());
                *until += spent;
                spent.min(LONGEST)
            }
            _ => Duration::ZERO,
        };
        exam::add_time(&self.conn, id, spent.as_secs() as u32)
    }
}

/// Holds the reason when the database could not be opened, so the window can show it.
struct App(Mutex<Result<Open, String>>);

impl App {
    fn run<T>(&self, f: impl FnOnce(&mut Open) -> practice_core::Result<T>) -> Result<T, String> {
        let mut open = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        match open.as_mut() {
            Ok(open) => f(open).map_err(|e| e.to_string()),
            Err(reason) => Err(reason.clone()),
        }
    }

    fn in_session<T>(
        &self,
        f: impl FnOnce(&mut Session, &Connection) -> practice_core::Result<T>,
    ) -> Result<T, String> {
        self.run(|open| f(open.session.as_mut().ok_or_else(no_session)?, &open.conn))
    }

    fn in_writing<T>(
        &self,
        f: impl FnOnce(&mut writing::Session, &Connection) -> practice_core::Result<T>,
    ) -> Result<T, String> {
        self.run(|open| f(open.writing.as_mut().ok_or_else(no_session)?, &open.conn))
    }
}

fn no_session() -> practice_core::Error {
    practice_core::Error::Invalid("No session is open.".into())
}

#[tauri::command]
fn get_overview(app: State<App>) -> Result<overview::Overview, String> {
    app.run(|open| overview::get(&open.conn, today()))
}

#[tauri::command]
fn get_settings(app: State<App>) -> Result<Settings, String> {
    app.run(|open| settings::get(&open.conn))
}

#[tauri::command]
fn set_settings(app: State<App>, settings: Settings) -> Result<(), String> {
    app.run(|open| settings::set(&open.conn, &settings))
}

#[tauri::command]
fn list_lessons(app: State<App>) -> Result<Vec<lessons::Summary>, String> {
    app.run(|open| lessons::list(&open.conn))
}

#[tauri::command]
fn get_lesson(app: State<App>, lesson: u32) -> Result<lessons::Lesson, String> {
    app.run(|open| lessons::get(&open.conn, lesson))
}

#[tauri::command]
fn check_point(app: State<App>, point: &str, choice: &str) -> Result<lessons::Checked, String> {
    app.run(|open| lessons::check(&open.conn, point, choice, today()))
}

#[tauri::command]
fn search_words(app: State<App>, text: &str) -> Result<Vec<ListedWord>, String> {
    app.run(|open| {
        let exam = settings::get(&open.conn)?.exam_date;
        words::search(&open.conn, text, exam, today())
    })
}

#[tauri::command]
fn start_session(app: State<App>) -> Result<Option<Card>, String> {
    app.run(|open| {
        let session = Session::start(&open.conn, today(), fastrand::Rng::new())?;
        open.shown = Some(Instant::now());
        open.session.insert(session).card(&open.conn)
    })
}

#[tauri::command]
fn next_card(app: State<App>) -> Result<Option<Card>, String> {
    app.run(|open| open.next_card(Deck::Words))?;
    app.in_session(|session, conn| session.card(conn))
}

#[tauri::command]
fn learn_word(app: State<App>, hanzi: &str) -> Result<(), String> {
    app.in_session(|session, conn| session.learn(conn, hanzi, today()))
}

#[tauri::command]
fn know_word(app: State<App>, hanzi: &str) -> Result<(), String> {
    app.in_session(|session, conn| session.know(conn, hanzi, today()))
}

#[tauri::command]
fn answer_word(app: State<App>, hanzi: &str, choice: Option<&str>) -> Result<Feedback, String> {
    app.in_session(|session, conn| session.answer(conn, hanzi, choice, today()))
}

#[tauri::command]
fn start_writing(app: State<App>) -> Result<Option<writing::Card>, String> {
    app.run(|open| {
        let session = writing::Session::start(&open.conn, today(), fastrand::Rng::new())?;
        open.shown = Some(Instant::now());
        open.writing.insert(session).card(&open.conn)
    })
}

#[tauri::command]
fn next_character(app: State<App>) -> Result<Option<writing::Card>, String> {
    app.run(|open| open.next_card(Deck::Writing))?;
    app.in_writing(|session, conn| session.card(conn))
}

#[tauri::command]
fn claim_character(app: State<App>) -> Result<(), String> {
    app.in_writing(|session, _| session.claim())
}

#[tauri::command]
fn grade_writing(
    app: State<App>,
    drawings: Vec<writing::Drawing>,
) -> Result<writing::Checked, String> {
    app.in_writing(|session, conn| session.grade(conn, &drawings))
}

#[tauri::command]
fn record_writing(app: State<App>, right: bool) -> Result<(), String> {
    app.in_writing(|session, conn| session.record(conn, right, today()))
}

#[tauri::command]
fn exam_home(app: State<App>) -> Result<exam::Home, String> {
    app.run(|open| exam::home(&open.conn))
}

/// Starts a paper, or finds the open one of the same kind.
#[tauri::command]
fn start_exam(app: State<App>, kind: Kind) -> Result<i64, String> {
    app.run(|open| exam::start(&mut open.conn, kind, today(), &mut fastrand::Rng::new()))
}

#[tauri::command]
fn open_exam(app: State<App>, id: i64) -> Result<exam::Open, String> {
    app.run(|open| {
        open.exam = Some((id, Instant::now()));
        exam::load(&open.conn, id)
    })
}

#[tauri::command]
fn count_exam_time(app: State<App>, id: i64) -> Result<Option<u32>, String> {
    app.run(|open| open.count_time(id))
}

#[tauri::command]
fn save_exam_answer(
    app: State<App>,
    id: i64,
    part: usize,
    question: usize,
    answer: Answer,
) -> Result<(), String> {
    app.run(|open| exam::save_answer(&open.conn, id, part, question, &answer))
}

#[tauri::command]
fn finish_exam(app: State<App>, id: i64) -> Result<(), String> {
    app.run(|open| {
        open.count_time(id)?;
        open.exam = None;
        exam::finish(&mut open.conn, id, today()).map(|_| ())
    })
}

#[tauri::command]
fn exam_report(app: State<App>, id: i64) -> Result<exam::Report, String> {
    app.run(|open| exam::finished(&open.conn, id))
}

#[tauri::command]
fn discard_exam(app: State<App>, id: i64) -> Result<(), String> {
    app.run(|open| exam::discard(&open.conn, id))
}

fn open(folder: &Path) -> Result<Open, Box<dyn Error>> {
    std::fs::create_dir_all(folder)?;
    Ok(Open {
        conn: db::open(&folder.join("practice.db"))?,
        session: None,
        writing: None,
        shown: None,
        exam: None,
    })
}

fn main() -> tauri::Result<()> {
    tauri::Builder::default()
        .setup(|app| {
            let folder = app.path().data_dir()?.join("basic-chinese-practice");
            let open =
                open(&folder).map_err(|e| format!("Could not open {}. {e}", folder.display()));
            app.manage(App(Mutex::new(open)));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_overview,
            get_settings,
            set_settings,
            list_lessons,
            get_lesson,
            check_point,
            search_words,
            start_session,
            next_card,
            learn_word,
            know_word,
            answer_word,
            start_writing,
            next_character,
            claim_character,
            grade_writing,
            record_writing,
            exam_home,
            start_exam,
            open_exam,
            count_exam_time,
            save_exam_answer,
            finish_exam,
            exam_report,
            discard_exam,
        ])
        .run(tauri::generate_context!())
}
