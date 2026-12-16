use dioxus::prelude::*;
use lit_core::{
    schedule::Outcome,
    skill::{Kind, Skill},
};

use super::picture;
use crate::{letter_shape::LetterShape, platform::say};

/// Tap the right letter or picture.
#[component]
pub fn Choose(skill: Skill, choices: Vec<String>, ondone: EventHandler<Outcome>) -> Element {
    let mut wrong = use_signal(Vec::<String>::new);
    let pictures = !matches!(skill.kind, Kind::FindLetter | Kind::FindSound);

    let mut pick = move |choice: String, target: &str| {
        if choice == target {
            let first_try = wrong.read().is_empty();
            ondone(if first_try {
                Outcome::Unaided
            } else {
                Outcome::Helped
            });
        } else if wrong.read().is_empty() {
            wrong.write().push(choice);
            say(["say_try_again"]);
        } else {
            ondone(Outcome::Missed);
        }
    };

    rsx! {
        // Only reading shows the word. In the others, the child works by ear.
        if skill.kind == Kind::ReadWord {
            p { LetterShape { text: skill.target.clone(), height: 160 } }
        }
        for choice in choices {
            button {
                key: "{choice}",
                "data-choice": "{choice}",
                disabled: wrong.read().contains(&choice),
                onclick: {
                    let (choice, target) = (choice.clone(), skill.target.clone());
                    move |_| pick(choice.clone(), &target)
                },
                if pictures {
                    span { font_size: "6rem", {picture(&choice)} }
                } else {
                    LetterShape { text: choice.clone() }
                }
            }
        }
    }
}
