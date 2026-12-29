//! The bundled lessons and words, and loading them into the database.

use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};

use crate::Result;

const WORDS: &str = include_str!("../../../content/words.json");
const SIMILAR: &str = include_str!("../../../content/similar.json");
const LESSONS: &str = include_str!("../../../content/lessons.json");
const NAMES: &str = include_str!("../../../content/names.json");
const CHARACTERS: &str = include_str!("../../../content/characters.json");
const STROKES: &str = include_str!("../../../content/strokes.json");
const EXAMPLES: &str = include_str!("../../../content/examples.json");
const SENTENCES: &str = include_str!("../../../content/sentences.json");
const CHOICES: &str = include_str!("../../../content/grammar-choice.json");
const MEASURES: &str = include_str!("../../../content/measure-words.json");
const READINGS: &str = include_str!("../../../content/reading.json");
const LOOKALIKES: &str = include_str!("../../../content/lookalikes.json");

/// Raise this when the loading code changes what ends up in the tables.
const LOADER_VERSION: u32 = 1;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Word {
    pub hanzi: String,
    pub pinyin: String,
    pub meaning: String,
    pub lesson: u32,
}

/// Words that must never be offered as options for the same question.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Similar {
    pub words: Vec<String>,
    pub why: String,
}

/// A line of Chinese. `py` has one token per character of `zh`, with `-` for punctuation.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Line {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub who: Option<String>,
    pub zh: String,
    pub py: String,
    pub en: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mistake {
    pub wrong: String,
    pub right: String,
    pub why: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Check {
    pub question: String,
    pub correct: String,
    pub wrong: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Point {
    pub id: String,
    pub name: String,
    pub explain: String,
    pub examples: Vec<Line>,
    pub mistake: Mistake,
    pub check: Check,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Lesson {
    pub lesson: u32,
    pub title: String,
    pub title_zh: String,
    pub goal: String,
    pub points: Vec<Point>,
    pub dialogue: Vec<Line>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Sentence {
    pub words: Vec<String>,
    pub pinyin: Vec<String>,
    pub meaning: String,
    pub also_accepted: Vec<String>,
    /// The lesson point to read again, or a whole lesson such as `l8`.
    pub point: String,
}

/// A sentence with a blank `_`, or a question on its own, and three options.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Choice {
    pub question: String,
    pub correct: String,
    pub wrong: Vec<String>,
    pub why: String,
    pub point: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Measure {
    pub sentence: String,
    /// The one to learn first.
    pub accepted: Vec<String>,
    pub note: String,
    pub point: String,
    /// Every accepted word is as good as the first.
    #[serde(default)]
    pub equal: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reading {
    pub text: String,
    /// One token for each character, `-` for punctuation and digits.
    pub pinyin: Vec<String>,
    pub questions: Vec<ReadingQuestion>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReadingQuestion {
    pub question: String,
    pub correct: String,
    pub wrong: Vec<String>,
    /// The part of the text with the answer. `……` stands between two parts.
    pub evidence: String,
    pub point: String,
}

/// One of a group of characters that are easy to confuse.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lookalike {
    pub char: String,
    pub pinyin: String,
    pub meaning: String,
}

/// An example for a word that no lesson or sentence shows well.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WordExample {
    pub word: String,
    pub zh: String,
    pub pinyin: String,
    pub en: String,
}

/// A character to write by hand, in the order to learn them.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Character {
    pub char: String,
    pub lesson: u32,
    /// How many of the practice sentences use it.
    pub uses: u32,
    pub strokes: usize,
    /// Words of the course that use it.
    pub words: Vec<String>,
}

/// Outlines as SVG paths, and the line through the middle of each stroke. Both have y going up.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Strokes {
    pub strokes: Vec<String>,
    pub medians: Vec<Vec<(f64, f64)>>,
    #[serde(default)]
    pub rad_strokes: Vec<usize>,
}

pub fn words() -> Result<Vec<Word>> {
    Ok(serde_json::from_str(WORDS)?)
}

/// Names that are not on the word list but have characters to write.
pub fn names() -> Result<Vec<Word>> {
    Ok(serde_json::from_str(NAMES)?)
}

pub fn characters() -> Result<Vec<Character>> {
    Ok(serde_json::from_str(CHARACTERS)?)
}

pub fn strokes() -> Result<HashMap<String, Strokes>> {
    Ok(serde_json::from_str(STROKES)?)
}

pub fn similar() -> Result<Vec<Similar>> {
    Ok(serde_json::from_str(SIMILAR)?)
}

pub fn lessons() -> Result<Vec<Lesson>> {
    Ok(serde_json::from_str(LESSONS)?)
}

pub fn examples() -> Result<Vec<WordExample>> {
    Ok(serde_json::from_str(EXAMPLES)?)
}

pub fn sentences() -> Result<Vec<Sentence>> {
    Ok(serde_json::from_str(SENTENCES)?)
}

pub fn choices() -> Result<Vec<Choice>> {
    Ok(serde_json::from_str(CHOICES)?)
}

pub fn measures() -> Result<Vec<Measure>> {
    Ok(serde_json::from_str(MEASURES)?)
}

pub fn readings() -> Result<Vec<Reading>> {
    Ok(serde_json::from_str(READINGS)?)
}

pub fn lookalikes() -> Result<Vec<Vec<Lookalike>>> {
    Ok(serde_json::from_str(LOOKALIKES)?)
}

fn fingerprint() -> String {
    let mut h = DefaultHasher::new();
    LOADER_VERSION.hash(&mut h);
    [WORDS, SIMILAR, LESSONS, EXAMPLES, SENTENCES].hash(&mut h);
    [NAMES, CHARACTERS, STROKES].hash(&mut h);
    format!("{:016x}", h.finish())
}

/// Fills the content tables, unless they already hold this version of the content.
pub fn load(conn: &mut Connection) -> Result<()> {
    let fingerprint = fingerprint();
    let loaded: Option<String> = conn
        .query_row(
            "SELECT value FROM settings WHERE key = 'content'",
            [],
            |r| r.get(0),
        )
        .optional()?;
    if loaded.as_deref() == Some(&fingerprint) {
        return Ok(());
    }
    let words = words()?;
    let lessons = lessons()?;
    let tx = conn.transaction()?;
    tx.execute_batch(
        "DELETE FROM words; DELETE FROM similar; DELETE FROM examples;
         DELETE FROM lessons; DELETE FROM points;
         DELETE FROM characters; DELETE FROM cues;",
    )?;
    load_words(&tx, &words)?;
    load_lessons(&tx, &lessons)?;
    load_examples(&tx, &words, &lessons)?;
    load_characters(&tx, &words)?;
    tx.execute(
        "INSERT INTO settings VALUES ('content', ?1)
         ON CONFLICT (key) DO UPDATE SET value = excluded.value",
        [&fingerprint],
    )?;
    tx.commit()?;
    Ok(())
}

fn load_words(tx: &Transaction, words: &[Word]) -> Result<()> {
    let mut insert = tx.prepare("INSERT INTO words VALUES (?1, ?2, ?3, ?4, ?5)")?;
    for (pos, w) in (0u32..).zip(words) {
        insert.execute(params![w.hanzi, pos, w.pinyin, w.meaning, w.lesson])?;
    }
    let mut insert = tx.prepare("INSERT OR IGNORE INTO similar VALUES (?1, ?2)")?;
    for group in similar()? {
        for a in &group.words {
            for b in group.words.iter().filter(|b| *b != a) {
                insert.execute([a, b])?;
            }
        }
    }
    Ok(())
}

fn load_characters(tx: &Transaction, words: &[Word]) -> Result<()> {
    let names = names()?;
    let strokes = strokes()?;
    let mut character = tx.prepare("INSERT INTO characters VALUES (?1, ?2, ?3, ?4, ?5)")?;
    let mut cue = tx.prepare("INSERT INTO cues VALUES (?1, ?2, ?3, ?4, ?5)")?;
    for (pos, c) in (0u32..).zip(characters()?) {
        let Some(s) = strokes.get(&c.char) else {
            continue;
        };
        let outlines = serde_json::to_string(&s.strokes)?;
        let medians = serde_json::to_string(&s.medians)?;
        character.execute(params![c.char, pos, c.strokes as u32, outlines, medians])?;

        let mut cues: Vec<&Word> = words
            .iter()
            .chain(&names)
            .filter(|w| w.hanzi.contains(&c.char))
            .collect();
        // The character on its own is the clearest cue.
        cues.sort_by_key(|w| w.hanzi != c.char);
        for (pos, w) in (0u32..).zip(cues) {
            cue.execute(params![c.char, pos, w.hanzi, w.pinyin, w.meaning])?;
        }
    }
    Ok(())
}

fn load_lessons(tx: &Transaction, lessons: &[Lesson]) -> Result<()> {
    let mut lesson = tx.prepare("INSERT INTO lessons VALUES (?1, ?2, ?3, ?4, ?5)")?;
    let mut point = tx.prepare("INSERT INTO points VALUES (?1, ?2, ?3, ?4)")?;
    for l in lessons {
        let dialogue = serde_json::to_string(&l.dialogue)?;
        lesson.execute(params![l.lesson, l.title, l.title_zh, l.goal, dialogue])?;
        for (pos, p) in (0u32..).zip(&l.points) {
            point.execute(params![p.id, l.lesson, pos, serde_json::to_string(p)?])?;
        }
    }
    Ok(())
}

/// Stores one example for each word: a written one, or the closest line of the course.
fn load_examples(tx: &Transaction, words: &[Word], lessons: &[Lesson]) -> Result<()> {
    struct Candidate {
        lesson: Option<u32>,
        zh: String,
        pinyin: String,
        en: String,
        words: HashSet<String>,
    }
    let known: HashMap<&str, &str> = words
        .iter()
        .map(|w| (w.hanzi.as_str(), w.pinyin.as_str()))
        .collect();
    let mut candidates = Vec::new();
    for l in lessons {
        let lines = l.points.iter().flat_map(|p| &p.examples).chain(&l.dialogue);
        for line in lines.filter(|l| !l.zh.contains(|c: char| c.is_ascii_digit())) {
            candidates.push(Candidate {
                lesson: Some(l.lesson),
                words: segment(&line.zh, &known).into_iter().collect(),
                zh: line.zh.clone(),
                pinyin: line_pinyin(line, &known),
                en: line.en.clone(),
            });
        }
    }
    for s in sentences()? {
        let question = s.meaning.ends_with('?');
        candidates.push(Candidate {
            lesson: None,
            zh: s.words.concat() + if question { "？" } else { "。" },
            pinyin: capitalise(&s.pinyin.join(" ")) + if question { "?" } else { "." },
            en: s.meaning,
            words: s.words.into_iter().collect(),
        });
    }
    let written = examples()?;
    let mut insert = tx.prepare("INSERT INTO examples VALUES (?1, ?2, ?3, ?4)")?;
    for w in words {
        if let Some(e) = written.iter().find(|e| e.word == w.hanzi) {
            insert.execute([&w.hanzi, &e.zh, &e.pinyin, &e.en])?;
            continue;
        }
        let longer = |zh: &str| zh.chars().count() > w.hanzi.chars().count() + 1;
        let best = candidates
            .iter()
            .filter(|c| c.words.contains(&w.hanzi) && longer(&c.zh))
            .min_by_key(|c| match c.lesson {
                Some(l) if l == w.lesson => 0,
                None => 1,
                Some(l) => 2 + l.abs_diff(w.lesson),
            });
        if let Some(c) = best {
            insert.execute([&w.hanzi, &c.zh, &c.pinyin, &c.en])?;
        }
    }
    Ok(())
}

/// The pinyin of a line as running text: syllables joined into words, with punctuation.
fn line_pinyin(line: &Line, known: &HashMap<&str, &str>) -> String {
    let mut tokens = line.py.split(' ');
    let mut out = String::new();
    let mut sentence_start = line.zh.ends_with(['。', '？', '！']);
    for word in segment(&line.zh, known) {
        let syllables: Vec<&str> = tokens.by_ref().take(word.chars().count()).collect();
        if syllables == ["-"] {
            out.push_str(match word.as_str() {
                "，" | "、" => ",",
                "。" => ".",
                "？" => "?",
                "！" => "!",
                "：" => ":",
                other => other,
            });
            sentence_start |= matches!(word.as_str(), "。" | "？" | "！");
            continue;
        }
        if !out.is_empty() {
            out.push(' ');
        }
        // The word list has the apostrophes, as in nǚ'ér. Single syllables keep the tone they
        // have in this line, as in yì běn.
        let text = match known.get(word.as_str()) {
            Some(pinyin) if syllables.len() > 1 => pinyin.to_string(),
            _ => syllables.concat(),
        };
        out.push_str(&if sentence_start {
            capitalise(&text)
        } else {
            text
        });
        sentence_start = false;
    }
    out
}

fn capitalise(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// Splits a sentence into known words, longest first. Unknown characters stand alone.
fn segment(zh: &str, known: &HashMap<&str, &str>) -> Vec<String> {
    const LONGEST: usize = 4;
    let chars: Vec<char> = zh.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let len = (1..=LONGEST.min(chars.len() - i))
            .rev()
            .find(|&n| known.contains_key(chars[i..i + n].iter().collect::<String>().as_str()))
            .unwrap_or(1);
        out.push(chars[i..i + len].iter().collect());
        i += len;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segments_take_the_longest_word() {
        let known = ["日本", "本", "书", "图书馆", "我"].map(|w| (w, "")).into();
        assert_eq!(segment("我书", &known), ["我", "书"]);
        assert_eq!(segment("日本图书馆", &known), ["日本", "图书馆"]);
    }

    #[test]
    fn pinyin_lines_read_as_text() {
        let known = [("哪儿", "nǎr"), ("女儿", "nǚ'ér"), ("在", "zài")].into();
        let read = |zh: &str, py: &str| {
            let (zh, py) = (zh.into(), py.into());
            let line = Line {
                who: None,
                zh,
                py,
                en: String::new(),
            };
            line_pinyin(&line, &known)
        };
        assert_eq!(
            read("好！女儿在哪儿？", "hǎo - nǚ ér zài nǎ r -"),
            "Hǎo! Nǚ'ér zài nǎr?"
        );
        assert_eq!(read("一本书", "yì běn shū"), "yì běn shū");
    }
}
