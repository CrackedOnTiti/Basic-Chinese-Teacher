use std::fmt;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug)]
pub enum Error {
    Db(rusqlite::Error),
    Content(serde_json::Error),
    /// The database was written by a newer version of the app.
    NewerDatabase,
    /// The caller asked for something that does not exist or is out of turn.
    Invalid(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Db(e) => write!(f, "Database error: {e}"),
            Error::Content(e) => write!(f, "Content error: {e}"),
            Error::NewerDatabase => write!(
                f,
                "Your progress was saved by a newer version of this app. Update the app to open it."
            ),
            Error::Invalid(m) => write!(f, "{m}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<rusqlite::Error> for Error {
    fn from(e: rusqlite::Error) -> Self {
        Error::Db(e)
    }
}

impl From<serde_json::Error> for Error {
    fn from(e: serde_json::Error) -> Self {
        Error::Content(e)
    }
}
