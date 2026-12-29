//! Grading a character written by hand.
//!
//! The whole drawing is graded at once. It is first fitted to the character, so small, large or
//! off-centre writing is fine, then each drawn line is paired with the stroke it is closest to.

use serde::Serialize;

use crate::geometry::{Gap, Line, Point};

/// How far a line may be from its stroke, in units of a 1024 wide square.
const MAX_PLACE: f64 = 150.0;
/// How different its shape may be, as a share of the stroke's length.
const MAX_SHAPE: f64 = 0.22;
/// A line this many times shorter or longer than its stroke is wrong.
const MAX_STRETCH: f64 = 2.0;
/// How far a straight stroke may lean, in radians. About 34 degrees.
const MAX_LEAN: f64 = 0.6;
/// Unpaired marks shorter than this are a slip of the pen.
const SLIP: f64 = 30.0;

/// What became of a drawn line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Mark {
    Good {
        stroke: usize,
    },
    /// Right shape, drawn from the wrong end.
    Backwards {
        stroke: usize,
    },
    /// Right shape, drawn too early or too late.
    OutOfOrder {
        stroke: usize,
    },
    /// Several strokes drawn without lifting the pen.
    Joined {
        from: usize,
        to: usize,
    },
    /// A part of a stroke that was drawn in two goes.
    Split {
        stroke: usize,
    },
    /// Meant as this stroke, but not its shape or place.
    Wrong {
        stroke: usize,
    },
    Extra,
    /// A stray touch, not counted.
    Slip,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Verdict {
    /// Every stroke is there and nothing else. Order and direction don't show on paper, so they
    /// are pointed out but don't count.
    pub right: bool,
    /// One for each drawn line.
    pub marks: Vec<Mark>,
    /// Strokes with no line for them.
    pub missing: Vec<usize>,
}

/// Uniform scale, then a shift.
#[derive(Clone, Copy)]
struct Fit {
    scale: f64,
    shift: Point,
}

impl Fit {
    const NONE: Fit = Fit {
        scale: 1.0,
        shift: (0.0, 0.0),
    };

    fn apply(self, line: &Line) -> Line {
        line.map(|p| {
            (
                p.0 * self.scale + self.shift.0,
                p.1 * self.scale + self.shift.1,
            )
        })
    }

    /// The best fit of drawn points onto the points they stand for.
    fn between(pairs: &[(Point, Point)]) -> Option<Fit> {
        if pairs.is_empty() {
            return None;
        }
        let n = pairs.len() as f64;
        let mean = |f: &dyn Fn(&(Point, Point)) -> f64| pairs.iter().map(f).sum::<f64>() / n;
        let from = (mean(&|p| p.0.0), mean(&|p| p.0.1));
        let to = (mean(&|p| p.1.0), mean(&|p| p.1.1));
        let spread = mean(&|p| (p.0.0 - from.0).powi(2) + (p.0.1 - from.1).powi(2));
        let shared =
            mean(&|p| (p.0.0 - from.0) * (p.1.0 - to.0) + (p.0.1 - from.1) * (p.1.1 - to.1));
        Some(Fit::around(shared / spread.max(1.0), from, to))
    }

    fn around(scale: f64, from: Point, to: Point) -> Fit {
        let scale = scale.clamp(0.6, 3.0);
        let shift = (to.0 - from.0 * scale, to.1 - from.1 * scale);
        Fit { scale, shift }
    }

    /// Fits the frame around the drawing to the frame around the character.
    fn frames(drawn: &[Line], strokes: &[Line]) -> Option<Fit> {
        let (a, b) = (frame(drawn)?, frame(strokes)?);
        let size = |f: (Point, Point)| (f.1.0 - f.0.0).max(f.1.1 - f.0.1);
        let middle = |f: (Point, Point)| ((f.0.0 + f.1.0) / 2.0, (f.0.1 + f.1.1) / 2.0);
        Some(Fit::around(
            size(b) / size(a).max(1.0),
            middle(a),
            middle(b),
        ))
    }
}

fn frame(lines: &[Line]) -> Option<(Point, Point)> {
    let mut points = lines.iter().flat_map(|l| &l.points);
    let first = *points.next()?;
    Some(points.fold((first, first), |(low, high), p| {
        (
            (low.0.min(p.0), low.1.min(p.1)),
            (high.0.max(p.0), high.1.max(p.1)),
        )
    }))
}

/// From 0 for a perfect line to 1 at the edge of what is accepted.
fn cost(gap: Gap) -> f64 {
    let (place, shape) = (gap.place / MAX_PLACE, gap.shape / MAX_SHAPE);
    if place > 1.0 || shape > 1.0 || gap.stretch > MAX_STRETCH || gap.lean > MAX_LEAN {
        return f64::INFINITY;
    }
    (place + shape) / 2.0
}
