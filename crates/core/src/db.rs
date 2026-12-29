//! Opening and migrating the database.
//!
//! Content tables are rebuilt whenever the bundled content changes. Progress tables only refer to
//! content by stable ids, so rebuilding never touches them.

use std::path::Path;
use std::time::Duration;

use rusqlite::Connection;

use crate::{Error, Result, content};

/// One entry per schema version. Never edit a released entry, add a new one.
const MIGRATIONS: &[&str] = &[
    "
    CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL) STRICT;

    CREATE TABLE words (
        hanzi TEXT PRIMARY KEY,
        pos INTEGER NOT NULL,
        pinyin TEXT NOT NULL,
        meaning TEXT NOT NULL,
        lesson INTEGER NOT NULL
    ) STRICT;
    CREATE TABLE similar (
        a TEXT NOT NULL,
        b TEXT NOT NULL,
        PRIMARY KEY (a, b)
    ) STRICT;
    CREATE TABLE examples (
        hanzi TEXT PRIMARY KEY,
        zh TEXT NOT NULL,
        pinyin TEXT NOT NULL,
        en TEXT NOT NULL
    ) STRICT;
    CREATE TABLE lessons (
        lesson INTEGER PRIMARY KEY,
        title TEXT NOT NULL,
        title_zh TEXT NOT NULL,
        goal TEXT NOT NULL,
        dialogue TEXT NOT NULL
    ) STRICT;
    CREATE TABLE points (
        id TEXT PRIMARY KEY,
        lesson INTEGER NOT NULL,
        pos INTEGER NOT NULL,
        body TEXT NOT NULL
    ) STRICT;

    CREATE TABLE word_progress (
        hanzi TEXT PRIMARY KEY,
        level INTEGER NOT NULL CHECK (level BETWEEN 0 AND 5),
        reviewed_on TEXT NOT NULL,
        raised_on TEXT,
        introduced_on TEXT,
        pending INTEGER NOT NULL CHECK (pending IN (0, 1))
    ) STRICT;
    CREATE TABLE point_checks (
        point TEXT PRIMARY KEY,
        right INTEGER NOT NULL CHECK (right IN (0, 1)),
        answered_on TEXT NOT NULL
    ) STRICT;
",
    "
    CREATE TABLE characters (
        char TEXT PRIMARY KEY,
        pos INTEGER NOT NULL,
        stroke_count INTEGER NOT NULL,
        strokes TEXT NOT NULL,
        medians TEXT NOT NULL
    ) STRICT;
    CREATE INDEX characters_by_count ON characters (stroke_count);
    CREATE TABLE cues (
        char TEXT NOT NULL,
        pos INTEGER NOT NULL,
        word TEXT NOT NULL,
        pinyin TEXT NOT NULL,
        meaning TEXT NOT NULL,
        PRIMARY KEY (char, pos)
    ) STRICT;

    CREATE TABLE writing_progress (
        char TEXT PRIMARY KEY,
        level INTEGER NOT NULL CHECK (level BETWEEN 0 AND 5),
        reviewed_on TEXT NOT NULL,
        raised_on TEXT,
        introduced_on TEXT,
        pending INTEGER NOT NULL CHECK (pending IN (0, 1))
    ) STRICT;

    -- Load the content again, for the new tables.
    DELETE FROM settings WHERE key = 'content';
",
    // A paper keeps its questions and answers as JSON, so new content never changes it.
    "
    CREATE TABLE papers (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        kind TEXT NOT NULL,
        started_on TEXT NOT NULL,
        finished_on TEXT,
        seconds INTEGER NOT NULL,
        points INTEGER,
        parts TEXT NOT NULL
    ) STRICT;
    CREATE UNIQUE INDEX one_open_paper ON papers (kind) WHERE finished_on IS NULL;
    CREATE TABLE paper_answers (
        paper INTEGER NOT NULL REFERENCES papers (id) ON DELETE CASCADE,
        part INTEGER NOT NULL,
        question INTEGER NOT NULL,
        answer TEXT NOT NULL,
        PRIMARY KEY (paper, part, question)
    ) STRICT;
    CREATE TABLE exam_history (
        section TEXT NOT NULL,
        item TEXT NOT NULL,
        right INTEGER NOT NULL CHECK (right IN (0, 1)),
        paper INTEGER NOT NULL,
        PRIMARY KEY (section, item)
    ) STRICT;
",
];

pub fn open(path: &Path) -> Result<Connection> {
    let conn = Connection::open(path)?;
    conn.pragma_update(None, "journal_mode", "WAL")?;
    prepare(conn)
}

pub fn open_in_memory() -> Result<Connection> {
    prepare(Connection::open_in_memory()?)
}

fn prepare(mut conn: Connection) -> Result<Connection> {
    conn.busy_timeout(Duration::from_secs(5))?;
    conn.pragma_update(None, "foreign_keys", true)?;
    migrate(&mut conn)?;
    content::load(&mut conn)?;
    Ok(conn)
}

fn migrate(conn: &mut Connection) -> Result<()> {
    let version: u32 = conn.pragma_query_value(None, "user_version", |r| r.get(0))?;
    if version as usize > MIGRATIONS.len() {
        return Err(Error::NewerDatabase);
    }
    for (next, sql) in (1u32..).zip(MIGRATIONS).skip(version as usize) {
        let tx = conn.transaction()?;
        tx.execute_batch(sql)?;
        tx.pragma_update(None, "user_version", next)?;
        tx.commit()?;
    }
    Ok(())
}
