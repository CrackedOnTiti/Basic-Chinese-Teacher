//! Comparing hand-drawn lines with the strokes of a character.

pub type Point = (f64, f64);

/// Every line is compared through this many points, spread evenly along it.
const SAMPLES: usize = 24;
/// Lines shorter than this are dots: their direction and exact length mean little.
const DOT: f64 = 150.0;

/// A line as evenly spread points.
#[derive(Debug, Clone)]
pub struct Line {
    pub points: Vec<Point>,
    pub length: f64,
}

/// How far a drawn line is from a stroke.
#[derive(Debug, Clone, Copy)]
pub struct Gap {
    /// Mean distance between the two, in units of a 1024 wide square.
    pub place: f64,
    /// The same with both centred on each other, as a share of the stroke's length.
    pub shape: f64,
    /// How many times shorter or longer it is. 1 for dots.
    pub stretch: f64,
    /// Radians between the two, for strokes that are more or less straight. 0 for the others.
    pub lean: f64,
    pub backwards: bool,
}

fn distance(a: Point, b: Point) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

impl Line {
    /// None without any usable point.
    pub fn new(raw: &[Point]) -> Option<Line> {
        let raw: Vec<Point> = raw
            .iter()
            .copied()
            .filter(|p| p.0.is_finite() && p.1.is_finite())
            .collect();
        let first = *raw.first()?;
        let length = raw.windows(2).map(|w| distance(w[0], w[1])).sum();
        let step = length / (SAMPLES - 1) as f64;
        let mut points = vec![first];
        let mut walked = 0.0;
        for w in raw.windows(2) {
            let part = distance(w[0], w[1]);
            while points.len() < SAMPLES - 1 && walked + part >= step * points.len() as f64 {
                let t = (step * points.len() as f64 - walked) / part.max(f64::EPSILON);
                points.push((
                    w[0].0 + (w[1].0 - w[0].0) * t,
                    w[0].1 + (w[1].1 - w[0].1) * t,
                ));
            }
            walked += part;
        }
        points.resize(SAMPLES, *raw.last()?);
        Some(Line { points, length })
    }

    pub fn centre(&self) -> Point {
        let n = self.points.len() as f64;
        let sum = self
            .points
            .iter()
            .fold((0.0, 0.0), |s, p| (s.0 + p.0, s.1 + p.1));
        (sum.0 / n, sum.1 / n)
    }

    pub fn map(&self, f: impl Fn(Point) -> Point) -> Line {
        let points: Vec<Point> = self.points.iter().copied().map(f).collect();
        let length = points.windows(2).map(|w| distance(w[0], w[1])).sum();
        Line { points, length }
    }

    /// From the first point to the last.
    fn reach(&self) -> Point {
        let (a, b) = (self.points[0], self.points[self.points.len() - 1]);
        (b.0 - a.0, b.1 - a.1)
    }

    fn lean(&self, stroke: &Line) -> f64 {
        const STRAIGHT: f64 = 0.8;
        let (a, b) = (self.reach(), stroke.reach());
        if stroke.length <= DOT || b.0.hypot(b.1) < STRAIGHT * stroke.length {
            return 0.0;
        }
        (a.0 * b.1 - a.1 * b.0)
            .abs()
            .atan2((a.0 * b.0 + a.1 * b.1).abs())
    }

    /// Compares this drawn line with a stroke, in both directions.
    pub fn gap(&self, stroke: &Line) -> Gap {
        let (a, b) = (self.centre(), stroke.centre());
        let offset = (b.0 - a.0, b.1 - a.1);
        let size = stroke.length.max(DOT);
        let measure = |drawn: &mut dyn Iterator<Item = &Point>| {
            let (mut place, mut shape) = (0.0, 0.0);
            for (d, s) in drawn.zip(&stroke.points) {
                place += distance(*d, *s);
                shape += distance((d.0 + offset.0, d.1 + offset.1), *s);
            }
            let n = stroke.points.len() as f64;
            (place / n, shape / n / size)
        };
        let (place, shape) = measure(&mut self.points.iter());
        let (back_place, back_shape) = measure(&mut self.points.iter().rev());
        let backwards = back_shape < shape;
        let stretch = if stroke.length > DOT {
            let ratio = self.length.max(1.0) / stroke.length;
            ratio.max(1.0 / ratio)
        } else {
            1.0
        };
        Gap {
            stretch,
            lean: self.lean(stroke),
            place: place.min(back_place),
            shape: shape.min(back_shape),
            backwards: backwards && self.length > DOT && stroke.length > DOT,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(points: &[Point]) -> Line {
        Line::new(points).unwrap()
    }

    #[test]
    fn a_fast_line_with_two_points_equals_a_slow_one() {
        let slow: Vec<Point> = (0..=100).map(|i| (f64::from(i) * 5.0, 300.0)).collect();
        let gap = line(&[(0.0, 300.0), (500.0, 300.0)]).gap(&line(&slow));
        assert!(gap.place < 1.0 && gap.shape < 0.01 && !gap.backwards);
    }

    #[test]
    fn direction_is_noticed_on_long_strokes_only() {
        let long = line(&[(0.0, 0.0), (400.0, 0.0)]);
        assert!(line(&[(400.0, 0.0), (0.0, 0.0)]).gap(&long).backwards);
        let dot = line(&[(0.0, 0.0), (80.0, -60.0)]);
        assert!(!line(&[(80.0, -60.0), (0.0, 0.0)]).gap(&dot).backwards);
    }

    #[test]
    fn a_tap_is_a_line_too() {
        let tap = line(&[(10.0, 10.0)]);
        assert_eq!((tap.points.len(), tap.length), (SAMPLES, 0.0));
        assert!(Line::new(&[]).is_none());
        assert!(Line::new(&[(f64::NAN, 1.0)]).is_none());
    }
}
