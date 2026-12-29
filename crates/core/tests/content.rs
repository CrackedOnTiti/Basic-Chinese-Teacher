//! A wrong answer key is worse than a missing question: these run on the real content.

use std::collections::HashSet;

use practice_core::content::{
    Line, characters, examples, lessons, names, sentences, similar, strokes, words,
};

fn is_han(c: &char) -> bool {
    ('\u{4e00}'..='\u{9fff}').contains(c)
}

fn assert_aligned(line: &Line) {
    let tokens: Vec<&str> = line.py.split(' ').collect();
    assert_eq!(line.zh.chars().count(), tokens.len(), "{}", line.zh);
    for (c, py) in line.zh.chars().zip(tokens) {
        assert_eq!(is_han(&c), py != "-", "{c} in {}", line.zh);
    }
}

#[test]
fn ids_are_unique() {
    let words = words().unwrap();
    let hanzi: HashSet<_> = words.iter().map(|w| &w.hanzi).collect();
    assert_eq!(hanzi.len(), words.len());
    let lessons = lessons().unwrap();
    let points: Vec<_> = lessons.iter().flat_map(|l| &l.points).collect();
    let ids: HashSet<_> = points.iter().map(|p| &p.id).collect();
    assert_eq!(ids.len(), points.len());
}

#[test]
fn lesson_pinyin_matches_every_character() {
    for l in lessons().unwrap() {
        l.dialogue.iter().for_each(assert_aligned);
        for p in l.points {
            p.examples.iter().for_each(assert_aligned);
        }
    }
}

#[test]
fn lesson_checks_have_one_right_answer() {
    for p in lessons().unwrap().into_iter().flat_map(|l| l.points) {
        let mut options: HashSet<_> = p.check.wrong.iter().collect();
        assert!(!p.check.wrong.is_empty(), "{}", p.id);
        assert_eq!(options.len(), p.check.wrong.len(), "{}", p.id);
        assert!(options.insert(&p.check.correct), "{}", p.id);
        assert_ne!(p.mistake.wrong, p.mistake.right, "{}", p.id);
    }
}

#[test]
fn a_marked_mistake_is_never_a_model() {
    let lessons = lessons().unwrap();
    let points: Vec<_> = lessons.iter().flat_map(|l| &l.points).collect();
    let models: HashSet<_> = points
        .iter()
        .flat_map(|p| p.examples.iter().map(|e| &e.zh).chain([&p.check.correct]))
        .chain(
            lessons
                .iter()
                .flat_map(|l| l.dialogue.iter().map(|d| &d.zh)),
        )
        .collect();
    for p in points {
        assert!(!models.contains(&p.mistake.wrong), "{}", p.id);
    }
}

#[test]
fn every_character_to_write_has_stroke_data() {
    let strokes = strokes().unwrap();
    let words = words().unwrap().into_iter().map(|w| w.hanzi);
    let sentences = sentences().unwrap().into_iter().map(|s| s.words.concat());
    for text in words.chain(sentences) {
        for c in text.chars().filter(is_han) {
            assert!(strokes.contains_key(&c.to_string()), "{c}");
        }
    }
}

#[test]
fn similar_words_exist() {
    let words = words().unwrap();
    let known: HashSet<_> = words.iter().map(|w| &w.hanzi).collect();
    for group in similar().unwrap() {
        assert!(group.words.len() > 1);
        for w in &group.words {
            assert!(known.contains(w), "{w}");
        }
    }
}

#[test]
fn written_examples_use_their_word() {
    let words = words().unwrap();
    let mut seen = HashSet::new();
    for e in examples().unwrap() {
        assert!(words.iter().any(|w| w.hanzi == e.word), "{}", e.word);
        assert!(e.zh.contains(&e.word), "{}", e.word);
        assert!(seen.insert(e.word));
    }
}

#[test]
fn characters_match_their_stroke_data_and_have_a_cue() {
    let strokes = strokes().unwrap();
    let mut known: Vec<_> = words().unwrap().into_iter().map(|w| w.hanzi).collect();
    known.extend(names().unwrap().into_iter().map(|w| w.hanzi));
    let mut seen = HashSet::new();
    for c in characters().unwrap() {
        let s = &strokes[&c.char];
        assert_eq!(s.strokes.len(), c.strokes, "{}", c.char);
        assert_eq!(s.medians.len(), c.strokes, "{}", c.char);
        assert!(s.medians.iter().all(|m| m.len() > 1), "{}", c.char);
        assert!(known.iter().any(|w| w.contains(&c.char)), "{}", c.char);
        assert!(seen.insert(c.char));
    }
    assert_eq!(seen.len(), strokes.len());
}
