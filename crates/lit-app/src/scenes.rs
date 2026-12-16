//! The picture on each page of a story, put together from drawn parts.

use dioxus::prelude::*;

use crate::art::{Mood, Wiz};

#[derive(Clone, Copy)]
enum Thing {
    /// From `props.svg`, standing on its spot.
    Prop(&'static str),
    /// From `pictures.svg`, centred on its spot.
    Pic(&'static str),
    /// A sitting body in this colour, with paws in the other.
    Body(&'static str, &'static str),
    /// Standing on his spot, with this many folds.
    Wiz(u8, Mood),
}
use Mood::{Asleep, Happy, Joy, Listening};
use Thing::{Body, Pic, Prop, Wiz as Worm};

/// A thing, where it is, how large, and how far it leans in degrees.
type Placed = (Thing, i16, i16, f32, i16);

#[derive(Clone, Copy)]
enum Place {
    Indoors,
    Outdoors,
    Night,
}

/// Where the floor begins. Every scene is 800 by 500.
const FLOOR: i16 = 410;

const MUG: [(Place, &[Placed]); 6] = [
    (
        Place::Indoors,
        &[
            (Worm(3, Happy), 390, 330, 1.0, 0),
            (Prop("mug"), 390, 450, 1.1, 0),
        ],
    ),
    (
        Place::Indoors,
        &[
            (Worm(3, Listening), 390, 330, 1.0, 0),
            (Prop("mug"), 390, 450, 1.1, 0),
            (Prop("steam"), 170, 250, 1.0, 0),
            (Prop("steam"), 650, 220, 1.0, 0),
        ],
    ),
    (
        Place::Indoors,
        &[
            (Prop("mug"), 200, 450, 0.8, 0),
            (Prop("steam"), 190, 270, 0.6, 0),
            (Prop("hop"), 380, 270, 1.0, 0),
            (Worm(4, Joy), 580, 350, 1.0, 14),
        ],
    ),
    (
        Place::Indoors,
        &[
            (Worm(2, Happy), 400, 455, 1.1, 0),
            (Pic("hat"), 415, 175, 1.65, -4),
        ],
    ),
    (
        Place::Indoors,
        &[
            (Pic("hat"), 400, 345, 1.6, 0),
            (Body("#ff7d1f", "#fff"), 400, 235, 0.9, 0),
            (Pic("cat"), 400, 115, 1.0, 0),
        ],
    ),
    (
        Place::Indoors,
        &[
            (Worm(4, Joy), 300, 450, 1.1, 0),
            (Pic("hat"), 320, 110, 1.2, -8),
            (Body("#ff7d1f", "#fff"), 620, 270, 0.8, 16),
            (Pic("cat"), 650, 160, 0.95, 16),
        ],
    ),
];

const BUS: [(Place, &[Placed]); 6] = [
    (
        Place::Outdoors,
        &[
            (Prop("hut"), 660, 420, 1.15, 0),
            (Prop("bus"), 290, 450, 0.95, 0),
        ],
    ),
    (
        Place::Outdoors,
        &[
            (Prop("bus"), 400, 460, 1.3, 0),
            (Pic("dog"), 120, 225, 0.5, 0),
            (Pic("pig"), 260, 225, 0.52, 0),
        ],
    ),
    (
        Place::Outdoors,
        &[
            (Prop("bus"), 400, 460, 1.3, 0),
            (Pic("dog"), 120, 225, 0.5, 0),
            (Pic("pig"), 260, 225, 0.52, 0),
            (Prop("hen"), 400, 262, 0.42, 0),
            (Worm(1, Happy), 536, 285, 0.5, 0),
        ],
    ),
    (
        Place::Indoors,
        &[
            (Prop("seat"), 400, 460, 1.3, 0),
            (Prop("hen"), 660, 380, 0.8, 8),
            (Body("#ff7ab8", "#ffb3d6"), 330, 440, 2.1, 0),
            (Pic("pig"), 330, 150, 1.5, 0),
        ],
    ),
    (
        Place::Outdoors,
        &[
            (Worm(4, Joy), 380, 235, 0.85, 0),
            (Prop("bus"), 400, 470, 0.95, 0),
            (Pic("dog"), 196, 298, 0.36, 0),
            (Pic("pig"), 298, 298, 0.38, 0),
            (Prop("hen"), 402, 325, 0.3, 0),
        ],
    ),
    (
        Place::Outdoors,
        &[
            (Pic("sun"), 640, 120, 1.15, 0),
            (Prop("hill"), 400, 412, 1.0, 0),
            (Worm(5, Joy), 280, 285, 0.8, -6),
            (Prop("bus"), 300, 480, 0.8, 0),
            (Pic("dog"), 128, 335, 0.3, 0),
            (Pic("pig"), 214, 335, 0.32, 0),
            (Prop("hen"), 302, 358, 0.26, 0),
        ],
    ),
];

const NAP: [(Place, &[Placed]); 6] = [
    (
        Place::Night,
        &[
            (Prop("window"), 620, 140, 0.9, 0),
            (Prop("bed-back"), 400, 450, 1.1, 0),
            (Worm(1, Happy), 220, 330, 0.9, -8),
            (Prop("bed-front"), 400, 450, 1.1, 0),
        ],
    ),
    (
        Place::Night,
        &[
            (Prop("bubble"), 520, 150, 1.25, 0),
            (Pic("bat"), 520, 125, 0.95, 0),
            (Prop("bed-back"), 400, 450, 1.1, 0),
            (Worm(2, Listening), 220, 350, 0.9, 0),
            (Prop("bed-front"), 400, 450, 1.1, 0),
            (Prop("noise"), 90, 130, 0.9, 20),
        ],
    ),
    (
        Place::Night,
        &[
            (Prop("tap"), 640, 300, 1.2, 0),
            (Worm(3, Listening), 370, 330, 1.1, 0),
            (Prop("tub"), 400, 460, 1.35, 0),
        ],
    ),
    (
        Place::Night,
        &[
            (Prop("door"), 480, 430, 1.15, 0),
            (Prop("eyes"), 480, 190, 1.2, 0),
            (Worm(2, Listening), 180, 440, 0.9, 0),
        ],
    ),
    (
        Place::Night,
        &[
            (Prop("door"), 480, 430, 1.15, 0),
            (Prop("puddle"), 400, 452, 1.2, 0),
            (Body("#fff", "#8a4b2a"), 400, 450, 1.3, 0),
            (Pic("dog"), 400, 230, 1.4, 0),
            (Prop("drops"), 400, 320, 1.3, 0),
        ],
    ),
    (
        Place::Night,
        &[
            (Prop("window"), 640, 130, 0.8, 0),
            (Prop("bed-back"), 400, 450, 1.1, 0),
            (Worm(1, Asleep), 190, 350, 0.8, -14),
            (Prop("dog-asleep"), 370, 262, 0.9, 10),
            (Prop("bed-front"), 400, 450, 1.1, 0),
        ],
    ),
];

fn scene(story: &str, page: usize) -> Option<(Place, &'static [Placed])> {
    let pages = match story {
        "mug" => &MUG,
        "bus" => &BUS,
        "nap" => &NAP,
        _ => return None,
    };
    pages.get(page).copied()
}

#[component]
pub fn Scene(story: &'static str, page: usize) -> Element {
    let Some((place, things)) = scene(story, page) else {
        return rsx! {};
    };
    let (wall, floor) = match place {
        Place::Indoors => ("#ffd21f", "#ff8a5c"),
        Place::Outdoors => ("#2cc4f2", "#17b26a"),
        Place::Night => ("#4b35c9", "#2417a3"),
    };
    rsx! {
        svg {
            class: "scene",
            view_box: "0 0 800 500",
            style: "background: {wall}",
            "aria-hidden": "true",
            pointer_events: "none",
            rect { x: -3000, y: FLOOR, width: 8000, height: 3000, fill: floor }
            for (thing , x , y , size , lean) in things.iter().copied() {
                g {
                    transform: "translate({x} {y}) rotate({lean}) scale({size})",
                    // Kept as thick as the rest, however large the thing is.
                    stroke_width: 10.0 / size,
                    match thing {
                        Prop(name) => rsx! {
                            r#use { href: "#prop-{name}" }
                        },
                        Pic(name) => rsx! {
                            r#use { href: "#pic-{name}", x: "-110", y: "-110", width: "220", height: "220" }
                        },
                        Body(fur, paw) => rsx! {
                            g { style: "--body: {fur}; --paw: {paw}",
                                r#use { href: "#prop-body" }
                            }
                        },
                        Worm(folds, mood) => rsx! {
                            Wiz { folds, rise: 34.0, mood, up: true }
                        },
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lit_core::stories::STORIES;

    #[test]
    fn every_page_has_a_picture_made_of_things_that_exist() {
        let props = include_str!("../assets/props.svg");
        let pics = include_str!("../assets/pictures.svg");
        for s in &STORIES {
            for page in 0..s.pages.len() {
                let (_, things) = scene(s.id, page).expect(s.id);
                for (thing, ..) in things {
                    match thing {
                        Prop(n) => assert!(props.contains(&format!("\"prop-{n}\"")), "{n}"),
                        Pic(n) => assert!(pics.contains(&format!("\"pic-{n}\"")), "{n}"),
                        Body(..) | Worm(..) => {}
                    }
                }
            }
        }
    }
}
