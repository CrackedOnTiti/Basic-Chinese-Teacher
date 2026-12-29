//! Drawing a paper: which questions come up, and in what order.

use std::collections::{HashMap, HashSet};

use fastrand::Rng;
use rusqlite::Connection;

use super::store::{Past, history};
use super::{Asked, Key, Kind, Link, Part, Passage, Question, Section};
use crate::content::{self, Lesson, Word};
use crate::pinyin::{joined, same_sound, syllables};
use crate::{Error, Result};

/// Characters in the bank that fit no blank.
const DECOYS: usize = 2;
const MEASURE_WORDS: [&str; 6] = ["个", "本", "瓶", "杯", "口", "位"];
/// Questions of one paper with the same measure word.
const SAME_MEASURE: usize = 3;

pub fn draw(conn: &Connection, kind: Kind, rng: &mut Rng) -> Result<Vec<Part>> {
    let mut drawer = Drawer {
        lessons: content::lessons()?,
        words: content::words()?,
        past: history(conn)?,
        used: HashSet::new(),
        rng,
    };
    let parts: Vec<Part> = kind
        .sections()
        .into_iter()
        .map(|s| drawer.part(s))
        .collect::<Result<_>>()?;
    for part in &parts {
        if part.questions.len() != part.section.size().0 {
            let message = format!("Not enough questions for {:?}.", part.section);
            return Err(Error::Invalid(message));
        }
    }
    Ok(parts)
}

struct Drawer<'a> {
    lessons: Vec<Lesson>,
    words: Vec<Word>,
    past: HashMap<(Section, String), Past>,
    /// Words of the paper so far, so one section never gives away another.
    used: HashSet<String>,
    rng: &'a mut Rng,
}

impl Drawer<'_> {
    fn part(&mut self, section: Section) -> Result<Part> {
        match section {
            Section::Pinyin => self.pinyin(),
            Section::Characters => self.characters(),
            Section::Measures => self.measures(),
            Section::Choices => self.choices(),
            Section::Reading => self.reading(),
            Section::Order => self.order(),
            Section::Lookalikes => self.lookalikes(),
        }
    }

    /// Questions answered wrong first, then new ones, then the ones not seen for longest.
    fn ranked<T>(
        &mut self,
        section: Section,
        mut items: Vec<T>,
        id: impl Fn(&T) -> String,
    ) -> Vec<T> {
        self.rng.shuffle(&mut items);
        items.sort_by_cached_key(|item| match self.past.get(&(section, id(item))) {
            Some(p) if !p.right => (0, p.paper),
            None => (1, 0),
            Some(p) => (2, p.paper),
        });
        items
    }

    /// `l8-names` is a point, `l8` a whole lesson.
    fn link(&self, target: &str) -> Result<Link> {
        for l in &self.lessons {
            if target == format!("l{}", l.lesson) {
                return Ok(self.lesson_link(l.lesson));
            }
            if let Some(p) = l.points.iter().find(|p| p.id == target) {
                return Ok(Link {
                    lesson: l.lesson,
                    point: Some(p.id.clone()),
                    name: p.name.clone(),
                });
            }
        }
        Err(Error::Invalid(format!("There is no lesson {target}.")))
    }

    fn lesson_link(&self, lesson: u32) -> Link {
        let found = self.lessons.iter().find(|l| l.lesson == lesson);
        Link {
            lesson,
            point: None,
            name: found.map(|l| l.title.clone()).unwrap_or_default(),
        }
    }

    fn word_key(&self, word: &Word, answer: &str) -> Key {
        Key {
            item: word.hanzi.clone(),
            accepted: vec![answer.to_string()],
            equal: false,
            why: String::new(),
            pinyin: word.pinyin.clone(),
            meaning: word.meaning.clone(),
            link: self.lesson_link(word.lesson),
        }
    }

    /// Three options in random order.
    fn options(&mut self, correct: &str, wrong: &[String]) -> Vec<String> {
        let mut options = wrong.to_vec();
        options.push(correct.to_string());
        self.rng.shuffle(&mut options);
        options
    }

}

fn reading_id(text: &content::Reading, q: &content::ReadingQuestion) -> String {
    let start: String = text.text.chars().take(8).collect();
    format!("{start} {}", q.question)
}

fn measure_rule(word: &str) -> &'static str {
    match word {
        "本" => "本 is for books.",
        "瓶" => "瓶 is for bottles.",
        "杯" => "杯 is for cups and glasses.",
        "口" => "口 counts family members.",
        "位" => "位 is the polite one for people.",
        _ => "个 is the general one.",
    }
}
