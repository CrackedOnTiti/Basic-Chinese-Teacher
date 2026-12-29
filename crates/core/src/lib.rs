//! All the logic of Basic Chinese Practice. The desktop shell only calls this crate.

pub mod error;
pub mod pinyin;
pub mod schedule;

pub use error::{Error, Result};
