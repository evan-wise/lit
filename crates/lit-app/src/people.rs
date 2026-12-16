//! Drawn people: the family, as chosen by a grown-up.

use dioxus::prelude::*;
use lit_core::{
    family::{GrownUp, HAIR_COLOURS, Look, SKINS},
    palette::FAVOURITES,
};

/// One layer of a drawing, from `people.svg`.
#[component]
fn Part(name: String) -> Element {
    rsx! {
        r#use { href: "#{name}", x: "-110", y: "-124", width: "220", height: "240" }
    }
}

#[component]
pub fn Person(look: Look, #[props(default)] child: bool) -> Element {
    let colours = format!(
        "--skin: {}; --hair: {}; --cloth: {}",
        SKINS[look.skin()],
        HAIR_COLOURS[look.hair_colour()].1,
        FAVOURITES[look.clothes()].1,
    );
    // A child has narrower shoulders, and so a bigger head for their size.
    let head = child.then_some("translate(0 10) scale(1.1 1)");
    let hair = format!("{:?}", look.hair);
    rsx! {
        svg {
            class: "person",
            view_box: "-110 -124 220 240",
            style: colours,
            "aria-hidden": "true",
            pointer_events: "none",
            g { transform: head, Part { name: "behind-{hair}" } }
            Part { name: if child { "person-child" } else { "person-adult" } }
            g { transform: head,
                Part { name: "person-head" }
                if look.beard {
                    Part { name: "person-beard" }
                }
                Part { name: "person-eyes" }
                Part { name: "person-mouth" }
                Part { name: "hair-{hair}" }
                if look.glasses {
                    Part { name: "person-glasses" }
                }
            }
        }
    }
}

/// Everyone looking after the child, side by side.
#[component]
pub fn GrownUpPeople(people: Vec<GrownUp>) -> Element {
    rsx! {
        span { class: "people",
            for person in people {
                Person { look: person.look }
            }
        }
    }
}
