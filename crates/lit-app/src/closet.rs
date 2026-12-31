//! Dressing Wiz up, in what the child has come across so far.

use dioxus::prelude::*;
use lit_core::{surprises::Garment, voice::Prompt};

use crate::{
    art::{HomeButton, Mood, Wiz, Worn},
    game::Game,
    platform::{Sound, play, say},
};

#[component]
pub fn Closet(game: Game, onhome: EventHandler<()>) -> Element {
    let ask = || say([Prompt::Wear]);
    use_hook(ask);
    let mut changes = use_signal(|| 0_u32);
    let outfit = game.progress(|p| p.outfit);
    let found = game.progress(|p| p.wardrobe().to_vec());
    let name = |g: Garment| match g {
        Garment::Hat(hat) => format!("{hat:?} hat"),
        Garment::Glasses(glasses) => format!("{glasses:?} glasses"),
    };
    rsx! {
        div { class: "child closet",
            button { class: "model", "data-poke": "", "data-wiggle": "no", aria_label: "Hear it again", onclick: move |_| {
                    play(Sound::Hop);
                    ask();
                },
                svg { view_box: "-150 -390 300 410", "aria-hidden": "true", pointer_events: "none",
                    // A new key makes him hop at each change.
                    for n in [changes()] {
                        g { key: "{n}", class: if n > 0 { "jack" },
                            Wiz { folds: 3, rise: 32.0, mood: if n > 0 { Mood::Joy } else { Mood::Happy }, up: true }
                        }
                    }
                }
            }
            div { class: "pegs",
                for (i , garment) in found.into_iter().enumerate() {
                    button {
                        key: "{i}",
                        class: "block white",
                        aria_label: name(garment),
                        aria_pressed: outfit.wears(garment),
                        "data-wiggle": "paints",
                        onclick: move |_| {
                            changes += 1;
                            play(Sound::Hop);
                            game.change(|p| p.outfit = p.outfit.change(garment));
                        },
                        Worn { garment }
                    }
                }
            }
            HomeButton { class: "way-out", onpress: onhome }
        }
    }
}
