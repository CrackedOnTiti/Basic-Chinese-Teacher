//! Checks on the exam questions: one right answer, or every accepted one.

use std::collections::{HashMap, HashSet};

use practice_core::content;
use serde_json::Value;

fn read(json: &str) -> Vec<Value> {
    serde_json::from_str(json).unwrap()
}

fn text(v: &Value) -> &str {
    v.as_str().unwrap()
}

fn texts(v: &Value) -> Vec<&str> {
    v.as_array().unwrap().iter().map(text).collect()
}

fn is_han(c: &char) -> bool {
    ('\u{4e00}'..='\u{9fff}').contains(c)
}

fn assert_three_options(q: &Value) {
    let mut options = texts(&q["wrong"]);
    options.push(text(&q["correct"]));
    let distinct: HashSet<_> = options.iter().collect();
    assert_eq!((options.len(), distinct.len()), (3, 3), "{q}");
}

#[test]
fn choices_have_three_options_and_a_reason() {
    let choices = read(include_str!("../../../content/grammar-choice.json"));
    let mut seen = HashSet::new();
    for q in &choices {
        assert_three_options(q);
        assert!(!text(&q["why"]).is_empty(), "{q}");
        let question = text(&q["question"]);
        assert!(
            question.contains('_') || question.starts_with("Which"),
            "{q}"
        );
        assert!(seen.insert((question, text(&q["correct"]))), "twice: {q}");
    }
}

#[test]
fn readings_have_seven_questions_and_aligned_pinyin() {
    for r in read(include_str!("../../../content/reading.json")) {
        let (zh, pinyin) = (text(&r["text"]), texts(&r["pinyin"]));
        assert_eq!(zh.chars().count(), pinyin.len(), "{zh}");
        for (c, p) in zh.chars().zip(pinyin) {
            assert_eq!(is_han(&c), p != "-", "{c} {p}");
        }
        let questions = r["questions"].as_array().unwrap();
        assert_eq!(questions.len(), 7);
        questions.iter().for_each(assert_three_options);
    }
}

#[test]
fn measure_words_come_from_the_bank() {
    let bank = ["个", "本", "瓶", "杯", "口", "位"];
    for q in read(include_str!("../../../content/measure-words.json")) {
        assert_eq!(text(&q["sentence"]).matches('_').count(), 1, "{q}");
        let accepted = texts(&q["accepted"]);
        assert!(!accepted.is_empty(), "{q}");
        assert!(accepted.iter().all(|m| bank.contains(m)), "{q}");
        // The first is the one to learn. A second one needs a word about it.
        assert!(accepted.len() == 1 || !text(&q["note"]).is_empty(), "{q}");
    }
}

fn sorted(s: &str) -> Vec<char> {
    let mut chars: Vec<char> = s.chars().collect();
    chars.sort_unstable();
    chars
}

#[test]
fn every_question_has_a_lesson_to_read_again() {
    let lessons = content::lessons().unwrap();
    let exists = |target: &str| {
        let points = lessons.iter().flat_map(|l| &l.points);
        points.into_iter().any(|p| p.id == target)
            || lessons.iter().any(|l| format!("l{}", l.lesson) == target)
    };
    let choices = content::choices().unwrap().into_iter().map(|q| q.point);
    let measures = content::measures().unwrap().into_iter().map(|q| q.point);
    let sentences = content::sentences().unwrap().into_iter().map(|q| q.point);
    for point in choices.chain(measures).chain(sentences) {
        assert!(exists(&point), "{point}");
    }
    let mut starts = HashSet::new();
    for r in content::readings().unwrap() {
        assert!(starts.insert(r.text.chars().take(8).collect::<String>()));
        for q in r.questions {
            assert!(exists(&q.point), "{}", q.point);
            assert!(
                q.evidence.split("……").all(|e| r.text.contains(e)),
                "{}",
                q.evidence
            );
        }
    }
}

/// Whether the words can be put in some order to give the sentence.
fn can_build(sentence: &str, words: &[&str]) -> bool {
    if words.is_empty() {
        return sentence.is_empty();
    }
    words.iter().enumerate().any(|(i, word)| {
        let mut rest = words.to_vec();
        rest.remove(i);
        let end = sentence.strip_prefix(word);
        end.is_some_and(|end| can_build(end, &rest))
    })
}

#[test]
fn accepted_orders_use_exactly_the_given_words() {
    for q in read(include_str!("../../../content/sentences.json")) {
        let words = texts(&q["words"]);
        assert_eq!(words.len(), texts(&q["pinyin"]).len(), "{q}");
        let model = words.concat();
        let mut seen = HashSet::from([model.as_str()]);
        for other in texts(&q["alsoAccepted"]) {
            assert_eq!(sorted(other), sorted(&model), "{other}");
            assert!(can_build(other, &words), "{other}");
            assert!(seen.insert(other), "twice: {other}");
        }
    }
}

#[test]
fn lookalikes_can_be_written_and_differ() {
    let strokes: HashMap<String, Value> =
        serde_json::from_str(include_str!("../../../content/strokes.json")).unwrap();
    for group in read(include_str!("../../../content/lookalikes.json")) {
        let group = group.as_array().unwrap();
        let chars: HashSet<_> = group.iter().map(|c| text(&c["char"])).collect();
        assert!(chars.len() > 1 && chars.len() == group.len(), "{chars:?}");
        assert!(chars.iter().all(|c| strokes.contains_key(*c)), "{chars:?}");
        for c in group {
            let meaning = text(&c["meaning"]);
            assert!(!text(&c["pinyin"]).is_empty() && !meaning.is_empty(), "{c}");
        }
    }
}
