//! Choosing a favourite colour: the first thing a child does, and a place to
//! come back to from the palette on the street.

use dioxus::prelude::*;
use lit_core::{palette::FAVOURITES, voice::Prompt};

use crate::{
    art::{HomeButton, Icon, Mood, Sign},
    platform::{Sound, play, say},
    strip::Strip,
};

#[component]
pub fn Colours(
    chosen: Option<String>,
    onpick: EventHandler<String>,
    ondone: EventHandler<()>,
    /// Leaves a first choice for another time, when somebody else wants to play.
    onleave: Option<EventHandler<()>>,
) -> Element {
    // Wiz is blank until he is given his first colour.
    let first = use_hook(|| chosen.is_none());
    let ask = move || {
        let hello = first.then_some(Prompt::Hello);
        say(hello.into_iter().chain([Prompt::Colour]));
    };
    use_hook(ask);
    let mood = if chosen.is_some() {
        Mood::Joy
    } else {
        Mood::Happy
    };
    let onward = if first { Sign::Go } else { Sign::Home };
    rsx! {
        div { class: "child desk",
            Strip { folds: 4, mood, onhear: move |()| ask(),
                if chosen.is_some() {
                    button { class: "small big", aria_label: "Done", onclick: move |_| ondone(()),
                        Icon { sign: onward }
                    }
                } else if let Some(leave) = onleave {
                    HomeButton { class: "small", onpress: leave }
                }
            }
            div { class: "main",
                div { class: "paints",
                    for (name , hex) in FAVOURITES {
                        button {
                            key: "{name}",
                            class: "block",
                            style: "--front: {hex}",
                            "data-wiggle": "paints",
                            aria_label: name,
                            aria_pressed: chosen.as_deref() == Some(hex),
                            onclick: move |_| {
                                play(Sound::Hop);
                                onpick(hex.to_owned());
                            },
                            if chosen.as_deref() == Some(hex) {
                                Icon { sign: Sign::Tick }
                            }
                        }
                    }
                }
            }
        }
    }
}
