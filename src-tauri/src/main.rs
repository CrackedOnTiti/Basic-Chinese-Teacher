#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::error::Error;
use std::path::Path;
use std::sync::{Mutex, PoisonError};

use chrono::{Local, NaiveDate, TimeDelta};
use practice_core::session::{Card, Feedback, Session};
use practice_core::settings::Settings;
use practice_core::words::ListedWord;
use practice_core::{db, lessons, overview, settings, words};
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
        self.run(|open| match &mut open.session {
            Some(session) => f(session, &open.conn),
            None => Err(practice_core::Error::Invalid(
                "No word session is open.".into(),
            )),
        })
    }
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
        open.session.insert(session).card(&open.conn)
    })
}

#[tauri::command]
fn next_card(app: State<App>) -> Result<Option<Card>, String> {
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

fn open(folder: &Path) -> Result<Open, Box<dyn Error>> {
    std::fs::create_dir_all(folder)?;
    Ok(Open {
        conn: db::open(&folder.join("practice.db"))?,
        session: None,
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
        ])
        .run(tauri::generate_context!())
}
