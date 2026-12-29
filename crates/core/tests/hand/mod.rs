//! A clumsy hand: turns the strokes of a character into what a hurried learner draws.

use std::f64::consts::TAU;

use fastrand::Rng;
use practice_core::geometry::Point;

/// How messy the writing is. 0 is a perfect copy, 1 is hurried but readable.
#[derive(Clone, Copy)]
pub struct Hand {
    pub mess: f64,
    /// Points for each stroke. A fast mouse gives very few.
    pub points: usize,
}

fn gauss(rng: &mut Rng) -> f64 {
    (-2.0 * rng.f64().max(1e-9).ln()).sqrt() * (TAU * rng.f64()).cos()
}

fn centre(points: &[Point]) -> Point {
    let n = points.len() as f64;
    let sum = points
        .iter()
        .fold((0.0, 0.0), |s, p| (s.0 + p.0, s.1 + p.1));
    (sum.0 / n, sum.1 / n)
}

/// Scales and turns around a point, then shifts.
fn turn(points: &mut [Point], around: Point, scale: (f64, f64), angle: f64, shift: Point) {
    let (sin, cos) = angle.sin_cos();
    for p in points {
        let (x, y) = ((p.0 - around.0) * scale.0, (p.1 - around.1) * scale.1);
        *p = (
            around.0 + x * cos - y * sin + shift.0,
            around.1 + x * sin + y * cos + shift.1,
        );
    }
}

/// Points spread along a line, with the ends kept.
fn thin(line: &[Point], n: usize) -> Vec<Point> {
    let mut walked = vec![0.0];
    for w in line.windows(2) {
        walked.push(walked[walked.len() - 1] + (w[0].0 - w[1].0).hypot(w[0].1 - w[1].1));
    }
    let length = walked[walked.len() - 1];
    (0..n)
        .map(|i| {
            let at = length * i as f64 / (n - 1) as f64;
            let k = walked.partition_point(|w| *w < at).clamp(1, line.len() - 1);
            let t = (at - walked[k - 1]) / (walked[k] - walked[k - 1]).max(1e-9);
            let (a, b) = (line[k - 1], line[k]);
            (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
        })
        .collect()
}

impl Hand {
    pub fn write(self, medians: &[Vec<Point>], rng: &mut Rng) -> Vec<Vec<Point>> {
        let m = self.mess;
        let mut drawn: Vec<Vec<Point>> = medians.iter().map(|s| thin(s, self.points)).collect();
        for line in &mut drawn {
            let scale = 1.0 + 0.1 * m * gauss(rng);
            let shift = (22.0 * m * gauss(rng), 22.0 * m * gauss(rng));
            let angle = 0.1 * m * gauss(rng);
            let around = centre(line);
            turn(line, around, (scale, scale), angle, shift);
            for p in line.iter_mut() {
                *p = (p.0 + 7.0 * m * gauss(rng), p.1 + 7.0 * m * gauss(rng));
            }
        }
        // The whole character: too small, stretched, leaning and off-centre.
        let size = 1.0 - 0.45 * m * rng.f64();
        let stretch = 1.0 + 0.1 * m * gauss(rng);
        let angle = 0.05 * m * gauss(rng);
        let shift = (120.0 * m * (rng.f64() - 0.5), 120.0 * m * (rng.f64() - 0.5));
        for line in &mut drawn {
            turn(line, (512.0, 388.0), (size * stretch, size), angle, shift);
        }
        drawn
    }
}
