//! Home: books standing on a shelf as a street of houses.

mod houses;
pub mod land;
mod visitors;

use dioxus::prelude::*;
use lit_core::{
    family::{Child, Family},
    progress::Window,
    sittings::{Availability, TimeOfDay},
    surprises::Place,
};

use crate::{
    art::{Icon, Sign},
    game::Game,
    letter_shape::Lettering,
    people::{Person, Pose},
    platform::{Sound, play, say_goodbye, say_name},
};
use houses::{PLANS, Pane, Scenery};

/// The windows of a place, with those that are lit counted off.
fn panes(game: Game, place: Place) -> Vec<Pane> {
    let mut lit = 0..;
    game.progress(|p| {
        let pane = |taught| Pane {
            lit: p.lights(&taught).then(|| lit.next()).flatten(),
            taught,
        };
        Window::all(place).into_iter().map(pane).collect()
    })
}

/// Everything here is about the child whose turn it is.
#[component]
pub fn Street(
    game: Game,
    availability: Availability,
    time: TimeOfDay,
    onplayas: EventHandler<u32>,
    onstart: EventHandler<()>,
    onstories: EventHandler<()>,
    oncolours: EventHandler<()>,
    ongrownups: EventHandler<()>,
) -> Element {
    let mut entering = use_signal(|| false);
    let open = matches!(availability, Availability::Ready { .. });
    let resting = availability == Availability::DoneForToday;
    let night = time == TimeOfDay::Night;
    let press = move |()| {
        if open {
            entering.set(true);
            play(Sound::Door);
        } else {
            say_goodbye(resting);
        }
    };
    // The newest place, unless this child has gone back to look at another.
    let mut looking_at = use_signal(|| None::<(u32, Place)>);
    let furthest = game.progress(|p| p.place());
    let child = game.player(|p| p.child);
    let place = use_memo(move || {
        let (child, furthest) = (game.player(|p| p.child), game.progress(|p| p.place()));
        looking_at()
            .filter(|(who, _)| *who == child)
            .map_or(furthest, |(_, place)| place)
    });
    let knows = use_memo(move || game.known());
    let calm = game.progress(|p| p.calm);
    let visits = visitors::use_visits(
        place,
        knows,
        use_memo(use_reactive((&night,), |(n,)| n)).into(),
        use_memo(use_reactive((&(calm || !open),), |(s,)| s)).into(),
        game.clock().unix_secs.unsigned_abs(),
    );
    let family = game.family();
    let hour = match time {
        TimeOfDay::Morning => "morning",
        TimeOfDay::Noon => "noon",
        TimeOfDay::Evening => "evening",
        TimeOfDay::Night => "night",
    };
    let here = place();
    let panes = panes(game, here);
    let stories = !game.stories().is_empty();
    rsx! {
        div { class: "child home-page {hour}", "data-place": "{here:?}",
            button { class: "corner palette", aria_label: "Choose a colour", onclick: move |_| oncolours(()),
                Icon { sign: Sign::Palette }
            }
            GrownUps { family: family.clone(), onpress: ongrownups }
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
                        place: here,
                        panes: panes.clone(),
                        visits: visits(),
                        open,
                        time,
                        onpress: press,
                        onstories: (stories && open).then_some(onstories),
                    }
                }
            }
            if furthest > Place::Street {
                button { class: "corner signpost", aria_label: "Another place", onclick: move |_| {
                        play(Sound::Page);
                        let next = Place::ALL.into_iter().find(|p| *p > here && *p <= furthest);
                        looking_at.set(Some((child, next.unwrap_or_default())));
                    },
                    Icon { sign: Sign::Signpost }
                }
            }
            div { class: "whose-turn",
                if let Availability::Resting { mins_left } = availability {
                    p { class: "note", "Resting: {mins_left} min" }
                } else if resting {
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
            }
        }
    }
}

/// The grown-ups look on from a cloud. They are the way to their pages.
#[component]
fn GrownUps(family: Family, onpress: EventHandler<()>) -> Element {
    rsx! {
        button { class: "corner grown-ups", "data-wiggle": "no", aria_label: "Grown-ups", onclick: move |_| onpress(()),
            span { class: "afloat",
                span { class: "riders",
                    for person in family.grown_ups() {
                        Person { look: person.look }
                    }
                }
                svg { class: "seat", view_box: "-122 -46 244 96", "aria-hidden": "true", pointer_events: "none",
                    path { class: "paper", d: "M-88 42Q-124 38-116 6Q-108-20-78-12Q-62-38-32-22Q-4-44 26-22Q58-40 78-10Q110-18 116 8Q122 38 88 42Z" }
                }
            }
        }
    }
}

/// The child's name, painted on the wall. A band of colour runs through it now and then,
/// and it says itself when pressed.
#[component]
fn NameSign(id: u32, name: String) -> Element {
    let mut heard = use_signal(|| 0_u32);
    rsx! {
        button {
            class: if heard() > 0 { "name-sign heard" } else { "name-sign" },
            "data-poke": "",
            "data-wiggle": "no",
            aria_label: "Hear {name}",
            onclick: {
                let name = name.clone();
                move |_| {
                    heard += 1;
                    play(Sound::Hop);
                    say_name(id, &name);
                }
            },
            // A new key makes the wave run at once.
            for n in [heard()] {
                Lettering { key: "{n}", text: name.clone() }
            }
        }
    }
}

/// The children look over a ledge, holding on to it, with the name of the one whose turn
/// it is.
#[component]
fn Ledge(family: Family, onplayas: EventHandler<u32>) -> Element {
    let child = family.child();
    // Brothers and sisters wait behind for their turn.
    let waiting = family.children().iter().filter(|c| c.id != child.id);
    let (id, name) = (child.id, child.name.clone());
    rsx! {
        div { class: "ledge",
            div { class: "children",
                button { class: "child-tag", aria_label: "{child.name}", onclick: move |_| {
                        play(Sound::Hop);
                        say_name(id, &name);
                    },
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
            NameSign { key: "{child.id}", id: child.id, name: child.name.clone() }
        }
    }
}
