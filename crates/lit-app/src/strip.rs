use dioxus::prelude::*;

use crate::{
    art::{Mood, Wiz},
    platform::{Sound, play},
};

/// Wiz's own place beside the blocks. Pressing him repeats the question. He is
/// kept apart from the answers, so that where he hangs is never a hint.
#[component]
pub fn Strip(folds: u8, mood: Mood, onhear: EventHandler<()>, children: Element) -> Element {
    // A tall screen has room for only a short ribbon.
    let few = 2 + folds / 4;
    let mut nudges = use_signal(|| 0_u32);
    rsx! {
        div { class: "strip",
            button { class: "hear", aria_label: "Hear it again", onclick: move |_| {
                    nudges += 1;
                    play(Sound::Hop);
                    onhear(());
                },
                // A new key starts the bounce again.
                for n in [nudges()] {
                span { key: "{n}", class: if n > 0 { "nudged" },
                svg { class: "wide", view_box: "-120 0 240 800", preserve_aspect_ratio: "xMidYMin meet",
                    g { transform: "translate({shift(folds)} -12)", Wiz { folds, rise: 38.0, mood } }
                }
                svg { class: "tall", view_box: "-120 0 240 250", preserve_aspect_ratio: "xMidYMin meet",
                    g { transform: "translate({shift(few)} -12)", Wiz { folds: few, rise: 84.0 / f32::from(few), mood, before: 6 } }
                }
                } }
            }
            {children}
        }
    }
}

/// His head ends up left or right of where he hangs. This centres it.
fn shift(folds: u8) -> i32 {
    if folds.is_multiple_of(2) { 25 } else { -25 }
}
