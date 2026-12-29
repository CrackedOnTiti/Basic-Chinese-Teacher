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

    fn pinyin(&mut self) -> Result<Part> {
        let mut similar = HashSet::new();
        for group in content::similar()? {
            for a in &group.words {
                similar.extend(group.words.iter().map(|b| (a.clone(), b.clone())));
            }
        }
        // 他 and 她, or 好 and 号, can't both stand in one matching exercise.
        let clash = |a: &Word, b: &Word| {
            joined(&a.pinyin) == joined(&b.pinyin)
                || similar.contains(&(a.hanzi.clone(), b.hanzi.clone()))
        };
        let words = self.words.clone();
        let mut picked: Vec<Word> = Vec::new();
        for w in self.ranked(Section::Pinyin, words, |w| w.hanzi.clone()) {
            if picked.len() < Section::Pinyin.size().0 && !picked.iter().any(|p| clash(p, &w)) {
                picked.push(w);
            }
        }
        self.used.extend(picked.iter().map(|w| w.hanzi.clone()));
        self.rng.shuffle(&mut picked);
        let mut bank: Vec<String> = picked.iter().map(|w| w.pinyin.clone()).collect();
        self.rng.shuffle(&mut bank);
        let questions = picked.iter().map(|w| Question {
            asked: Asked {
                prompt: w.hanzi.clone(),
                hint: String::new(),
                options: Vec::new(),
            },
            key: self.word_key(w, &w.pinyin),
        });
        Ok(Part {
            section: Section::Pinyin,
            questions: questions.collect(),
            bank,
            passage: None,
        })
    }

    fn characters(&mut self) -> Result<Part> {
        let groups = content::lookalikes()?;
        let readings = self.readings(groups.iter().flatten());
        let clash = |a: &str, b: &str| {
            let of = |c| readings.get(c).into_iter().flatten();
            a == b || of(a).any(|x| of(b).any(|y| same_sound(x, y)))
        };
        let words: Vec<Word> = self
            .words
            .iter()
            .filter(|w| {
                let chars: Vec<char> = w.hanzi.chars().collect();
                let distinct = chars.iter().collect::<HashSet<_>>().len();
                // 爸爸 with one blank gives the answer away.
                chars.len() > 1
                    && distinct == chars.len()
                    && !self.used.iter().any(|u| u.contains(&w.hanzi))
            })
            .cloned()
            .collect();
        let mut picked: Vec<(Word, String)> = Vec::new();
        for w in self.ranked(Section::Characters, words, |w| w.hanzi.clone()) {
            if picked.len() == Section::Characters.size().0 {
                break;
            }
            let mut chars: Vec<String> = w.hanzi.chars().map(String::from).collect();
            self.rng.shuffle(&mut chars);
            let free = |c: &String| !picked.iter().any(|(_, p)| clash(p, c));
            if let Some(blank) = chars.into_iter().find(free) {
                picked.push((w, blank));
            }
        }
        self.used
            .extend(picked.iter().map(|(w, _)| w.hanzi.clone()));
        let mut bank: Vec<String> = picked.iter().map(|(_, c)| c.clone()).collect();
        // Decoys look like an answer, but never sound like one.
        let mut decoys: Vec<(bool, String)> = groups
            .iter()
            .flat_map(|g| {
                let alike = g.iter().any(|l| bank.contains(&l.char));
                g.iter().map(move |l| (!alike, l.char.clone()))
            })
            .collect();
        self.rng.shuffle(&mut decoys);
        decoys.sort_by_key(|(other, _)| *other);
        for (_, decoy) in decoys {
            if bank.len() < picked.len() + DECOYS && !bank.iter().any(|b| clash(b, &decoy)) {
                bank.push(decoy);
            }
        }
        self.rng.shuffle(&mut bank);
        self.rng.shuffle(&mut picked);
        let questions = picked.iter().map(|(w, blank)| Question {
            asked: Asked {
                prompt: w.hanzi.replace(blank, "_"),
                hint: w.pinyin.clone(),
                options: Vec::new(),
            },
            key: self.word_key(w, blank),
        });
        Ok(Part {
            section: Section::Characters,
            questions: questions.collect(),
            bank,
            passage: None,
        })
    }

    /// Every way each character is read in the word list and the look-alikes.
    fn readings<'l>(
        &self,
        lookalikes: impl Iterator<Item = &'l content::Lookalike>,
    ) -> HashMap<String, HashSet<String>> {
        let mut out: HashMap<String, HashSet<String>> = HashMap::new();
        let mut add = |c: String, reading: String| {
            out.entry(c).or_default().insert(reading);
        };
        for w in &self.words {
            for (c, s) in w
                .hanzi
                .chars()
                .zip(syllables(&w.hanzi, &w.pinyin).unwrap_or_default())
            {
                add(c.to_string(), s);
            }
        }
        for l in lookalikes {
            add(l.char.clone(), l.pinyin.clone());
        }
        out
    }

    fn measures(&mut self) -> Result<Part> {
        let mut counts: HashMap<String, usize> = HashMap::new();
        let mut questions = Vec::new();
        for m in self.ranked(Section::Measures, content::measures()?, |m| {
            m.sentence.clone()
        }) {
            let count = counts.entry(m.accepted[0].clone()).or_default();
            if questions.len() == Section::Measures.size().0 || *count == SAME_MEASURE {
                continue;
            }
            *count += 1;
            let why = if m.note.is_empty() {
                measure_rule(&m.accepted[0]).to_string()
            } else {
                m.note
            };
            questions.push(Question {
                asked: Asked {
                    prompt: m.sentence.clone(),
                    hint: String::new(),
                    options: Vec::new(),
                },
                key: Key {
                    link: self.link(&m.point)?,
                    item: m.sentence,
                    accepted: m.accepted,
                    equal: m.equal,
                    why,
                    pinyin: String::new(),
                    meaning: String::new(),
                },
            });
        }
        self.rng.shuffle(&mut questions);
        Ok(Part {
            section: Section::Measures,
            bank: MEASURE_WORDS.map(String::from).to_vec(),
            passage: None,
            questions,
        })
    }

    fn choices(&mut self) -> Result<Part> {
        // Some questions only differ in their options.
        let id = |c: &content::Choice| format!("{} {}", c.question, c.correct);
        let mut picked = self.ranked(Section::Choices, content::choices()?, id);
        picked.truncate(Section::Choices.size().0);
        self.rng.shuffle(&mut picked);
        let mut questions = Vec::new();
        for c in picked {
            questions.push(Question {
                asked: Asked {
                    options: self.options(&c.correct, &c.wrong),
                    prompt: c.question.clone(),
                    hint: String::new(),
                },
                key: Key {
                    item: id(&c),
                    link: self.link(&c.point)?,
                    accepted: vec![c.correct],
                    equal: false,
                    why: c.why,
                    pinyin: String::new(),
                    meaning: String::new(),
                },
            });
        }
        Ok(Part {
            section: Section::Choices,
            bank: Vec::new(),
            passage: None,
            questions,
        })
    }

    /// One text. Unlike single questions, a new text comes before one with mistakes: the same
    /// text again would only test the memory of it.
    fn reading(&mut self) -> Result<Part> {
        let mut readings = content::readings()?;
        self.rng.shuffle(&mut readings);
        let last = |r: &content::Reading| {
            let ids = r.questions.iter().map(|q| reading_id(r, q));
            let past = ids.filter_map(|id| self.past.get(&(Section::Reading, id)));
            past.map(|p| p.paper).max()
        };
        let text = readings
            .iter()
            .min_by_key(|r| last(r))
            .ok_or_else(|| Error::Invalid("There is no text to read.".into()))?;
        let mut questions = Vec::new();
        for q in &text.questions {
            questions.push(Question {
                asked: Asked {
                    prompt: q.question.clone(),
                    hint: String::new(),
                    options: self.options(&q.correct, &q.wrong),
                },
                key: Key {
                    item: reading_id(text, q),
                    accepted: vec![q.correct.clone()],
                    equal: false,
                    why: format!("In the text: {}", q.evidence),
                    pinyin: String::new(),
                    meaning: String::new(),
                    link: self.link(&q.point)?,
                },
            });
        }
        Ok(Part {
            section: Section::Reading,
            bank: Vec::new(),
            passage: Some(Passage {
                zh: text.text.clone(),
                py: text.pinyin.join(" "),
            }),
            questions,
        })
    }

    fn order(&mut self) -> Result<Part> {
        let sentences = content::sentences()?;
        let mut picked = self.ranked(Section::Order, sentences, |s| s.words.concat());
        picked.truncate(Section::Order.size().0);
        self.rng.shuffle(&mut picked);
        let mut questions = Vec::new();
        for s in picked {
            let mut accepted = vec![s.words.concat()];
            accepted.extend(s.also_accepted);
            let mut options = s.words;
            while accepted.contains(&options.concat()) {
                self.rng.shuffle(&mut options);
            }
            let question = s.meaning.ends_with('?');
            questions.push(Question {
                asked: Asked {
                    prompt: if question { "？" } else { "。" }.into(),
                    hint: String::new(),
                    options,
                },
                key: Key {
                    item: accepted[0].clone(),
                    accepted,
                    equal: true,
                    why: String::new(),
                    pinyin: s.pinyin.join(" "),
                    meaning: s.meaning,
                    link: self.link(&s.point)?,
                },
            });
        }
        Ok(Part {
            section: Section::Order,
            bank: Vec::new(),
            passage: None,
            questions,
        })
    }

    fn lookalikes(&mut self) -> Result<Part> {
        let groups = content::lookalikes()?;
        let all: Vec<(usize, usize)> = groups
            .iter()
            .enumerate()
            .flat_map(|(g, group)| (0..group.len()).map(move |i| (g, i)))
            .collect();
        let id = |(g, i): &(usize, usize)| {
            let group: String = groups[*g].iter().map(|l| l.char.as_str()).collect();
            format!("{} {group}", groups[*g][*i].char)
        };
        let mut seen = HashSet::new();
        let mut picked = self.ranked(Section::Lookalikes, all, id);
        // One question for each group.
        picked.retain(|(g, _)| seen.insert(*g));
        picked.truncate(Section::Lookalikes.size().0);
        let mut questions = Vec::new();
        for (g, i) in picked {
            let answer = &groups[g][i];
            let mut options: Vec<String> = groups[g].iter().map(|l| l.char.clone()).collect();
            self.rng.shuffle(&mut options);
            let others = groups[g]
                .iter()
                .map(|l| format!("{} {}", l.char, l.meaning));
            let lesson = self
                .words
                .iter()
                .filter(|w| w.hanzi.contains(&answer.char))
                .map(|w| w.lesson)
                .min();
            questions.push(Question {
                asked: Asked {
                    // Some meanings name a word with the character, such as "sleep (睡觉)".
                    prompt: answer.meaning.replace(&answer.char, "_"),
                    hint: answer.pinyin.clone(),
                    options,
                },
                key: Key {
                    item: id(&(g, i)),
                    accepted: vec![answer.char.clone()],
                    equal: false,
                    why: others.collect::<Vec<_>>().join(", "),
                    pinyin: answer.pinyin.clone(),
                    meaning: answer.meaning.clone(),
                    link: self.lesson_link(lesson.unwrap_or_default()),
                },
            });
        }
        Ok(Part {
            section: Section::Lookalikes,
            bank: Vec::new(),
            passage: None,
            questions,
        })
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
