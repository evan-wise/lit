use dioxus::prelude::*;
use lit_core::{schedule::Outcome, skill::Skill};

use super::picture;
use crate::{letter_shape::LetterShape, platform::say};

/// Build the word from letter tiles, left to right.
#[component]
pub fn Spell(skill: Skill, tiles: Vec<String>, ondone: EventHandler<Outcome>) -> Element {
    let mut built = use_signal(String::new);
    let mut slips = use_signal(|| 0);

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
            if slips() > 1 {
                ondone(Outcome::Missed);
            } else {
                say(["say_try_again".to_owned(), format!("slow_{target}")]);
            }
        }
    };

    rsx! {
        p { font_size: "6rem", {picture(&skill.target)} }
        p {
            if built.read().is_empty() {
                "_ _ _"
            } else {
                LetterShape { text: built() }
            }
        }
        for tile in tiles {
            button {
                key: "{tile}",
                "data-choice": "{tile}",
                disabled: built.read().contains(&tile),
                onclick: {
                    let (tile, target) = (tile.clone(), skill.target.clone());
                    move |_| place(&tile, &target)
                },
                LetterShape { text: tile.clone() }
            }
        }
    }
}
