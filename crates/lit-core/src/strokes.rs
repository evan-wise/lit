//! The shape of each letter as pen strokes.
//!
//! One source serves three jobs: showing the letter, showing how to write it,
//! and judging a child's drawing. Shapes are the simple handwritten kind, with a
//! single-storey `a` and `g`.
//!
//! Only small letters are drawn by the child and judged. Capitals are taught, but
//! only to be recognised. Digits and punctuation are for showing.
//!
//! Coordinates: the top of a tall letter is 0, small letters start at 40, the
//! writing line is 100 and tails reach 140.

pub type Point = (f32, f32);
pub type Stroke = Vec<Point>;

const TABLE: &str = include_str!("letter-strokes.txt");

/// The letter as SVG path data, one string per stroke in writing order.
pub fn paths(ch: char) -> impl Iterator<Item = &'static str> {
    TABLE
        .lines()
        .filter(move |line| line.starts_with(ch))
        .flat_map(move |line| line[ch.len_utf8()..].split('|'))
        .map(str::trim)
}

/// Can all of this be drawn? Some names need letters that are not in the table.
pub fn drawable(text: &str) -> bool {
    text.chars().all(|c| c == ' ' || paths(c).next().is_some())
}

/// The letter as points, one list per stroke in writing order.
pub fn strokes(ch: char) -> Vec<Stroke> {
    paths(ch).map(flatten).collect()
}

/// Points for path data written like the table, with `|` between strokes.
pub fn from_paths(paths: &str) -> Vec<Stroke> {
    paths.split('|').map(|s| flatten(s.trim())).collect()
}

/// The left and right edges of a letter, for spacing letters evenly in a word.
pub fn extent(ch: char) -> (f32, f32) {
    strokes(ch)
        .into_iter()
        .flatten()
        .fold((f32::MAX, f32::MIN), |(lo, hi), (x, _)| {
            (lo.min(x), hi.max(x))
        })
}

/// Turns path data into points. Handles only the absolute commands used in the
/// table: `M`, `L`, `C` and circular `A`.
fn flatten(path: &str) -> Stroke {
    const STEPS: u8 = 24;
    let mut out: Stroke = Vec::new();
    let mut rest = path;
    while let Some(cmd) = rest.chars().next() {
        let body = &rest[1..];
        let end = body
            .find(|c: char| c.is_ascii_alphabetic())
            .unwrap_or(body.len());
        let n: Vec<f32> = body[..end]
            .split_whitespace()
            .filter_map(|s| s.parse().ok())
            .collect();
        rest = &body[end..];
        let from = out.last().copied().unwrap_or_default();
        let ts = (1..=STEPS).map(|i| f32::from(i) / f32::from(STEPS));
        match (cmd, n.as_slice()) {
            ('M' | 'L', &[x, y]) => out.push((x, y)),
            ('C', &[x1, y1, x2, y2, x, y]) => out.extend(ts.map(|t| {
                let u = 1.0 - t;
                let mix = |a: f32, b: f32, c: f32, d: f32| {
                    u * u * u * a + 3.0 * u * u * t * b + 3.0 * u * t * t * c + t * t * t * d
                };
                (mix(from.0, x1, x2, x), mix(from.1, y1, y2, y))
            })),
            ('A', &[r, _, _, large, sweep, x, y]) => {
                let (centre, start, turn) = arc(from, (x, y), r, large > 0.5, sweep > 0.5);
                out.extend(ts.map(|t| {
                    let a = start + turn * t;
                    (centre.0 + r * a.cos(), centre.1 + r * a.sin())
                }));
            }
            _ => unreachable!("unsupported path command {cmd} in letter table"),
        }
    }
    out
}

/// Centre, starting angle and signed turn of a circular SVG arc.
fn arc(from: Point, to: Point, r: f32, large: bool, sweep: bool) -> (Point, f32, f32) {
    use std::f32::consts::TAU;
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let chord = dx.hypot(dy);
    let rise = (r * r - chord * chord / 4.0).max(0.0).sqrt() / chord;
    let side = if large == sweep { -rise } else { rise };
    let centre = (
        f32::midpoint(from.0, to.0) - dy * side,
        f32::midpoint(from.1, to.1) + dx * side,
    );
    let start = (from.1 - centre.1).atan2(from.0 - centre.0);
    let end = (to.1 - centre.1).atan2(to.0 - centre.0);
    let turn = (end - start).rem_euclid(TAU);
    (centre, start, if sweep { turn } else { turn - TAU })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_letter_has_strokes_inside_its_lines() {
        let shown = ('A'..='Z').chain('0'..='9').chain(".,!?'-×".chars());
        for ch in ('a'..='z').chain(shown) {
            let s = strokes(ch);
            assert!(!s.is_empty(), "{ch}");
            for (x, y) in s.into_iter().flatten() {
                assert!((-2.0..=92.0).contains(&x), "{ch} x {x}");
                assert!((-2.0..=142.0).contains(&y), "{ch} y {y}");
            }
        }
    }

    #[test]
    fn some_names_cannot_be_drawn() {
        assert!(drawable("Mary-Ann O'Dell"));
        assert!(!drawable("Zoë"));
    }

    #[test]
    fn o_is_a_full_circle_and_c_is_open() {
        let width = |ch| {
            let s = strokes(ch).concat();
            let xs = || s.iter().map(|p| p.0);
            xs().fold(f32::MIN, f32::max) - xs().fold(f32::MAX, f32::min)
        };
        assert!((width('o') - 60.0).abs() < 1.0);
        assert!(width('c') < 56.0);
        let c = strokes('c').concat();
        assert!(c.iter().any(|p| p.0 < 8.0), "c should bulge left");
    }
}
