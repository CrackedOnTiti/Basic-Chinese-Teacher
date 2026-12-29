//! All the logic of Basic Chinese Practice. The desktop shell only calls this crate.

pub mod content;
pub mod db;
pub mod error;
pub mod exam;
pub mod geometry;
pub mod grading;
pub mod lessons;
pub mod overview;
pub mod pace;
pub mod pinyin;
pub mod progress;
pub mod schedule;
pub mod session;
pub mod settings;
pub mod words;
pub mod writing;

pub use error::{Error, Result};
