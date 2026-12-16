use dioxus::prelude::*;
use lit_core::{schedule::Outcome, skill::Skill};

use super::pictured;
use crate::{art::Picture, letter_shape::LetterShape, platform::say};

/// Build the word from letter tiles, left to right.
#[component]
pub fn Spell(skill: Skill, tiles: Vec<String>, ondone: EventHandler<Outcome>) -> Element {
    let mut built = use_signal(String::new);
    let mut slips = use_signal(|| 0);
    let mut wrong = use_signal(String::new);

    let mut place = move |tile: &str, target: &str| {
        let wanted = &target[built.read().len()..][..1];
        if tile == wanted {
            say([format!("sound_{tile}")]);
            built.write().push_str(tile);
            if *built.read() == target {
                ondone(if slips() == 0 {
                    Outcome::Unaided
                } else {
                    Outcome::Helped
                });
            }
        } else {
            slips += 1;
            wrong.set(tile.to_owned());
            if slips() > 1 {
                ondone(Outcome::Missed);
            } else {
                say(["say_try_again".to_owned(), format!("slow_{target}")]);
            }
        }
    };

    let letters = skill.target.len();
    rsx! {
        div { class: "slots",
            Picture { word: pictured(&skill.target) }
            for i in 0..letters {
                div { key: "{i}", class: if i == built.read().len() { "slot next" } else { "slot" },
                    if let Some(ch) = built.read().chars().nth(i) {
                        LetterShape { text: ch }
                    }
                }
            }
        }
        div { class: "blocks row tiles",
            for (i , tile) in tiles.into_iter().enumerate() {
                button {
                    key: "{tile}",
                    class: if *wrong.read() == tile { "block p{i % 4} shake" } else { "block p{i % 4}" },
                    aria_label: "{tile}",
                    "data-choice": "{tile}",
                    disabled: built.read().contains(&tile),
                    onclick: {
                        let (tile, target) = (tile.clone(), skill.target.clone());
                        move |_| place(&tile, &target)
                    },
                    LetterShape { text: tile.clone(), bold: true }
                }
            }
        }
    }
}
