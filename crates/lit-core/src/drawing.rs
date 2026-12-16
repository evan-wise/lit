//! Judges a letter drawn with a finger.
//!
//! The drawing and each letter are reduced to evenly spaced points, scaled to the
//! same size and compared as clouds, ignoring stroke order and direction. Small
//! children write letters in all sorts of orders, and that is not what is being
//! asked here.

use crate::strokes::{Point, Stroke, strokes};

const POINTS: usize = 48;
/// Typical distance allowed, as a share of the letter's larger side.
const CLOSE_ENOUGH: f32 = 0.12;
/// Another letter must fit this much better before the drawing is refused.
const CLEARLY_BETTER: f32 = 0.9;

/// Scribbling covers every letter, so refuse far more line than the letter needs.
/// Going over a letter twice is still fine.
const TOO_MUCH_INK: f32 = 2.5;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Verdict {
    pub accepted: bool,
    /// The letter the drawing looks most like.
    pub nearest: char,
}

/// Does `drawing` look like `wanted`? Returns `None` if there is too little ink.
pub fn judge(wanted: char, drawing: &[Stroke]) -> Option<Verdict> {
    let drawn = Cloud::new(drawing)?;
    let target = Cloud::new(&strokes(wanted))?;
    let scribbled = drawn.ink > target.ink * TOO_MUCH_INK;
    let mut fits: Vec<(char, f32)> = ('a'..='z')
        .filter_map(|c| Some((c, drawn.distance(&Cloud::new(&strokes(c))?))))
        .collect();
    fits.sort_by(|a, b| a.1.total_cmp(&b.1));
    let (nearest, best) = *fits.first()?;
    let own = fits.iter().find(|(c, _)| *c == wanted)?.1;
    Some(Verdict {
        accepted: !scribbled && own <= CLOSE_ENOUGH && best >= own * CLEARLY_BETTER,
        nearest,
    })
}

struct Cloud {
    points: Vec<Point>,
    /// Total line length as a multiple of the letter's larger side.
    ink: f32,
}

impl Cloud {
    fn new(strokes: &[Stroke]) -> Option<Self> {
        let length: f32 = strokes.iter().map(|s| stroke_length(s)).sum();
        if length < 1.0 {
            return None;
        }
        let step = length / POINTS as f32;
        let points: Vec<Point> = strokes.iter().flat_map(|s| resample(s, step)).collect();
        let (points, size) = normalise(points);
        Some(Self {
            points,
            ink: length / size,
        })
    }

    /// Typical distance from each point to the nearest in the other cloud, taken
    /// both ways so that missing parts count as much as extra ones. Distances are
    /// squared so that one stray line matters more than an even wobble.
    fn distance(&self, other: &Self) -> f32 {
        let one_way = |from: &[Point], to: &[Point]| {
            let total: f32 = from
                .iter()
                .map(|p| {
                    to.iter()
                        .map(|q| gap(*p, *q))
                        .fold(f32::MAX, f32::min)
                        .powi(2)
                })
                .sum();
            (total / from.len() as f32).sqrt()
        };
        one_way(&self.points, &other.points).max(one_way(&other.points, &self.points))
    }
}

fn gap(a: Point, b: Point) -> f32 {
    (a.0 - b.0).hypot(a.1 - b.1)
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

/// Centres the points and scales the larger side to 1, keeping proportions. Also
/// returns the original size of that side.
fn normalise(points: Vec<Point>) -> (Vec<Point>, f32) {
    let span = |pick: fn(&Point) -> f32| {
        let lo = points.iter().map(pick).fold(f32::MAX, f32::min);
        let hi = points.iter().map(pick).fold(f32::MIN, f32::max);
        (f32::midpoint(lo, hi), hi - lo)
    };
    let ((cx, w), (cy, h)) = (span(|p| p.0), span(|p| p.1));
    let scale = w.max(h).max(f32::EPSILON);
    let scaled = points
        .into_iter()
        .map(|(x, y)| ((x - cx) / scale, (y - cy) / scale))
        .collect();
    (scaled, scale)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A shaky, tilted, resized copy of a letter, as if from a small hand.
    fn wobbly(ch: char, seed: u64, shake: f32) -> Vec<Stroke> {
        let mut rng = fastrand::Rng::with_seed(seed);
        let mut r = |size: f32| (rng.f32() - 0.5) * 2.0 * size;
        let (tilt, stretch) = (r(0.12), 1.0 + r(0.15));
        strokes(ch)
            .into_iter()
            .map(|s| {
                let (dx, dy) = (r(shake), r(shake));
                s.into_iter()
                    .map(|(x, y)| {
                        let x = x + y * tilt + dx + r(shake / 2.0);
                        (x * stretch * 3.0 + 40.0, (y + dy + r(shake / 2.0)) * 3.0)
                    })
                    .collect()
            })
            .collect()
    }

    #[test]
    fn perfect_letters_are_recognised() {
        for ch in 'a'..='z' {
            let v = judge(ch, &strokes(ch)).unwrap();
            assert!(v.accepted && v.nearest == ch, "{ch}: {v:?}");
        }
    }

    #[test]
    fn shaky_letters_are_mostly_accepted() {
        let tries = 40;
        let mut accepted = 0;
        for ch in 'a'..='z' {
            let ok = (0..tries)
                .filter(|&s| judge(ch, &wobbly(ch, s, 6.0)).unwrap().accepted)
                .count();
            assert!(ok * 10 >= tries as usize * 7, "{ch}: {ok}/{tries}");
            accepted += ok;
        }
        let rate = accepted as f32 / (26 * tries) as f32;
        println!("shaky letters accepted: {:.1}%", rate * 100.0);
        assert!(rate > 0.9);
    }

    /// Share of shaky drawings of `drawn` that pass as `want`.
    fn confusion(want: char, drawn: char) -> f32 {
        let tries = 20;
        let ok = (0..tries)
            .filter(|&s| judge(want, &wobbly(drawn, s, 6.0)).unwrap().accepted)
            .count();
        ok as f32 / tries as f32
    }

    #[test]
    fn different_letters_are_refused() {
        let mut total = 0.0;
        let mut pairs = Vec::new();
        for want in 'a'..='z' {
            for drawn in ('a'..='z').filter(|&d| d != want) {
                let rate = confusion(want, drawn);
                total += rate;
                if rate > 0.2 {
                    pairs.push(format!("{drawn} as {want} {rate:.2}"));
                }
            }
        }
        let average = total / (26.0 * 25.0);
        println!("wrong letters accepted: {:.1}% {pairs:?}", average * 100.0);
        assert!(average < 0.01, "{average}");
        // Known weakness: an `a` is an `o` with a stem tucked against its side.
        assert!(pairs.iter().all(|p| p.starts_with("a as o")), "{pairs:?}");
    }

    #[test]
    fn mirror_images_are_refused() {
        for (want, drawn) in [('b', 'd'), ('d', 'b'), ('p', 'q'), ('q', 'p')] {
            assert_eq!(confusion(want, drawn), 0.0, "{drawn} as {want}");
        }
    }

    #[test]
    fn scribbles_are_refused() {
        let scribble: Stroke = (0..200_u8)
            .map(|i| {
                let t = f32::from(i) * 0.35;
                (50.0 + 45.0 * (t * 1.3).sin(), 50.0 + 45.0 * (t * 0.9).cos())
            })
            .collect();
        let passes: Vec<char> = ('a'..='z')
            .filter(|&c| judge(c, std::slice::from_ref(&scribble)).unwrap().accepted)
            .collect();
        assert!(passes.is_empty(), "{passes:?}");
    }

    #[test]
    fn a_tap_is_not_a_letter() {
        assert_eq!(judge('o', &[vec![(5.0, 5.0)]]), None);
        assert_eq!(judge('o', &[]), None);
    }
}
