//! Something has turned up at the end of a sitting: a thing for Wiz to wear, or a whole
//! new place. It is only ever a surprise, so nothing here says what comes next.

use dioxus::prelude::*;
use lit_core::{
    family::Family,
    progress::Window,
    skill::Kind,
    surprises::{Garment, Outfit, Place, Surprise},
    voice::Prompt,
};

use crate::{
    art::{Mood, Scraps, Wiz},
    exercise::Onward,
    letter_shape::LetterShape,
    people::{Person, Pose},
    platform::{Sound, hold, play, say},
    street::land::{Behind, Ground},
};

#[component]
pub fn Found(surprise: Surprise, family: Family, ondone: EventHandler<()>) -> Element {
    let tell = move || {
        say([match surprise {
            Surprise::Garment(_) => Prompt::Found,
            Surprise::Place(_) => Prompt::NewPlace,
        }]);
    };
    use_hook(|| {
        play(Sound::End);
        tell();
        hold(1_500);
    });
    rsx! {
        div { class: "child found", "data-found": "{surprise:?}",
            match surprise {
                Surprise::Garment(garment) => rsx! {
                    ToyBox { garment, onpress: move |()| tell() }
                },
                Surprise::Place(place) => rsx! {
                    NewPlace { place, family, onpress: move |()| tell() }
                },
            }
            Onward { onpress: ondone }
        }
    }
}

/// Wiz springs out of a toy box, wearing it.
#[component]
fn ToyBox(garment: Garment, onpress: EventHandler<()>) -> Element {
    let mut pokes = use_signal(|| 0_u32);
    rsx! {
        button { class: "surprise", "data-poke": "", "data-wiggle": "no", aria_label: "Hear it again", onclick: move |_| {
                pokes += 1;
                play(Sound::Hop);
                onpress(());
            },
            svg { view_box: "-240 -530 480 620", "aria-hidden": "true", pointer_events: "none",
                g { class: "toy-box",
                    path { class: "p1 back", d: "M-130 -96H130V60H-130Z" }
                    // A new key makes him spring again.
                    for n in [pokes()] {
                        g { key: "{n}", class: "jack",
                            Wiz { folds: 6, rise: 32.0, mood: Mood::Joy, up: true, wearing: Outfit::default().change(garment) }
                        }
                    }
                    path { class: "p1 front", d: "M-150 -84H150L138 76H-138Z" }
                    path { class: "p2 front", d: "M-30 -84H30L28 76H-28Z" }
                    path { class: "p1 front box-lid", d: "M-164 -118H164V-78H-164Z" }
                }
            }
            Scraps {}
        }
    }
}

/// Everybody dances in the new place, and what the child knows from the last one hops
/// along above them.
#[component]
fn NewPlace(place: Place, family: Family, onpress: EventHandler<()>) -> Element {
    let children = family.children().iter().map(|c| (c.look, true));
    let grown_ups = family.grown_ups().iter().map(|g| (g.look, false));
    let before = Place::ALL.into_iter().rev().find(|p| *p < place);
    let known: Vec<String> = Window::all(before.unwrap_or_default())
        .into_iter()
        .map(|w| match w.skill.kind {
            Kind::FindCapital => w.skill.target.to_uppercase(),
            _ => w.skill.target,
        })
        .collect();
    rsx! {
        button { class: "surprise place", "data-poke": "", "data-wiggle": "no", aria_label: "Hear it again", onclick: move |_| {
                play(Sound::Hop);
                onpress(());
            },
            svg { class: "land", view_box: "0 0 1000 1000", preserve_aspect_ratio: "xMidYMax slice", "aria-hidden": "true", pointer_events: "none",
                Behind { place, width: 1000.0, ground: 760.0 }
                Ground { place, ground: 760.0 }
            }
            span { class: "parade",
                for (i , text) in known.into_iter().enumerate() {
                    span { class: "p{i % 4}", style: "--i: {i}", LetterShape { text, bold: true } }
                }
            }
            span { class: "dancers",
                for (i , (look , child)) in children.chain(grown_ups).enumerate() {
                    span { class: if child { "small-one" } else { "" }, style: "--i: {i}",
                        Person { look, child, pose: Pose::Standing }
                    }
                }
            }
            Scraps {}
        }
    }
}
