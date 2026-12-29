//! Checks on the exam questions: one right answer, or every accepted one.

use std::collections::{HashMap, HashSet};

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
