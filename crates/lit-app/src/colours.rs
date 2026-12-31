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
    /// Whether there is anything to dress Wiz up in.
    dresses: bool,
    ondress: EventHandler<()>,
    onpaint: EventHandler<()>,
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
    rsx! {
        div { class: "child desk",
            Strip { folds: 4, mood, onhear: move |()| ask(),
                if chosen.is_some() && first {
                    button { class: "small big", aria_label: "Done", onclick: move |_| ondone(()),
                        Icon { sign: Sign::Go }
                    }
                } else if chosen.is_some() {
                    HomeButton { class: "small", onpress: ondone }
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
                // More to do with colours, for whoever comes back here.
                if !first {
                    div { class: "bar",
                        button { class: "block white", "data-wiggle": "paints", aria_label: "Paint a picture", onclick: move |_| onpaint(()),
                            Icon { sign: Sign::Brush }
                        }
                        if dresses {
                            button { class: "block white", "data-wiggle": "paints", aria_label: "Dress up Wiz", onclick: move |_| ondress(()),
                                Icon { sign: Sign::Hat }
                            }
                        }
                    }
                }
            }
        }
    }
}
