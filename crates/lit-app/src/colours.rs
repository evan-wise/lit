//! Choosing a favourite colour: the first thing a child does, and a place to
//! come back to from the palette on the street.

use dioxus::prelude::*;
use lit_core::palette::FAVOURITES;

use crate::{
    art::{Icon, Mood},
    platform::say,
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
        let hello = first.then_some("say_hello");
        say(hello.into_iter().chain(["say_colour"]));
    };
    use_hook(ask);
    let mood = if chosen.is_some() {
        Mood::Joy
    } else {
        Mood::Happy
    };
    let onward = if first { "go" } else { "home" };
    rsx! {
        div { class: "child desk",
            Strip { folds: 4, mood, onhear: move |()| ask(),
                if chosen.is_some() {
                    button { class: "small big", aria_label: "Done", onclick: move |_| ondone(()),
                        Icon { name: onward }
                    }
                } else if let Some(leave) = onleave {
                    button { class: "small", aria_label: "Home", onclick: move |_| leave(()), Icon { name: "home" } }
                }
            }
            div { class: "main",
                div { class: "paints",
                    for (name , hex) in FAVOURITES {
                        button {
                            key: "{name}",
                            class: "block",
                            style: "--front: {hex}",
                            aria_label: name,
                            aria_pressed: chosen.as_deref() == Some(hex),
                            onclick: move |_| onpick(hex.to_owned()),
                            if chosen.as_deref() == Some(hex) {
                                Icon { name: "tick" }
                            }
                        }
                    }
                }
            }
        }
    }
}
