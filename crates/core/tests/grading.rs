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
