use dioxus::prelude::*;
use lit_core::{
    schedule::Outcome,
    skill::{Kind, Skill},
};

use super::pictured;
use crate::{
    art::Picture,
    letter_shape::LetterShape,
    platform::{say, wait},
};

/// Tap the right letter or picture. Each is a book cover that opens like a flap:
/// on a picture if it is right, on an empty page if not.
#[component]
pub fn Choose(skill: Skill, choices: Vec<String>, ondone: EventHandler<Outcome>) -> Element {
    let mut wrong = use_signal(Vec::<String>::new);
    let mut found = use_signal(|| false);
    let pictures = !matches!(skill.kind, Kind::FindLetter | Kind::FindSound);

    let mut pick = move |choice: String, target: &str| {
        if found() {
            return;
        }
        if choice == target {
            let first_try = wrong.read().is_empty();
            found.set(true);
            spawn(async move {
                wait(450).await;
                ondone(if first_try {
                    Outcome::Unaided
                } else {
                    Outcome::Helped
                });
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
            div { class: "block white sign", LetterShape { text: skill.target.clone() } }
        }
        div { class: "blocks",
            for (i , choice) in choices.into_iter().enumerate() {
                {
                    let (missed, right) = (wrong.read().contains(&choice), choice == skill.target);
                    let open = if missed || (right && found()) { "open" } else { "" };
                    rsx! {
                        button {
                            key: "{choice}",
                            class: "block cover p{i % 3} {open}",
                            aria_label: "{choice}",
                            "data-choice": "{choice}",
                            disabled: missed,
                            onclick: {
                                let (choice, target) = (choice.clone(), skill.target.clone());
                                move |_| pick(choice.clone(), &target)
                            },
                            if right && found() {
                                Picture { word: pictured(&choice) }
                            }
                            span { class: "leaf",
                                if pictures {
                                    span { class: "disc", Picture { word: pictured(&choice) } }
                                } else {
                                    LetterShape { text: choice.clone(), bold: true }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
