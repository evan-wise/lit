use dioxus::prelude::*;
use lit_core::{
    schedule::{Outcome, Tries},
    skill::{Kind, Skill},
    voice::Prompt,
};

use super::pictured;
use crate::{
    art::Picture,
    letter_shape::LetterShape,
    platform::{Sound, hold, play, say, wait},
};

/// Tap the right letter or picture. Each is a book cover that opens like a flap:
/// on a picture if it is right, on an empty page if not.
#[component]
pub fn Choose(skill: Skill, choices: Vec<String>, ondone: EventHandler<Outcome>) -> Element {
    let mut wrong = use_signal(String::new);
    let mut tries = use_signal(Tries::default);
    let mut found = use_signal(|| false);
    let pictures = matches!(
        skill.kind,
        Kind::FirstSound | Kind::BlendWord | Kind::ReadWord
    );
    // Behind the right flap. A little word has no picture, so it shows itself.
    let little = skill.kind == Kind::FindWord;

    let mut pick = move |choice: String, target: &str| {
        if found() {
            return;
        }
        if choice == target {
            found.set(true);
            play(Sound::Right);
            spawn(async move {
                wait(450).await;
                ondone(tries().right());
            });
        } else {
            let over = tries.write().slip();
            if let Some(outcome) = over {
                ondone(outcome);
            } else {
                wrong.set(choice);
                // Time to see what is behind it before trying another.
                hold(700);
                say([Prompt::TryAgain]);
            }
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
                    let (missed, right) = (*wrong.read() == choice, choice == skill.target);
                    let open = if missed || (right && found()) { "open" } else { "" };
                    rsx! {
                        button {
                            key: "{choice}",
                            class: "block cover p{i % 3} {open}",
                            aria_label: "{choice}",
                            "data-choice": "{choice}",
                            "data-wiggle": "answers",
                            disabled: missed,
                            onclick: {
                                let (choice, target) = (choice.clone(), skill.target.clone());
                                move |_| pick(choice.clone(), &target)
                            },
                            if right && found() {
                                if little {
                                    LetterShape { text: choice.clone() }
                                } else {
                                    Picture { word: pictured(&choice) }
                                }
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
