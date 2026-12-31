//! Home: books standing on a shelf as a street of houses.

mod houses;

use dioxus::prelude::*;
use lit_core::{
    family::{Child, Family},
    sittings::Availability,
};

use crate::{
    art::{Icon, Sign},
    letter_shape::Lettering,
    people::{Person, Pose},
    platform::{Sound, play, say_goodbye},
};
use houses::{PLANS, Scenery};

#[component]
pub fn Street(
    availability: Availability,
    /// Letters the child knows. Their windows are lit.
    known: Vec<char>,
    family: Family,
    onplayas: EventHandler<u32>,
    /// Whether any story is open yet.
    stories: bool,
    onstart: EventHandler<()>,
    onstories: EventHandler<()>,
    oncolours: EventHandler<()>,
    ongrownups: EventHandler<()>,
) -> Element {
    let mut entering = use_signal(|| false);
    let open = matches!(availability, Availability::Ready { .. });
    let night = availability == Availability::DoneForToday;
    let press = move |()| {
        if open {
            entering.set(true);
            play(Sound::Door);
        } else {
            say_goodbye(night);
        }
    };
    rsx! {
        div { class: if night { "child night" } else { "child" },
            button { class: "corner palette", aria_label: "Choose a colour", onclick: move |_| oncolours(()),
                Icon { sign: Sign::Palette }
            }
            div {
                class: if entering() { "street entering" } else { "street" },
                height: "100%",
                onanimationend: move |e| {
                    if entering() && e.animation_name() == "enter" {
                        onstart(());
                    }
                },
                for plan in &PLANS {
                    Scenery {
                        plan,
                        known: known.clone(),
                        open,
                        night,
                        onpress: press,
                        onstories: (stories && open).then_some(onstories),
                    }
                }
            }
            div { class: "whose-turn",
                Lettering { text: family.child().name.clone() }
                if let Availability::Resting { mins_left } = availability {
                    p { class: "note", "Resting: {mins_left} min" }
                } else if night {
                    p { class: "note", "All done for today." }
                }
            }
            Ledge {
                family,
                onplayas: move |id| {
                    if !entering() {
                        play(Sound::Hop);
                        onplayas(id);
                    }
                },
                ongrownups,
            }
        }
    }
}

/// The family looks over a ledge, holding on to it.
#[component]
fn Ledge(family: Family, onplayas: EventHandler<u32>, ongrownups: EventHandler<()>) -> Element {
    let child = family.child();
    // Brothers and sisters wait behind for their turn.
    let waiting = family.children().iter().filter(|c| c.id != child.id);
    rsx! {
        div { class: "ledge",
            div { class: "children",
                button { class: "child-tag", aria_label: "{child.name}", onclick: move |_| play(Sound::Hop),
                    Person { look: child.look, child: true, pose: Pose::Peeking }
                }
                for Child { id , name , look } in waiting.cloned() {
                    button {
                        key: "{id}",
                        class: "waiting",
                        "data-wiggle": "waiting",
                        aria_label: "{name}",
                        onclick: move |_| onplayas(id),
                        Person { look, child: true, pose: Pose::Peeking }
                    }
                }
            }
            button { class: "grown-ups", "data-wiggle": "no", aria_label: "Grown-ups", onclick: move |_| ongrownups(()),
                for person in family.grown_ups() {
                    Person { look: person.look, pose: Pose::Peeking }
                }
            }
        }
    }
}
