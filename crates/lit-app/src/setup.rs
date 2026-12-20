//! Setting up: a grown-up says who is at home, chooses a PIN, gives the child's
//! name, and draws everyone. The same steps change any of it later.

mod looks;
pub mod pin;

use dioxus::prelude::*;
use lit_core::family::{Child, Family, GrownUp, HOUSEHOLDS, MAX_NAME, household};

use crate::{
    art::Icon,
    letter_shape::Lettering,
    people::{GrownUpPeople, Person},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Household,
    GrownUps,
    Pin,
    Name,
    Child,
}

/// The first time. The grown-up's part comes before the part done together.
pub const EVERYTHING: &[Step] = &[
    Step::Household,
    Step::GrownUps,
    Step::Pin,
    Step::Name,
    Step::Child,
];
pub const GROWN_UPS: &[Step] = &[Step::Household, Step::GrownUps];
pub const PIN: &[Step] = &[Step::Pin];
pub const CHILD: &[Step] = &[Step::Name, Step::Child];

#[component]
pub fn Setup(
    steps: &'static [Step],
    start: Family,
    ondone: EventHandler<Family>,
    /// Leaves without changing anything. Not offered the first time.
    oncancel: Option<EventHandler<()>>,
) -> Element {
    let mut family = use_signal(|| start);
    let mut at = use_signal(|| 0_usize);
    let first_time = oncancel.is_none();

    let next = use_callback(move |()| {
        if at() + 1 < steps.len() {
            at += 1;
        } else {
            ondone(family());
        }
    });
    let back = (at() > 0 || !first_time).then(|| {
        Callback::new(move |()| match oncancel {
            Some(cancel) if at() == 0 => cancel(()),
            _ => at -= 1,
        })
    });
    let name = family.read().child().name.clone();

    match steps[at()] {
        Step::Household => rsx! {
            Page {
                title: if first_time { "Hello, grown-up!" } else { "Who is at home?" },
                onback: back,
                if first_time {
                    p {
                        "Lit helps your child learn to read. First, who is at home? "
                        "Your picture will mark the way to your own page."
                    }
                    p { "Everything you enter stays on this device." }
                }
                Households {
                    chosen: family.read().grown_ups().to_vec(),
                    onpick: move |i: usize| {
                        family.write().set_household(HOUSEHOLDS[i].1);
                        next(());
                    },
                }
            }
        },
        Step::GrownUps => rsx! {
            looks::GrownUpLooks { family, onback: back, onnext: next }
        },
        Step::Pin => rsx! {
            pin::NewPin {
                onback: back,
                onpin: move |pin: String| {
                    family.write().pin = pin;
                    next(());
                },
            }
        },
        Step::Name => rsx! {
            Page {
                title: "Your child's name",
                onback: back,
                onnext: (!name.is_empty()).then_some(next),
                p { "Just the first name. Lit puts it on the street, and teaches its first letter first." }
                div { class: "name",
                    input {
                        r#type: "text",
                        aria_label: "First name",
                        placeholder: "First name",
                        autocomplete: "off",
                        autocapitalize: "words",
                        spellcheck: "false",
                        maxlength: MAX_NAME as i64,
                        initial_value: "{name}",
                        oninput: move |e| family.write().child_mut().set_name(&e.value()),
                        onkeydown: move |e| {
                            if e.key() == Key::Enter && !family.read().child().name.is_empty() {
                                next(());
                            }
                        },
                    }
                    div { class: "block p0",
                        if !name.is_empty() {
                            Lettering { text: name.clone() }
                        }
                    }
                }
            }
        },
        Step::Child => rsx! {
            looks::ChildLook { family, onback: back, onnext: next }
        },
    }
}

/// One step: a title on the sky, what to choose, and the way back and on.
#[component]
fn Page(
    title: String,
    onback: Option<Callback>,
    /// Missing until this step has an answer.
    #[props(default)]
    onnext: Option<Callback>,
    children: Element,
) -> Element {
    rsx! {
        div { class: "adult step",
            h1 { Lettering { text: title } }
            {children}
            Ways { onback, onnext }
        }
    }
}

#[component]
fn Ways(onback: Option<Callback>, onnext: Option<Callback>) -> Element {
    rsx! {
        if onback.is_some() || onnext.is_some() {
            div { class: "ways",
                if let Some(back) = onback {
                    button { class: "block back", onclick: move |_| back(()), Icon { name: "back" } "Back" }
                }
                if let Some(next) = onnext {
                    button { class: "block p2", onclick: move |_| next(()), "Next" Icon { name: "go" } }
                }
            }
        }
    }
}

#[component]
fn Households(chosen: Vec<GrownUp>, onpick: EventHandler<usize>) -> Element {
    rsx! {
        div { class: "households",
            for (i , (label , roles)) in HOUSEHOLDS.into_iter().enumerate() {
                button {
                    class: "block p{i % 4}",
                    aria_label: label,
                    onclick: move |_| onpick(i),
                    GrownUpPeople {
                        people: if chosen.iter().map(|g| g.role).eq(roles.iter().copied()) {
                            chosen.clone()
                        } else {
                            household(roles)
                        },
                    }
                    strong { "{label}" }
                }
            }
        }
    }
}

/// The child's picture, with their name if it is known.
#[component]
pub fn ChildTag(child: Child) -> Element {
    rsx! {
        Person { look: child.look, child: true }
        Lettering { text: child.name }
    }
}
