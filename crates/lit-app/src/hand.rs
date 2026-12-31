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

/// Where a potato left no paint, and where it left too much, on a square this wide.
const GRAIN: &str = include_str!("../assets/grain.txt");
const TILE: u8 = 240;

fn grain() -> (&'static str, &'static str) {
    GRAIN.trim_end().split_once('\n').unwrap_or_default()
}

/// The colours that drawings are filled with, which each have an ink of their own.
/// White and the ink of the lines are left clean.
const DRAWN: [&str; 14] = [
    "ffd21f", "ff7d1f", "17b26a", "f5333f", "2a6bff", "8a4b2a", "b9c0dc", "ffc48a", "8247f5",
    "2cc4f2", "ff7ab8", "cfe6ff", "ff5a36", "7ed957",
];

/// Paint with grain in it, to fill shapes in an SVG with: `url(#ink-p0)` and so on.
/// Each shape is filled in its own space, so its grain turns, leans and hops with it,
/// as if printed on it. Must be inside whatever sets the colours of the screen.
#[component]
pub fn Inks() -> Element {
    let (bare, thick) = grain();
    let paints = ["p0", "p1", "p2", "p3", "b0", "b1", "b2", "b3", "page"];
    let paints = paints.map(|p| (p, format!("var(--{p})")));
    let drawn = DRAWN.map(|hex| (hex, format!("#{hex}")));
    rsx! {
        svg { width: "0", height: "0", style: "position: absolute", "aria-hidden": "true",
            for (name , colour) in paints.into_iter().chain(drawn) {
                pattern { id: "ink-{name}", width: "{TILE}", height: "{TILE}", "patternUnits": "userSpaceOnUse", "patternTransform": "translate(-70 -70) scale(0.62)", stroke: "none",
                    rect { width: "{TILE}", height: "{TILE}", style: "fill: {colour}" }
                    if name != "page" {
                        path { fill: "#fff", opacity: "0.55", d: bare }
                    }
                    path { fill: "#1a1150", opacity: "0.13", d: thick }
                }
            }
        }
    }
}

/// Fills a drawing with inks in place of flat colours.
pub fn inked(drawing: &str) -> String {
    DRAWN.iter().fold(drawing.to_owned(), |d, hex| {
        d.replace(
            &format!("fill=\"#{hex}\""),
            &format!("fill=\"url(#ink-{hex})\""),
        )
    })
}

/// The same grain for what is not an SVG, as `--grain`, to lay over its colour.
pub fn grain_style() -> String {
    let (bare, thick) = grain();
    format!(
        ":root {{ --grain: url(\"data:image/svg+xml,<svg xmlns='http://www.w3.org/2000/svg' \
         width='{TILE}' height='{TILE}'><path fill='%23fff' opacity='.55' d='{bare}'/>\
         <path fill='%231a1150' opacity='.13' d='{thick}'/></svg>\") }}"
    )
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

    #[test]
    fn every_colour_in_the_drawings_has_an_ink() {
        for drawn in [
            include_str!("../assets/pictures.svg"),
            include_str!("../assets/props.svg"),
            include_str!("../assets/icons.svg"),
            include_str!("../assets/hats.svg"),
        ] {
            let drawn = inked(drawn);
            for flat in drawn.split("fill=\"#").skip(1) {
                let hex = flat.split('"').next().unwrap_or_default();
                assert!(["fff", "1a1150", "ffb3d6"].contains(&hex), "{hex}");
            }
        }
        assert!(!grain().1.is_empty());
    }
}
