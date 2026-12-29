//! The grader against clean, hurried and wrong writing, for every character of the course.

mod hand;

use std::collections::HashMap;

use fastrand::Rng;
use hand::Hand;
use practice_core::content::{Strokes, strokes};
use practice_core::geometry::Point;
use practice_core::grading::{Mark, Verdict, grade, lines, reads_as};

const HURRIED: Hand = Hand {
    mess: 1.0,
    points: 8,
};

type Drawing = Vec<Vec<Point>>;

/// Every character, always in the same order.
fn bank() -> Vec<(String, Strokes)> {
    let mut bank: Vec<_> = strokes().unwrap().into_iter().collect();
    bank.sort_by(|a, b| a.0.cmp(&b.0));
    bank
}

fn check(drawn: &Drawing, s: &Strokes) -> Verdict {
    grade(&lines(drawn), &lines(&s.medians))
}

/// Share of drawings accepted after a change to hurried writing. The change may skip a character.
fn accepted(change: impl Fn(&mut Drawing, &Strokes, &mut Rng) -> bool) -> f64 {
    let mut rng = Rng::with_seed(3);
    let (mut right, mut all) = (0, 0);
    for (_, s) in bank() {
        for _ in 0..3 {
            let mut drawn = HURRIED.write(&s.medians, &mut rng);
            if change(&mut drawn, &s, &mut rng) {
                all += 1;
                right += u32::from(check(&drawn, &s).right);
            }
        }
    }
    assert!(all > 300);
    f64::from(right) / f64::from(all)
}

#[test]
fn a_clean_copy_is_right() {
    for (c, s) in bank() {
        let v = check(&s.medians, &s);
        assert!(v.right, "{c}");
        let good = |(i, m): (usize, &Mark)| *m == Mark::Good { stroke: i };
        assert!(v.marks.iter().enumerate().all(good), "{c} {:?}", v.marks);
    }
}

#[test]
fn hurried_writing_is_right() {
    // With three points for a stroke, a sharp corner can be lost.
    for (mess, points, allowed) in [(0.5, 20, 0), (1.0, 12, 3), (1.4, 5, 18), (1.0, 3, 27)] {
        let hand = Hand { mess, points };
        let mut rng = Rng::with_seed(1);
        let mut wrong = Vec::new();
        for (c, s) in bank() {
            for _ in 0..3 {
                if !check(&hand.write(&s.medians, &mut rng), &s).right {
                    wrong.push(c.clone());
                }
            }
        }
        assert!(wrong.len() <= allowed, "{mess} {points}: {wrong:?}");
    }
}

#[test]
fn missing_and_extra_strokes_are_wrong() {
    let missing = accepted(|d, _, rng| {
        d.remove(rng.usize(..d.len()));
        !d.is_empty()
    });
    assert!(missing < 0.01, "{missing}");
    let extra = accepted(|d, _, rng| {
        let (x, y) = (200.0 + rng.f64() * 500.0, 100.0 + rng.f64() * 500.0);
        d.push(vec![(x, y), (x + 200.0, y + 100.0)]);
        true
    });
    assert!(extra < 0.01, "{extra}");
}

#[test]
fn turned_and_shrunk_strokes_are_wrong() {
    let change = |f: fn(f64, f64) -> Point| {
        accepted(move |d, s, rng| {
            let k = rng.usize(..d.len());
            let Point2(x, y) = middle(&d[k]);
            for p in &mut d[k] {
                let q = f(p.0 - x, p.1 - y);
                *p = (x + q.0, y + q.1);
            }
            s.strokes.len() > 1 && lines(&s.medians)[k].length > 200.0
        })
    };
    let turned = change(|x, y| (-y, x));
    assert!(turned < 0.05, "{turned}");
    let shrunk = change(|x, y| (x * 0.35, y * 0.35));
    assert!(shrunk < 0.1, "{shrunk}");
}

struct Point2(f64, f64);

fn middle(line: &[Point]) -> Point2 {
    let n = line.len() as f64;
    Point2(
        line.iter().map(|p| p.0).sum::<f64>() / n,
        line.iter().map(|p| p.1).sum::<f64>() / n,
    )
}

#[test]
fn a_pen_that_skips_or_drags_is_forgiven() {
    let joined = accepted(|d, _, rng| {
        if d.len() < 2 {
            return false;
        }
        let k = rng.usize(..d.len() - 1);
        let next = d.remove(k + 1);
        d[k].extend(next);
        true
    });
    assert!(joined > 0.97, "{joined}");
    let split = accepted(|d, s, rng| {
        let k = rng.usize(..d.len());
        let rest = d[k].split_off(4);
        d.insert(k + 1, rest);
        lines(&s.medians)[k].length > 250.0
    });
    assert!(split > 0.97, "{split}");
    let slips = accepted(|d, _, rng| {
        let at = (rng.f64() * 1000.0, rng.f64() * 800.0);
        d.insert(rng.usize(..=d.len()), vec![at]);
        true
    });
    assert!(slips > 0.97, "{slips}");
}

#[test]
fn order_and_direction_are_pointed_out() {
    let bank: HashMap<_, _> = bank().into_iter().collect();
    let ten = &bank["十"];
    let mut drawn = ten.medians.clone();
    drawn.swap(0, 1);
    let v = check(&drawn, ten);
    assert!(v.right);
    assert!(v.marks.iter().any(|m| matches!(m, Mark::OutOfOrder { .. })));
    let mut drawn = ten.medians.clone();
    drawn[0].reverse();
    let v = check(&drawn, ten);
    assert!(v.right);
    assert_eq!(v.marks[0], Mark::Backwards { stroke: 0 });
}

#[test]
fn the_wrong_stroke_is_named() {
    let bank: HashMap<_, _> = bank().into_iter().collect();
    let three = &bank["三"];
    let v = check(&three.medians[..2].to_vec(), three);
    assert!(!v.right);
    assert_eq!(v.missing.len(), 1);
    // The upright of 十 drawn as a slant.
    let ten = &bank["十"];
    let drawn = vec![ten.medians[0].clone(), vec![(250.0, 700.0), (780.0, 100.0)]];
    assert_eq!(check(&drawn, ten).marks[1], Mark::Wrong { stroke: 1 });
}

#[test]
fn another_character_is_recognised() {
    let bank = bank();
    let all: Vec<_> = bank.iter().map(|(c, s)| (c, lines(&s.medians))).collect();
    let find = |c: &str| &all.iter().find(|(name, _)| *name == c).unwrap().1;
    let others = |c: &str| {
        let c = c.to_string();
        all.iter()
            .filter(move |(name, _)| **name != c)
            .map(|(name, l)| (*name, l.as_slice()))
    };
    let mut rng = Rng::with_seed(5);
    for (wanted, written) in [("人", "八"), ("天", "元"), ("牛", "午"), ("我", "角")] {
        let medians = &bank.iter().find(|(c, _)| c == written).unwrap().1.medians;
        for _ in 0..20 {
            let drawn = lines(&HURRIED.write(medians, &mut rng));
            let seen = reads_as(&drawn, find(wanted), others(wanted));
            assert_eq!(seen.map(String::as_str), Some(written));
        }
    }
    let scribble = lines(&[vec![(300.0, 700.0), (500.0, 500.0), (700.0, 680.0)]]);
    assert_eq!(reads_as(&scribble, find("你"), others("你")), None);
    for (c, s) in &bank {
        let drawn = lines(&HURRIED.write(&s.medians, &mut rng));
        assert_eq!(reads_as(&drawn, find(c), others(c)), None, "{c}");
    }
}

#[test]
fn nonsense_is_wrong_and_never_panics() {
    let mut rng = Rng::with_seed(9);
    for (_, s) in bank() {
        assert!(!check(&vec![], &s).right);
        let drawn: Drawing = (0..rng.usize(..40))
            .map(|_| {
                let n = rng.usize(..30);
                let mut at = || rng.f64() * 1024.0;
                (0..n).map(|_| (at(), at())).collect()
            })
            .collect();
        assert!(!check(&drawn, &s).right);
    }
}
