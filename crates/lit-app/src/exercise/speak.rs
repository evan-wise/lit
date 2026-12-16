use dioxus::prelude::*;
use lit_core::{schedule::Outcome, skill::Skill};

use super::answer;
use crate::{letter_shape::LetterShape, platform::say};

/// Say the letter's name or sound out loud. A grown-up judges, because speech
/// recognition is not reliable for single sounds from small children.
#[component]
pub fn Speak(skill: Skill, ondone: EventHandler<Outcome>) -> Element {
    let mut heard = use_signal(|| false);
    rsx! {
        LetterShape { text: skill.target.clone(), height: 240 }
        p {
            button {
                aria_label: "Hear the answer",
                font_size: "2rem",
                onclick: move |_| {
                    heard.set(true);
                    say(answer(&skill));
                },
                "👂"
            }
        }
        p { "Grown-up: did they say it?" }
        button {
            onclick: move |_| ondone(if heard() { Outcome::Helped } else { Outcome::Unaided }),
            "👍 Yes"
        }
        button { onclick: move |_| ondone(Outcome::Missed), "Not yet" }
    }
}
