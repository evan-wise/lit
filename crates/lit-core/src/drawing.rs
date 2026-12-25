//! Judges a letter drawn with a finger.
//!
//! Small children's letters are big or tiny, off to one side, squashed, leaning
//! and shaky, and their fingers leave stray marks. None of that makes a letter
//! wrong. So each letter is moved, resized and gently bent to fit the drawing as
//! well as it can, and only then compared. Stroke order and direction are ignored.
//!
//! It bends too little to turn a letter over: a `b` never passes as a `d`.
//!
//! The limits were set on made-up wonky letters (`tests/wonky.rs`), not on real
//! children's drawings.

use std::sync::LazyLock;

use crate::strokes::{Point, Stroke, from_paths, strokes};

/// How far the drawing may be from the letter, where 1 is the typical distance of
/// a letter's ink from its middle.
const CLOSE_ENOUGH: f32 = 0.28;
/// Another letter must fit this much better before the drawing is refused.
const CLEARLY_BETTER: f32 = 0.9;
/// Scribbling covers every letter, so refuse far more line than the letter needs.
/// Going over a letter twice is still fine.
const TOO_MUCH_INK: f32 = 2.5;

const POINTS: f32 = 48.0;
const ROUNDS: usize = 4;
/// How firmly the letter resists being bent to fit.
const STIFFNESS: f32 = 0.2;
/// What bending adds to the misfit.
const BENDING: f32 = 0.09;
/// What a line running the wrong way adds to the misfit.
const DIRECTION: f32 = 0.15;
/// Marks shorter than this share of the ink are dots, or slips of the finger.
const TINY: f32 = 0.06;
/// A dot is one point, but matters more than one point of a line.
const DOT_WEIGHT: f32 = 3.0;
/// What leaving out tiny marks costs, so that `i` still beats `l` for an `i`.
const IGNORING_MARKS: f32 = 0.18;
/// How many tiny marks might be the dot. Keeps a patter of taps from taking long.
const MOST_MARKS: usize = 4;

/// Other ways to write a letter that are as good, besides the one Lit teaches. A
/// backwards `s` is here because it is common and looks like no other letter.
const OTHER_WAYS: [(char, &str); 4] = [
    ('i', "M10 40 L10 100 | M10 10 A6 6 0 1 0 10.1 10"),
    (
        's',
        "M10 50 C18 36 48 36 48 54 C48 72 8 66 8 84 C8 104 42 104 52 90",
    ),
    ('t', "M24 10 L24 100 | M2 55 L46 55"),
    (
        'y',
        "M8 40 L8 60 C8 86 50 86 50 60 | M50 40 L50 112 C50 142 22 142 10 130",
    ),
];

/// Digits that are not letters, but that a drawing may be more like: a `3` is not
/// an `s`. Never asked for, only compared with. `0` and `1` are left out, as a
/// child's `o` and `l` look just like them.
const RIVALS: &str = "23456789";

static LETTERS: LazyLock<Vec<(char, Shape)>> = LazyLock::new(|| {
    ('a'..='z')
        .chain(RIVALS.chars())
        .map(|c| (c, strokes(c)))
        .chain(OTHER_WAYS.map(|(c, paths)| (c, from_paths(paths))))
        .filter_map(|(c, s)| Some((c, Shape::new(&s)?)))
        .collect()
});

/// What a drawing looks like.
pub struct Reading {
    /// Every letter and rival, and how far the drawing is from it.
    misfits: Vec<(char, f32)>,
    ink: f32,
}

impl Reading {
    /// Returns `None` if there is too little ink to tell.
    pub fn new(drawing: &[Stroke]) -> Option<Self> {
        let drawn = Shape::new(drawing)?;
        let without = without_marks(drawing);
        let misfit = |letter: &Shape| {
            without
                .iter()
                .map(|shape| letter.misfit(shape).hypot(IGNORING_MARKS))
                .fold(letter.misfit(&drawn), f32::min)
        };
        Some(Self {
            misfits: LETTERS.iter().map(|(c, l)| (*c, misfit(l))).collect(),
            ink: drawn.ink,
        })
    }

    /// Would a kind grown-up say this is a `wanted`?
    pub fn passes_as(&self, wanted: char) -> bool {
        let own = self
            .misfits
            .iter()
            .filter(|(c, _)| *c == wanted)
            .map(|(_, misfit)| *misfit)
            .fold(f32::MAX, f32::min);
        let ink = LETTERS.iter().find(|(c, _)| *c == wanted).map(|l| l.1.ink);
        let scribbled = ink.is_none_or(|ink| self.ink > ink * TOO_MUCH_INK);
        let better = |(_, other): &(char, f32)| *other < own * CLEARLY_BETTER;
        !scribbled && own <= CLOSE_ENOUGH && !self.misfits.iter().any(better)
    }
}

/// The drawing without its tiny marks, which may be slips of the finger. One of
/// them may be a real dot, so also tries keeping each in turn.
fn without_marks(drawing: &[Stroke]) -> Vec<Shape> {
    let ink = total_length(drawing);
    let (marks, lines): (Vec<&Stroke>, Vec<&Stroke>) =
        drawing.iter().partition(|s| is_tiny(s, ink));
    let keeping = |mark: Option<&Stroke>| {
        let kept: Vec<Stroke> = lines.iter().copied().chain(mark).cloned().collect();
        Shape::new(&kept)
    };
    match marks.as_slice() {
        [] => Vec::new(),
        [_] => keeping(None).into_iter().collect(),
        _ => marks
            .iter()
            .take(MOST_MARKS)
            .map(|mark| Some(*mark))
            .chain([None])
            .filter_map(keeping)
            .collect(),
    }
}

fn is_tiny(stroke: &[Point], ink: f32) -> bool {
    stroke_length(stroke) < ink * TINY
}

/// A point of ink.
struct Dab {
    at: Point,
    /// Which way the line runs, as a unit vector at twice its angle, so that up and
    /// down count as the same. Zero for a dot.
    way: Point,
    weight: f32,
}

impl Dab {
    /// How badly this matches `other`, if this were at `at`.
    fn mismatch(&self, at: Point, other: &Self) -> f32 {
        let alike = self.way.0 * other.way.0 + self.way.1 * other.way.1;
        distance_squared(at, other.at) + DIRECTION * (1.0 - alike).max(0.0) / 2.0
    }
}

/// Evenly spaced dabs about their own middle, at a typical distance of 1 from it.
struct Shape {
    dabs: Vec<Dab>,
    /// Total line length, on the same scale.
    ink: f32,
}

impl Shape {
    fn new(strokes: &[Stroke]) -> Option<Self> {
        let length = total_length(strokes);
        if length < 1.0 {
            return None;
        }
        let mut dabs: Vec<Dab> = Vec::new();
        for s in strokes.iter().filter(|s| !s.is_empty()) {
            if is_tiny(s, length) {
                dabs.push(Dab {
                    at: s[0],
                    way: (0.0, 0.0),
                    weight: DOT_WEIGHT,
                });
                continue;
            }
            let points = resample(s, length / POINTS);
            dabs.extend((0..points.len()).map(|i| {
                let from = points[i.saturating_sub(1)];
                let to = points[(i + 1).min(points.len() - 1)];
                let angle = 2.0 * (to.1 - from.1).atan2(to.0 - from.0);
                Dab {
                    at: points[i],
                    way: (angle.cos(), angle.sin()),
                    weight: 1.0,
                }
            }));
        }
        let mean =
            |pick: &dyn Fn(&Dab) -> f32| dabs.iter().map(pick).sum::<f32>() / dabs.len() as f32;
        let middle = (mean(&|d| d.at.0), mean(&|d| d.at.1));
        let size = mean(&|d| distance_squared(d.at, middle)).sqrt();
        for d in &mut dabs {
            d.at = ((d.at.0 - middle.0) / size, (d.at.1 - middle.1) / size);
        }
        Some(Self {
            dabs,
            ink: length / size,
        })
    }

    /// How far this letter is from the drawing once fitted to it. Looks both ways,
    /// so that missing parts count as much as extra ones.
    fn misfit(&self, drawn: &Self) -> f32 {
        let mut bend = Bend::NONE;
        for _ in 0..ROUNDS {
            bend = Bend::fitting(&self.matches(drawn, &bend).0);
        }
        let (_, missing, extra) = self.matches(drawn, &bend);
        let both = missing.max(extra) / 2.0 + f32::midpoint(missing, extra) / 2.0;
        (both + BENDING * bend.amount()).sqrt()
    }

    /// Pairs each dab with its best match in the other shape. Also returns the
    /// average mismatch of the letter's dabs, and of the drawing's.
    fn matches<'a>(&'a self, drawn: &'a Self, bend: &Bend) -> (Vec<Pair<'a>>, f32, f32) {
        let bent: Vec<Point> = self.dabs.iter().map(|d| bend.apply(d.at)).collect();
        let mut pairs = Vec::with_capacity(self.dabs.len() + drawn.dabs.len());
        let (mut missing, mut extra) = (Mean::default(), Mean::default());
        for (d, at) in self.dabs.iter().zip(&bent) {
            let (cost, to) = closest(drawn.dabs.iter().map(|o| (d.mismatch(*at, o), o)));
            missing.add(cost, d.weight);
            pairs.push((d.at, to.at, d.weight));
        }
        for o in &drawn.dabs {
            let mine = self.dabs.iter().zip(&bent);
            let (cost, from) = closest(mine.map(|(d, at)| (d.mismatch(*at, o), d)));
            extra.add(cost, o.weight);
            pairs.push((from.at, o.at, o.weight));
        }
        (pairs, missing.value(), extra.value())
    }
}

fn closest<'a>(options: impl Iterator<Item = (f32, &'a Dab)>) -> (f32, &'a Dab) {
    options
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .expect("a shape has at least one dab")
}

#[derive(Default)]
struct Mean {
    sum: f32,
    weight: f32,
}

impl Mean {
    fn add(&mut self, value: f32, weight: f32) {
        self.sum += value * weight;
        self.weight += weight;
    }

    fn value(&self) -> f32 {
        self.sum / self.weight
    }
}

/// Where a point of the letter is, where it should go, and how much that matters.
type Pair<'a> = (Point, Point, f32);

/// Stretches, leans, turns and moves a letter: `x' = ax + by + c` for each of x and y.
struct Bend([[f32; 3]; 2]);

impl Bend {
    const NONE: Self = Self([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]);

    fn apply(&self, (x, y): Point) -> Point {
        let [a, b] = self.0.map(|r| r[0] * x + r[1] * y + r[2]);
        (a, b)
    }

    /// How far from its own shape. Moving and resizing do not count.
    fn amount(&self) -> f32 {
        let [[a, b, _], [c, d, _]] = self.0;
        ((a - d).powi(2) + (b + c).powi(2) + (c - b).powi(2)) / 2.0
    }

    /// The least squares fit, held back by [`STIFFNESS`].
    fn fitting(pairs: &[Pair]) -> Self {
        let hold = STIFFNESS * pairs.iter().map(|p| p.2).sum::<f32>();
        let mut left = [[hold, 0.0, 0.0], [0.0, hold, 0.0], [0.0; 3]];
        let mut right = [[hold, 0.0, 0.0], [0.0, hold, 0.0]];
        for ((x, y), to, weight) in pairs {
            let from = [*x, *y, 1.0];
            for r in 0..3 {
                for c in 0..3 {
                    left[r][c] += weight * from[r] * from[c];
                }
                right[0][r] += weight * from[r] * to.0;
                right[1][r] += weight * from[r] * to.1;
            }
        }
        let whole = determinant(&left);
        Self(right.map(|side| {
            // Cramer's rule.
            [0, 1, 2].map(|c| {
                let mut m = left;
                for r in 0..3 {
                    m[r][c] = side[r];
                }
                determinant(&m) / whole
            })
        }))
    }
}

fn determinant(m: &[[f32; 3]; 3]) -> f32 {
    let minor = |a: usize, b: usize| m[1][a] * m[2][b] - m[1][b] * m[2][a];
    m[0][0] * minor(1, 2) - m[0][1] * minor(0, 2) + m[0][2] * minor(0, 1)
}

fn total_length(strokes: &[Stroke]) -> f32 {
    strokes.iter().map(|s| stroke_length(s)).sum()
}

fn distance_squared(a: Point, b: Point) -> f32 {
    (a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)
}

fn gap(a: Point, b: Point) -> f32 {
    distance_squared(a, b).sqrt()
}

fn stroke_length(s: &[Point]) -> f32 {
    s.windows(2).map(|w| gap(w[0], w[1])).sum()
}

/// Points every `step` along a stroke. A dot still yields its single point.
fn resample(s: &[Point], step: f32) -> Vec<Point> {
    let mut out: Vec<Point> = s.first().copied().into_iter().collect();
    let mut until_next = step;
    for w in s.windows(2) {
        let len = gap(w[0], w[1]);
        let mut at = until_next;
        while at <= len {
            let t = at / len;
            out.push((
                w[0].0 + (w[1].0 - w[0].0) * t,
                w[0].1 + (w[1].1 - w[0].1) * t,
            ));
            at += step;
        }
        until_next = at - len;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The letter, gone over this many times without lifting the finger.
    fn gone_over(ch: char, times: usize) -> Vec<Stroke> {
        let over = |s: Stroke| {
            let back: Stroke = s.iter().rev().copied().collect();
            let ways = [s, back].into_iter().cycle().take(times);
            ways.flatten().collect()
        };
        strokes(ch).into_iter().map(over).collect()
    }

    #[test]
    fn going_over_a_letter_twice_is_fine_but_scribbling_is_not() {
        for ch in ['l', 'o', 'm', 'w'] {
            let passes = |times| Reading::new(&gone_over(ch, times)).unwrap().passes_as(ch);
            assert!(passes(1) && passes(2), "{ch}");
            assert!(!passes(3), "{ch}");
        }
    }

    #[test]
    fn a_touch_is_too_little_to_judge() {
        assert!(Reading::new(&[]).is_none());
        assert!(Reading::new(&[vec![(5.0, 5.0)]]).is_none());
    }

    #[test]
    fn only_letters_that_are_taught_can_be_drawn() {
        let three = Reading::new(&strokes('3')).unwrap();
        assert!(('a'..='z').all(|c| !three.passes_as(c)));
        assert!(!three.passes_as('?'));
    }
}
