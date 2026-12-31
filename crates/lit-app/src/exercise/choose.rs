use dioxus::prelude::*;
use lit_core::{
    schedule::{Outcome, Tries},
    skill::{Kind, Skill},
    voice::Prompt,
};

use super::{
    pictured,
    toys::{Behind, Front, Toy},
};
use crate::{
    art::Picture,
    letter_shape::LetterShape,
    platform::{Sound, hold, play, say, wait},
};

/// Tap the right letter or picture. Each is on a toy, whose front opens: on a
/// picture if it is right, and on nothing if not. All are the same size, and which is
/// on top is chance, so the pile is never a hint.
#[component]
pub fn Choose(
    skill: Skill,
    choices: Vec<String>,
    turn: u32,
    ondone: EventHandler<Outcome>,
) -> Element {
    let toy = Toy::at(turn);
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
        // A big letter, to find the small one for.
        if skill.kind == Kind::MatchCapital {
            div { class: "block white sign", LetterShape { text: skill.target.to_uppercase() } }
        }
        // Only reading shows the word. In the others, the child works by ear.
        if skill.kind == Kind::ReadWord {
            div { class: "block white sign", LetterShape { text: skill.target.clone() } }
        }
        div { class: "toys {toy.class()}", div { class: "pile",
            for (i , choice) in choices.into_iter().enumerate() {
                {
                    let (missed, right) = (*wrong.read() == choice, choice == skill.target);
                    let open = if missed || (right && found()) { "open" } else { "" };
                    rsx! {
                        button {
                            key: "{choice}",
                            class: "cover p{i % 3} {open}",
                            aria_label: skill.on_block(&choice),
                            "data-choice": "{choice}",
                            "data-wiggle": "answers",
                            disabled: missed,
                            onclick: {
                                let (choice, target) = (choice.clone(), skill.target.clone());
                                move |_| pick(choice.clone(), &target)
                            },
                            Behind { toy, seed: i as u8 }
                            if right && found() {
                                if little {
                                    LetterShape { text: choice.clone() }
                                } else {
                                    Picture { word: pictured(&choice) }
                                }
                            }
                            span { class: "leaf",
                                Front { toy, seed: i as u8 }
                                if pictures {
                                    span { class: "disc", Picture { word: pictured(&choice) } }
                                } else {
                                    LetterShape { text: skill.on_block(&choice), bold: true }
                                }
                            }
                        }
                    }
                }
            }
        } }
    }
}
