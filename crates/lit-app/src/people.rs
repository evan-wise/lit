//! Drawn people: the family, as chosen by a grown-up.

use dioxus::prelude::*;
use lit_core::{
    family::GrownUp,
    look::{HAIR_COLOURS, Look, SKINS},
    palette::FAVOURITES,
};

/// One layer of a drawing, from `people.svg`.
#[component]
fn Part(name: String) -> Element {
    rsx! {
        r#use { href: "#{name}", x: "-110", y: "-124", width: "220", height: "240" }
    }
}

/// How much of a person is in sight. There is always a whole person there.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Pose {
    /// Head and shoulders, as in a photo.
    #[default]
    Portrait,
    /// Behind a ledge along the bottom of the drawing, with hands on it.
    Peeking,
    /// From head to toe.
    #[expect(dead_code, reason = "for the pages that come next")]
    Standing,
}

/// Two arms, which can wave (`people.css`). Behind a ledge they are bent, and only the
/// hands show.
#[component]
fn Arms(child: bool) -> Element {
    let (x, y, size) = if child { (44, 94, 0.74) } else { (68, 92, 1.0) };
    rsx! {
        for (class , side) in [("arm left", -1), ("arm right", 1)] {
            g { transform: "translate({x * side} {y}) scale({size}) rotate({-9 * side})",
                g { class, Part { name: "person-arm" } }
            }
        }
    }
}

#[component]
pub fn Person(look: Look, #[props(default)] child: bool, #[props(default)] pose: Pose) -> Element {
    let colours = format!(
        "--skin: {}; --hair: {}; --cloth: {}",
        SKINS[look.skin()],
        HAIR_COLOURS[look.hair_colour()].1,
        FAVOURITES[look.clothes()].1,
    );
    // A child has narrower shoulders, and so a bigger head for their size.
    let head = child.then_some("translate(0 10) scale(1.1 1)");
    let hair = format!("{:?}", look.hair);
    let drawing = rsx! {
        g { transform: head, Part { name: "behind-{hair}" } }
        if pose != Pose::Peeking {
            Arms { child }
        } else {
            Part { name: "person-sleeves" }
        }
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
    };
    rsx! {
        svg {
            class: match pose {
                Pose::Portrait => "person",
                Pose::Peeking => "person peeking",
                Pose::Standing => "person standing",
            },
            view_box: match pose {
                Pose::Portrait => "-110 -124 220 240",
                Pose::Peeking => "-110 -124 220 228",
                Pose::Standing => "-110 -124 220 450",
            },
            style: colours,
            "aria-hidden": "true",
            pointer_events: "none",
            if pose == Pose::Peeking {
                // Hides what is below the ledge, but leaves room above and beside to hop
                // in. It keeps still while the person moves (`.mover`, in `press.js`).
                svg { x: "-210", y: "-344", width: "420", height: "448", view_box: "-210 -344 420 448",
                    g { class: "peeper mover", {drawing} }
                }
                g { class: "mover", Part { name: "person-hands" } }
            } else {
                {drawing}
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
