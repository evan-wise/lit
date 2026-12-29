//! Lines as a hand makes them, and colour as a potato prints it: a hint of both.
//! Worked out once as plain paths, so they cost no more to draw than ruled ones.
//! Letters never go through here, as their shapes are what is being taught.

use std::fmt::Write;

use dioxus::prelude::*;

/// Between -1 and 1, and always the same for the same place in the same drawing.
fn waver(seed: u8, i: usize) -> f32 {
    let n = f32::from(seed) * 78.233 + i as f32 * 12.99;
    ((n.sin() * 437.585).fract().abs() - 0.5) * 2.0
}

/// A closed shape with these corners. No corner is quite in its place, nor any side
/// quite straight, by about this much.
pub fn cut(corners: &[(f32, f32)], by: f32, seed: u8) -> String {
    let off = |i| by * waver(seed, i);
    let moved: Vec<(f32, f32)> = corners
        .iter()
        .enumerate()
        .map(|(i, (x, y))| (x + off(i * 4), y + off(i * 4 + 1)))
        .collect();
    let Some(first) = moved.first() else {
        return String::new();
    };
    let mut d = format!("M{:.1} {:.1}", first.0, first.1);
    for (i, a) in moved.iter().enumerate() {
        let b = moved[(i + 1) % moved.len()];
        let (x, y) = (f32::midpoint(a.0, b.0), f32::midpoint(a.1, b.1));
        let (x, y) = (x + off(i * 4 + 2), y + off(i * 4 + 3));
        let _ = write!(d, "Q{x:.1} {y:.1} {:.1} {:.1}", b.0, b.1);
    }
    d.push('Z');
    d
}

/// A splash of paint about 0,0, reaching to about 100.
fn splash(seed: u8) -> String {
    const SPIKES: u8 = 11;
    let at = |i: u8| {
        let turn = f32::from(i) / f32::from(SPIKES * 2) * std::f32::consts::TAU;
        let far = if i.is_multiple_of(2) { 90.0 } else { 62.0 };
        let far = far + 12.0 * waver(seed, usize::from(i));
        (turn.cos() * far, turn.sin() * far)
    };
    let mid = |a: (f32, f32), b: (f32, f32)| (f32::midpoint(a.0, b.0), f32::midpoint(a.1, b.1));
    let start = mid(at(SPIKES * 2 - 1), at(0));
    let mut d = format!("M{:.1} {:.1}", start.0, start.1);
    for i in 0..SPIKES * 2 {
        let (a, end) = (at(i), mid(at(i), at((i + 1) % (SPIKES * 2))));
        let _ = write!(d, "Q{:.1} {:.1} {:.1} {:.1}", a.0, a.1, end.0, end.1);
    }
    d.push('Z');
    d
}

/// A shape printed in the paint around it, its colour a little to one side of its
/// line, so that a sliver of paper shows. Goes inside an SVG.
#[component]
pub fn Print(d: String, #[props(default = 9.0)] off: f32) -> Element {
    rsx! {
        path { class: "paper", stroke: "none", d: d.clone() }
        path { class: "front", stroke: "none", transform: "translate({off} {off * 0.8})", d: d.clone() }
        path { fill: "none", d }
    }
}

#[component]
pub fn Splash(seed: u8, class: String) -> Element {
    rsx! {
        svg { class: "splash {class}", view_box: "-100 -100 200 200", "aria-hidden": "true", pointer_events: "none",
            path { class: "front", stroke: "none", d: splash(seed) }
        }
    }
}

/// How deep a toy block is, of a front 200 wide.
const DEEP: f32 = 26.0;

/// A toy block without its lid: two sides, and white inside.
#[component]
pub fn BlockBox(seed: u8) -> Element {
    let far = 200.0 + DEEP;
    let sides = [
        [(2.0, 2.0), (DEEP, -DEEP), (far, -DEEP), (198.0, 2.0)],
        [
            (198.0, 2.0),
            (far, -DEEP),
            (far, 198.0 - DEEP),
            (198.0, 198.0),
        ],
    ];
    let inside = [(2.0, 2.0), (198.0, 2.0), (198.0, 198.0), (2.0, 198.0)];
    rsx! {
        svg { class: "box", view_box: "0 0 200 200", "aria-hidden": "true", pointer_events: "none",
            for side in sides {
                path { class: "back", d: cut(&side, 1.5, seed) }
            }
            path { class: "paper", d: cut(&inside, 1.5, seed) }
        }
    }
}

/// The front of a toy block, which opens.
#[component]
pub fn BlockLid(seed: u8) -> Element {
    let square = |a: f32| {
        [
            (a, a),
            (200.0 - a, a),
            (200.0 - a, 200.0 - a),
            (a, 200.0 - a),
        ]
    };
    rsx! {
        svg { class: "lid", view_box: "0 0 200 200", "aria-hidden": "true", pointer_events: "none",
            Print { d: cut(&square(2.0), 2.5, seed), off: 8.0 }
            path { class: "rim", fill: "none", d: cut(&square(19.0), 2.0, seed + 7) }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hand_is_a_little_off_but_never_far() {
        for seed in 0..50 {
            for i in 0..100 {
                assert!(waver(seed, i).abs() <= 1.0);
            }
        }
        let square = [(0.0, 0.0), (9.0, 0.0), (9.0, 9.0), (0.0, 9.0)];
        assert_ne!(cut(&square, 2.0, 1), cut(&square, 2.0, 2));
        assert_eq!(cut(&square, 2.0, 1), cut(&square, 2.0, 1), "never flickers");
        assert_eq!(cut(&[], 2.0, 1), "");
    }
}
