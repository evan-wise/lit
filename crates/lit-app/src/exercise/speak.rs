use dioxus::prelude::*;
use lit_core::{
    schedule::Outcome,
    skill::{Kind, Skill},
};

use super::answer;
use crate::{art::Icon, letter_shape::LetterShape, platform::say};

/// Say the letter's name or sound, or read the word, out loud to a grown-up.
#[component]
pub fn Speak(skill: Skill, ondone: EventHandler<Outcome>) -> Element {
    let mut helped = use_signal(|| false);
    // A word is only sounded out, which leaves putting it together to the child.
    let (question, hint, clips) = if skill.kind == Kind::SayWord {
        let sounds = vec![format!("slow_{}", skill.target)];
        ("did they read it?", "Hear the sounds", sounds)
    } else {
        ("did they say it?", "Hear the answer", answer(&skill))
    };
    let right = move |_| {
        ondone(if helped() {
            Outcome::Helped
        } else {
            Outcome::Unaided
        });
    };
    rsx! {
        div { class: "block p0", flex: "1", LetterShape { text: skill.target.clone(), bold: true } }
        p { class: "note", "Grown-up: {question}" }
        div { class: "bar",
            button {
                class: "block p3",
                aria_label: hint,
                onclick: move |_| {
                    helped.set(true);
                    say(clips.clone());
                },
                Icon { name: "ear" }
            }
            button { class: "block p1", aria_label: "Not yet", onclick: move |_| ondone(Outcome::Missed), Icon { name: "later" } }
            button { class: "block p2", aria_label: "Yes", onclick: right, Icon { name: "tick" } }
        }
    }
}
