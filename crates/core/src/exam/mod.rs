//! Exam practice: six sections, alone or together as a mock exam.

mod draw;
mod mark;
mod store;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

pub use draw::draw;
pub use mark::{Handwriting, Marked, Outcome, PartReport, Report, report};
pub use store::{
    Home, Open, Summary, add_time, discard, finish, finished, home, load, save_answer, start,
};

use crate::writing::Drawing;

/// Two hours, in seconds.
pub const TIME: u32 = 2 * 60 * 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Section {
    /// Match words to pinyin.
    Pinyin,
    /// The missing character of a word, from a bank and the pinyin.
    Characters,
    Measures,
    Choices,
    Reading,
    /// Put words in order, then write the sentence.
    Order,
    /// Characters that are easy to confuse. Practice only, not in the exam.
    Lookalikes,
}

impl Section {
    pub const EXAM: [Section; 6] = [
        Section::Pinyin,
        Section::Characters,
        Section::Measures,
        Section::Choices,
        Section::Reading,
        Section::Order,
    ];

    /// How many questions a paper has, and the points for each.
    pub fn size(self) -> (usize, u32) {
        match self {
            Section::Pinyin => (10, 1),
            Section::Characters => (10, 2),
            Section::Measures => (8, 2),
            Section::Choices => (20, 1),
            Section::Reading => (7, 2),
            Section::Order => (10, 2),
            Section::Lookalikes => (10, 1),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "kind", content = "section")]
pub enum Kind {
    Mock,
    Practice(Section),
}

impl Kind {
    pub fn sections(self) -> Vec<Section> {
        match self {
            Kind::Mock => Section::EXAM.to_vec(),
            Kind::Practice(section) => vec![section],
        }
    }
}

/// The questions of one section, with their answers. Stored whole, so a later version of the
/// content never changes a paper that was started.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Part {
    pub section: Section,
    /// Shared by all the questions, or empty when each has its own options.
    pub bank: Vec<String>,
    pub passage: Option<Passage>,
    pub questions: Vec<Question>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Passage {
    pub zh: String,
    pub py: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Question {
    pub asked: Asked,
    pub key: Key,
}

/// The part of a question that the learner sees.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Asked {
    /// With `_` for the blank. In the ordering section, the mark that ends the sentence.
    pub prompt: String,
    /// The pinyin, where the section gives it.
    pub hint: String,
    /// What to choose from, or the words to put in order.
    pub options: Vec<String>,
}

/// The part that stays hidden until the paper is finished.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Key {
    /// Tells the question apart in the history.
    pub item: String,
    /// The best answer first.
    pub accepted: Vec<String>,
    /// Every accepted answer is as good as the first.
    pub equal: bool,
    pub why: String,
    /// Pinyin of the answer or the whole sentence, when known.
    pub pinyin: String,
    pub meaning: String,
    pub link: Link,
}

/// The lesson to read again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Link {
    pub lesson: u32,
    /// None for the whole lesson.
    pub point: Option<String>,
    pub name: String,
}

/// What the learner answered so far. Everything empty is a blank question.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Answer {
    pub choice: Option<String>,
    /// Positions in the given words, in the order that the learner put them.
    pub order: Vec<usize>,
    /// Drawings for each character of a word, by the position of the word. They stay with their
    /// word when the order changes.
    pub written: BTreeMap<usize, Vec<Drawing>>,
}
