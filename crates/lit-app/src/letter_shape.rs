use dioxus::prelude::*;
use lit_core::strokes;

/// Space between neighbouring letters, and around the whole word. Generous,
/// because crowded letters are harder for beginners.
const GAP: f32 = 30.0;
const MARGIN: f32 = 18.0;

/// Text drawn from pen strokes, so it matches the shapes being taught rather than
/// whatever font the device has. `bold` is white with a thick outline, for use on
/// coloured blocks.
#[component]
pub fn LetterShape(text: String, #[props(default)] bold: bool) -> Element {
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
    let width = (right - GAP).max(0.0) + 2.0 * MARGIN;
    let layers: &[&str] = if bold { &["edge", "face"] } else { &["plain"] };
    rsx! {
        svg {
            class: "letters",
            role: "img",
            "aria-label": "{text}",
            view_box: "{-MARGIN} {-MARGIN} {width} 176",
            pointer_events: "none",
            for class in layers.iter().copied() {
                g { class,
                    for (i , (ch , shift)) in placed.iter().copied().enumerate() {
                        g { transform: "translate({shift} 0)",
                            // Apart from the place, so that it can move by itself.
                            g { class: "one", style: "--i: {i}",
                                for d in strokes::paths(ch) {
                                    path { d }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// A few words in the app's own lettering, breaking between words. Anything that
/// cannot be drawn, such as a name with an accent, is shown in the device's font.
#[component]
pub fn Lettering(text: String) -> Element {
    if !strokes::drawable(&text) {
        return rsx! {
            span { class: "lettering typed", "{text}" }
        };
    }
    rsx! {
        span { class: "lettering", role: "img", "aria-label": "{text}",
            for word in text.split_whitespace() {
                span { "aria-hidden": "true", LetterShape { text: word, bold: true } }
            }
        }
    }
}
