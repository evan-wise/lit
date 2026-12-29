use dioxus::prelude::*;
use lit_core::{
    schedule::{Outcome, Tries},
    skill::Skill,
    voice::{Line, Prompt},
    words,
};

use super::pictured;
use crate::{
    art::Picture,
    letter_shape::LetterShape,
    platform::{Sound, hold, play, say},
};

/// Build the word from tiles, left to right. A team of letters is one tile.
#[component]
pub fn Spell(skill: Skill, tiles: Vec<String>, ondone: EventHandler<Outcome>) -> Element {
    let mut built = use_signal(String::new);
    let mut tries = use_signal(Tries::default);
    let mut wrong = use_signal(String::new);

    let mut place = move |tile: &str, target: &str| {
        let placed = words::sounds(&built.read()).len();
        if words::sounds(target).get(placed) == Some(&tile) {
            play(Sound::Step(placed));
            say([Line::Sound(tile.to_owned())]);
            built.write().push_str(tile);
            if *built.read() == target {
                ondone(tries().right());
            }
        } else {
            wrong.set(tile.to_owned());
            let over = tries.write().slip();
            if let Some(outcome) = over {
                ondone(outcome);
            } else {
                hold(500);
                say([Prompt::TryAgain.into(), Line::Slow(target.to_owned())]);
            }
        }
    };

    let slots = words::sounds(&skill.target).len();
    let so_far = built();
    let placed = words::sounds(&so_far);
    rsx! {
        div { class: "slots",
            Picture { word: pictured(&skill.target) }
            for i in 0..slots {
                div { key: "{i}", class: if i == placed.len() { "slot next" } else { "slot" },
                    if let Some(tile) = placed.get(i) {
                        LetterShape { text: *tile }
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
                    "data-wiggle": "answers",
                    disabled: placed.contains(&tile.as_str()),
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
