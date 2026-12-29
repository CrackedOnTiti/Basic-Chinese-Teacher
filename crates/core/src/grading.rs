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

/// Pairs drawn lines with strokes so that the total cost is lowest. Leaving a line or a stroke
/// alone costs 1. This is the Hungarian method on a square table padded with "alone" entries.
fn pair(costs: &[Vec<f64>], strokes: usize) -> Vec<Option<usize>> {
    let drawn = costs.len();
    let n = drawn + strokes;
    // Larger than any total, so a refused pair is never better than leaving both alone.
    let refused = 4.0 * n as f64;
    let at = |line: usize, stroke: usize| match (line < drawn, stroke < strokes) {
        (true, true) => costs[line][stroke].min(refused),
        (false, false) => 0.0,
        _ => 1.0,
    };
    let (mut u, mut v) = (vec![0.0; n + 1], vec![0.0; n + 1]);
    let mut line_of = vec![n; n + 1];
    for line in 0..n {
        let mut column = n;
        line_of[n] = line;
        let mut lowest = vec![f64::INFINITY; n + 1];
        let mut previous = vec![n; n + 1];
        let mut used = vec![false; n + 1];
        loop {
            used[column] = true;
            let row = line_of[column];
            let (mut delta, mut next) = (f64::INFINITY, n);
            for j in (0..n).filter(|&j| !used[j]) {
                let reduced = at(row, j) - u[row] - v[j];
                if reduced < lowest[j] {
                    lowest[j] = reduced;
                    previous[j] = column;
                }
                if lowest[j] < delta {
                    delta = lowest[j];
                    next = j;
                }
            }
            for j in 0..=n {
                if used[j] {
                    u[line_of[j]] += delta;
                    v[j] -= delta;
                } else {
                    lowest[j] -= delta;
                }
            }
            column = next;
            if line_of[column] == n {
                break;
            }
        }
        while column != n {
            line_of[column] = line_of[previous[column]];
            column = previous[column];
        }
        line_of[n] = n;
    }
    let mut pairs = vec![None; drawn];
    for (stroke, &line) in line_of.iter().enumerate().take(strokes) {
        if line < drawn && costs[line][stroke].is_finite() {
            pairs[line] = Some(stroke);
        }
    }
    pairs
}

/// Drawn lines after fitting, and which stroke each one is.
struct Match {
    lines: Vec<Line>,
    pairs: Vec<Option<usize>>,
    total: f64,
}

fn match_with(fit: Fit, drawn: &[Line], strokes: &[Line]) -> Match {
    let lines: Vec<Line> = drawn.iter().map(|l| fit.apply(l)).collect();
    let costs: Vec<Vec<f64>> = lines
        .iter()
        .map(|l| strokes.iter().map(|s| cost(l.gap(s))).collect())
        .collect();
    let pairs = pair(&costs, strokes.len());
    let paired: Vec<f64> = pairs
        .iter()
        .enumerate()
        .filter_map(|(line, stroke)| stroke.map(|s| costs[line][s]))
        .collect();
    let alone = lines.len() + strokes.len() - 2 * paired.len();
    Match {
        total: paired.iter().sum::<f64>() + alone as f64,
        lines,
        pairs,
    }
}

/// Tries the drawing as it is and framed like the character, and improves each fit step by step.
fn best_match(drawn: &[Line], strokes: &[Line]) -> Match {
    const STEPS: usize = 4;
    let mut best = match_with(Fit::NONE, drawn, strokes);
    let starts = [Some(Fit::NONE), Fit::frames(drawn, strokes)];
    for mut fit in starts.into_iter().flatten() {
        for _ in 0..STEPS {
            let found = match_with(fit, drawn, strokes);
            let points: Vec<(Point, Point)> = found
                .pairs
                .iter()
                .enumerate()
                .filter_map(|(line, stroke)| Some((line, (*stroke)?)))
                .flat_map(|(line, s)| {
                    let back = found.lines[line].gap(&strokes[s]).backwards;
                    let from = drawn[line].points.clone();
                    let to = strokes[s].points.iter();
                    let to: Vec<Point> = if back {
                        to.rev().copied().collect()
                    } else {
                        to.copied().collect()
                    };
                    from.into_iter().zip(to)
                })
                .collect();
            if found.total < best.total {
                best = found;
            }
            match Fit::between(&points) {
                Some(better) => fit = better,
                None => break,
            }
        }
    }
    best
}

/// The strokes of a character as lines, from their stored middle lines.
pub fn lines(medians: &[Vec<Point>]) -> Vec<Line> {
    medians.iter().filter_map(|m| Line::new(m)).collect()
}

/// How far a drawing is from a character as a whole, about 0 to 1 for each stroke.
pub fn distance(drawn: &[Line], strokes: &[Line]) -> f64 {
    best_match(drawn, strokes).total
}

/// The candidate that the drawing is clearly closer to than to the character it should be.
/// Only compares characters with the same number of strokes, such as 人 and 八.
pub fn reads_as<'a, T>(
    drawn: &[Line],
    strokes: &[Line],
    candidates: impl IntoIterator<Item = (&'a T, &'a [Line])>,
) -> Option<&'a T> {
    const CLEARLY: f64 = 0.85;
    let limit = distance(drawn, strokes) * CLEARLY;
    candidates
        .into_iter()
        .filter(|(_, other)| other.len() == strokes.len())
        .map(|(name, other)| (distance(drawn, other), name, other))
        .filter(|(d, ..)| *d < limit)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        // A scribble can be closest to something and still not be readable.
        .filter(|(.., other)| grade(drawn, other).right)
        .map(|(_, name, _)| name)
}

/// Grades drawn lines against the strokes of a character.
pub fn grade(drawn: &[Line], strokes: &[Line]) -> Verdict {
    let found = best_match(drawn, strokes);
    let mut marks: Vec<Option<Mark>> = found
        .pairs
        .iter()
        .enumerate()
        .map(|(line, stroke)| {
            let stroke = (*stroke)?;
            Some(if found.lines[line].gap(&strokes[stroke]).backwards {
                Mark::Backwards { stroke }
            } else {
                Mark::Good { stroke }
            })
        })
        .collect();
    let mut missing: Vec<usize> = (0..strokes.len())
        .filter(|s| !found.pairs.contains(&Some(*s)))
        .collect();
    find_joined(&found, strokes, &mut marks, &mut missing);
    find_split(&found, strokes, &mut marks, &mut missing);
    for (line, mark) in marks.iter_mut().enumerate() {
        if mark.is_none() && found.lines[line].length < SLIP {
            *mark = Some(Mark::Slip);
        }
    }
    find_wrong(&found, strokes, &mut marks, &mut missing);
    let mut marks: Vec<Mark> = marks
        .into_iter()
        .map(|m| m.unwrap_or(Mark::Extra))
        .collect();
    find_out_of_order(&mut marks);
    let bad = |m: &Mark| matches!(m, Mark::Wrong { .. } | Mark::Extra);
    Verdict {
        right: !strokes.is_empty() && missing.is_empty() && !marks.iter().any(bad),
        marks,
        missing,
    }
}

fn join(lines: &[Line]) -> Option<Line> {
    let points: Vec<Point> = lines.iter().flat_map(|l| l.points.clone()).collect();
    Line::new(&points)
}

/// The cost of a line with the stroke it has now.
fn cost_now(found: &Match, strokes: &[Line], line: usize) -> f64 {
    found.pairs[line].map_or(1.0, |s| cost(found.lines[line].gap(&strokes[s])))
}

/// One line that is closer to two or three strokes in a row than to one of them.
fn find_joined(
    found: &Match,
    strokes: &[Line],
    marks: &mut [Option<Mark>],
    missing: &mut Vec<usize>,
) {
    for line in 0..marks.len() {
        let own = found.pairs[line];
        let free = |s: usize| own == Some(s) || missing.contains(&s);
        let mut best = (cost_now(found, strokes, line), None);
        for from in 0..strokes.len() {
            for to in (from + 1..strokes.len()).take(2) {
                if !(from..=to).all(free) || own.is_some_and(|s| !(from..=to).contains(&s)) {
                    continue;
                }
                let Some(run) = join(&strokes[from..=to]) else {
                    continue;
                };
                let cost = cost(found.lines[line].gap(&run));
                if cost < best.0 {
                    best = (cost, Some((from, to)));
                }
            }
        }
        if let (_, Some((from, to))) = best {
            marks[line] = Some(Mark::Joined { from, to });
            missing.retain(|s| !(from..=to).contains(s));
        }
    }
}

/// Two lines in a row that make one stroke together.
fn find_split(
    found: &Match,
    strokes: &[Line],
    marks: &mut [Option<Mark>],
    missing: &mut Vec<usize>,
) {
    for line in 1..marks.len() {
        let pair = [line - 1, line];
        let stroke_of = |l: usize| match marks[l] {
            Some(Mark::Good { stroke } | Mark::Backwards { stroke }) => Some(stroke),
            _ => None,
        };
        // One of them may already be paired with the stroke, the other must be alone.
        let candidates: Vec<usize> = match pair.map(|l| (marks[l].is_none(), stroke_of(l))) {
            [(true, _), (true, _)] => missing.clone(),
            [(true, _), (_, Some(s))] | [(_, Some(s)), (true, _)] => vec![s],
            _ => continue,
        };
        let Some(whole) = join(&found.lines[line - 1..=line]) else {
            continue;
        };
        let now = pair.map(|l| cost_now(found, strokes, l));
        let best = candidates
            .into_iter()
            .map(|s| (cost(whole.gap(&strokes[s])), s))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((cost, stroke)) = best
            && cost < now[0].min(now[1])
        {
            for l in pair {
                marks[l] = Some(Mark::Split { stroke });
            }
            missing.retain(|s| *s != stroke);
        }
    }
}

/// A line left over near a stroke left over was meant as that stroke.
fn find_wrong(
    found: &Match,
    strokes: &[Line],
    marks: &mut [Option<Mark>],
    missing: &mut Vec<usize>,
) {
    const NEAR: f64 = 350.0;
    loop {
        let alone = (0..marks.len()).filter(|&l| marks[l].is_none());
        let closest = alone
            .flat_map(|l| missing.iter().map(move |&s| (l, s)))
            .map(|(l, s)| (found.lines[l].gap(&strokes[s]).place, l, s))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        match closest {
            Some((place, line, stroke)) if place < NEAR => {
                marks[line] = Some(Mark::Wrong { stroke });
                missing.retain(|s| *s != stroke);
            }
            _ => return,
        }
    }
}

/// Marks as few lines as possible, so one stroke drawn too early is one mark.
fn find_out_of_order(marks: &mut [Mark]) {
    let order: Vec<(usize, usize)> = marks
        .iter()
        .enumerate()
        .filter_map(|(line, m)| match m {
            Mark::Good { stroke } | Mark::Backwards { stroke } | Mark::Split { stroke } => {
                Some((line, *stroke))
            }
            Mark::Joined { from, .. } => Some((line, *from)),
            _ => None,
        })
        .collect();
    // The longest run of rising strokes is in order.
    let mut runs: Vec<Vec<usize>> = Vec::new();
    for (i, (_, stroke)) in order.iter().enumerate() {
        let before = runs
            .iter()
            .filter(|run| run.last().is_some_and(|&l| order[l].1 <= *stroke))
            .max_by_key(|run| run.len());
        let mut run = before.cloned().unwrap_or_default();
        run.push(i);
        runs.push(run);
    }
    let in_order = runs.into_iter().max_by_key(Vec::len).unwrap_or_default();
    for (i, (line, _)) in order.iter().enumerate() {
        if let (false, Mark::Good { stroke }) = (in_order.contains(&i), &marks[*line]) {
            marks[*line] = Mark::OutOfOrder { stroke: *stroke };
        }
    }
}
