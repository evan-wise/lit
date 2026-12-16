use dioxus::prelude::*;
use lit_core::strokes;

/// Space between neighbouring letters, and around the whole word. Generous,
/// because crowded letters are harder for beginners.
const GAP: f32 = 26.0;
const MARGIN: f32 = 10.0;

/// Text drawn from pen strokes, so it matches the shapes being taught rather than
/// whatever font the device has.
#[component]
pub fn LetterShape(text: String, #[props(default = 120)] height: u32) -> Element {
    let mut right = 0.0;
    let placed: Vec<(char, f32)> = text
        .chars()
        .map(|ch| {
            let (lo, hi) = strokes::extent(ch);
            let shift = right - lo;
            right += hi - lo + GAP;
            (ch, shift)
        })
        .collect();
    let width = right - GAP + 2.0 * MARGIN;
    rsx! {
        svg {
            role: "img",
            "aria-label": "{text}",
            height: "{height}",
            view_box: "{-MARGIN} {-MARGIN} {width} 160",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "12",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            pointer_events: "none",
            for (ch , shift) in placed {
                g { transform: "translate({shift} 0)",
                    for d in strokes::paths(ch) {
                        path { d }
                    }
                }
            }
        }
    }
}
