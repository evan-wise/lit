//! Dressing up: skin, hair, clothes and the rest, for one person at a time.

use dioxus::prelude::*;
use lit_core::{
    family::Family,
    look::{HAIR_COLOURS, Hair, Look, SKINS},
    palette::FAVOURITES,
};

use super::Ways;
use crate::{
    art::{Icon, Sign},
    letter_shape::Lettering,
    people::Person,
};

#[component]
pub fn GrownUpLooks(family: Signal<Family>, onback: Option<Callback>, onnext: Callback) -> Element {
    let mut who = use_signal(|| 0_usize);
    let people = family.read().grown_ups().to_vec();
    let several = people.len() > 1;
    rsx! {
        div { class: "adult split",
            div { class: "aside",
                h1 { Lettering { text: if several { "Make them look like you" } else { "Make it look like you" } } }
                div { class: "people",
                    for (i , person) in people.iter().enumerate() {
                        if several {
                            button {
                                class: if i == who() { "chosen" } else { "waiting" },
                                aria_label: "Grown-up {i + 1}",
                                aria_pressed: i == who(),
                                onclick: move |_| who.set(i),
                                Person { look: person.look }
                            }
                        } else {
                            Person { look: person.look }
                        }
                    }
                }
                if several {
                    p { "Press a person to change them." }
                }
            }
            div { class: "panel",
                Wardrobe {
                    look: people[who().min(people.len() - 1)].look,
                    onchange: move |look| {
                        if let Some(l) = family.write().look_mut(who()) {
                            *l = look;
                        }
                    },
                }
                Ways { onback, onnext: Some(onnext) }
            }
        }
    }
}

/// Done together with the child, so the choices speak for themselves.
#[component]
pub fn ChildLook(family: Signal<Family>, onback: Option<Callback>, onnext: Callback) -> Element {
    let name = family.read().child().name.clone();
    let child = family.read().child().look;
    rsx! {
        div { class: "adult split",
            div { class: "aside",
                h1 { Lettering { text: name } }
                div { class: "people", Person { look: child, child: true } }
                p { "Choose this part together." }
            }
            div { class: "panel",
                Wardrobe { look: child, child: true, onchange: move |look| family.write().child_mut().look = look }
                Ways { onback, onnext: Some(onnext) }
            }
        }
    }
}

#[component]
fn Wardrobe(look: Look, #[props(default)] child: bool, onchange: EventHandler<Look>) -> Element {
    let change = move |edit: &dyn Fn(&mut Look)| {
        let mut new = look;
        edit(&mut new);
        onchange(new);
    };
    rsx! {
        div { class: "wardrobe",
            h2 { "Skin" }
            div { class: "swatches",
                for (i , colour) in SKINS.into_iter().enumerate() {
                    Swatch {
                        colour,
                        label: "Skin {i + 1}",
                        chosen: i == look.skin(),
                        onpick: move |()| change(&|l| l.set_skin(i)),
                    }
                }
            }
            h2 { "Hair" }
            div { class: "styles",
                for (hair , label) in Hair::ALL {
                    button {
                        class: "block",
                        aria_label: label,
                        aria_pressed: hair == look.hair,
                        onclick: move |_| change(&|l| l.hair = hair),
                        Person { look: look.wearing(hair), child }
                    }
                }
            }
            if !look.hair.colourless() || look.beard {
                h2 { "Hair color" }
                div { class: "swatches ten",
                    for (i , (label , colour)) in HAIR_COLOURS.into_iter().enumerate() {
                        Swatch {
                            colour,
                            label: "{label} hair",
                            chosen: i == look.hair_colour(),
                            onpick: move |()| change(&|l| l.set_hair_colour(i)),
                        }
                    }
                }
            }
            h2 { "Clothes" }
            div { class: "swatches",
                for (i , (label , colour)) in FAVOURITES.into_iter().enumerate() {
                    Swatch {
                        colour,
                        label: "{label} clothes",
                        chosen: i == look.clothes(),
                        onpick: move |()| change(&|l| l.set_clothes(i)),
                    }
                }
            }
            h2 { "Extras" }
            div { class: "styles",
                button {
                    class: "block",
                    aria_label: "Glasses",
                    aria_pressed: look.glasses,
                    onclick: move |_| change(&|l| l.glasses = !l.glasses),
                    Person { look: look.wearing(look.hair).with_glasses(), child }
                }
                if !child {
                    button {
                        class: "block",
                        aria_label: "Beard",
                        aria_pressed: look.beard,
                        onclick: move |_| change(&|l| l.beard = !l.beard),
                        Person { look: look.wearing(look.hair).with_beard() }
                    }
                }
            }
        }
    }
}

#[component]
fn Swatch(colour: &'static str, label: String, chosen: bool, onpick: EventHandler<()>) -> Element {
    rsx! {
        button {
            class: "block",
            style: "--front: {colour}",
            aria_label: label,
            aria_pressed: chosen,
            onclick: move |_| onpick(()),
            if chosen {
                Icon { sign: Sign::Tick }
            }
        }
    }
}
