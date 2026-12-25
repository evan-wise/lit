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
use Mood::{Asleep, Happy, Joy, Leaning};
use Thing::{Body, Pic, Prop, Wiz as Worm};

/// A thing, where it is, how large, and how far it leans in degrees.
type Placed = (Thing, i16, i16, f32, i16);

#[derive(Clone, Copy)]
enum Place {
    Indoors,
    Outdoors,
    Night,
    Sea,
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
            (Worm(3, Leaning), 390, 330, 1.0, 0),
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
            (Worm(2, Leaning), 220, 350, 0.9, 0),
            (Prop("bed-front"), 400, 450, 1.1, 0),
            (Prop("noise"), 90, 130, 0.9, 20),
        ],
    ),
    (
        Place::Night,
        &[
            (Prop("tap"), 640, 300, 1.2, 0),
            (Worm(3, Leaning), 370, 330, 1.1, 0),
            (Prop("tub"), 400, 460, 1.35, 0),
        ],
    ),
    (
        Place::Night,
        &[
            (Prop("door"), 480, 430, 1.15, 0),
            (Prop("eyes"), 480, 190, 1.2, 0),
            (Worm(2, Leaning), 180, 440, 0.9, 0),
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

const RUG: [(Place, &[Placed]); 6] = [
    (
        Place::Indoors,
        &[
            (Prop("rug"), 400, 450, 1.15, 0),
            (Pic("bug"), 400, 350, 1.1, 0),
        ],
    ),
    (
        Place::Indoors,
        &[
            (Prop("rug"), 400, 450, 1.15, 0),
            (Pic("bug"), 190, 385, 0.6, 0),
            (Pic("rat"), 450, 335, 1.5, 0),
        ],
    ),
    (
        Place::Indoors,
        &[
            (Prop("rug"), 400, 450, 1.15, 0),
            (Pic("bug"), 130, 395, 0.5, 0),
            (Pic("rat"), 290, 370, 0.85, 0),
            (Body("#ff7d1f", "#fff"), 550, 445, 1.2, 0),
            (Pic("cat"), 550, 235, 1.1, 0),
        ],
    ),
    (
        Place::Indoors,
        &[
            (Prop("rug"), 400, 450, 1.15, 0),
            (Pic("bug"), 130, 395, 0.5, 0),
            (Pic("rat"), 260, 375, 0.75, 0),
            (Body("#ff7d1f", "#fff"), 410, 445, 0.95, 0),
            (Pic("cat"), 410, 275, 0.85, 0),
            (Body("#fff", "#8a4b2a"), 600, 445, 1.1, 0),
            (Pic("dog"), 600, 250, 1.0, 0),
        ],
    ),
    (
        Place::Indoors,
        &[
            (Prop("rug"), 400, 450, 1.15, 0),
            (Body("#ff7ab8", "#ffb3d6"), 400, 455, 1.9, 0),
            (Pic("pig"), 400, 175, 1.4, 0),
            (Pic("bug"), 110, 130, 0.5, -20),
            (Pic("rat"), 120, 300, 0.7, -14),
            (Pic("cat"), 690, 150, 0.75, 16),
            (Pic("dog"), 690, 340, 0.75, 14),
        ],
    ),
    (
        Place::Indoors,
        &[
            (Prop("rug"), 400, 450, 1.15, 0),
            (Body("#ff7ab8", "#ffb3d6"), 400, 455, 1.6, 0),
            (Pic("pig"), 400, 235, 1.2, 0),
            (Pic("bug"), 400, 85, 0.6, 0),
        ],
    ),
];

const VAN: [(Place, &[Placed]); 6] = [
    (
        Place::Outdoors,
        &[
            (Prop("hill"), 400, 412, 1.0, 0),
            (Pic("van"), 300, 330, 2.0, 0),
            (Prop("hen"), 660, 440, 1.1, 0),
        ],
    ),
    (
        Place::Outdoors,
        &[
            (Pic("box"), 270, 320, 1.6, 0),
            (Prop("hen"), 580, 440, 1.5, 0),
        ],
    ),
    (
        Place::Outdoors,
        &[
            (Pic("sun"), 680, 100, 0.8, 0),
            (Prop("hill"), 400, 412, 1.0, 0),
            (Pic("box"), 390, 175, 0.7, 0),
            (Pic("van"), 430, 345, 1.8, 0),
            (Prop("noise"), 210, 345, 1.2, 0),
        ],
    ),
    (
        Place::Outdoors,
        &[
            (Pic("log"), 620, 395, 1.2, 0),
            (Pic("van"), 330, 335, 1.7, -7),
            (Pic("box"), 420, 100, 0.75, 24),
        ],
    ),
    (
        Place::Outdoors,
        &[
            (Pic("jam"), 370, 140, 1.2, -6),
            (Pic("box"), 370, 350, 1.35, 0),
            (Prop("hen"), 640, 440, 1.1, 0),
            (Prop("hop"), 190, 170, 0.6, 0),
        ],
    ),
    (
        Place::Outdoors,
        &[
            (Pic("sun"), 660, 110, 0.8, 0),
            (Worm(4, Joy), 220, 440, 1.1, 0),
            (Pic("jam"), 410, 360, 1.0, 0),
            (Prop("hen"), 610, 440, 1.3, 0),
        ],
    ),
];

const SOCK: [(Place, &[Placed]); 6] = [
    (
        Place::Outdoors,
        &[
            (Prop("puddle"), 330, 395, 1.7, 0),
            (Pic("duck"), 330, 260, 1.7, 0),
            (Pic("sock"), 640, 300, 1.1, 0),
        ],
    ),
    (
        Place::Outdoors,
        &[
            (Prop("puddle"), 330, 395, 1.7, 0),
            (Pic("duck"), 330, 260, 1.7, 0),
            (Pic("sock"), 298, 100, 0.95, 180),
        ],
    ),
    (
        Place::Outdoors,
        &[
            (Prop("puddle"), 330, 395, 1.7, 0),
            (Pic("duck"), 330, 260, 1.7, 0),
            (Pic("sock"), 298, 100, 0.95, 180),
            (Prop("noise"), 200, 60, 0.7, 40),
            (Worm(4, Leaning), 620, 440, 1.1, -4),
        ],
    ),
    (
        Place::Outdoors,
        &[
            (Prop("puddle"), 230, 410, 1.3, 0),
            (Pic("duck"), 230, 300, 1.3, 0),
            (Worm(2, Joy), 580, 440, 1.2, 0),
            (Pic("sock"), 592, 108, 1.0, 180),
        ],
    ),
    (
        Place::Indoors,
        &[
            (Worm(1, Happy), 426, 128, 0.8, 0),
            (Pic("sock"), 400, 275, 2.1, 0),
            (Prop("steam"), 650, 220, 1.0, 0),
            (Prop("steam"), 160, 240, 0.8, 0),
        ],
    ),
    (
        Place::Night,
        &[
            (Prop("window"), 650, 130, 0.8, 0),
            (Worm(1, Asleep), 426, 128, 0.8, 0),
            (Pic("sock"), 400, 275, 2.1, 0),
            (Pic("duck"), 660, 370, 0.8, 0),
        ],
    ),
];

const SHIP: [(Place, &[Placed]); 6] = [
    (
        Place::Sea,
        &[
            (Pic("sun"), 690, 100, 0.8, 0),
            (Worm(3, Happy), 270, 330, 0.8, 0),
            (Pic("ship"), 440, 290, 2.1, 0),
        ],
    ),
    (
        Place::Sea,
        &[
            (Worm(3, Happy), 330, 330, 0.8, 0),
            (Pic("ship"), 500, 290, 2.1, 0),
            (Pic("net"), 130, 210, 1.5, 0),
        ],
    ),
    (
        Place::Sea,
        &[
            (Pic("net"), 420, 270, 2.3, 0),
            (Pic("fish"), 450, 300, 1.0, 0),
            (Worm(2, Leaning), 130, 440, 1.0, 8),
        ],
    ),
    (
        Place::Sea,
        &[
            (Pic("fish"), 420, 250, 2.4, 0),
            (Prop("tear"), 288, 296, 1.3, 0),
            (Prop("tear"), 330, 340, 1.0, 0),
        ],
    ),
    (
        Place::Sea,
        &[
            (Pic("net"), 600, 270, 1.8, 0),
            (Pic("fish"), 622, 290, 0.8, 0),
            (Prop("scissors"), 400, 220, 1.3, 0),
            (Worm(3, Happy), 190, 440, 1.1, 0),
        ],
    ),
    (
        Place::Sea,
        &[
            (Prop("heart"), 400, 90, 1.0, 0),
            (Pic("fish"), 500, 300, 1.6, 0),
            (Worm(3, Joy), 290, 430, 1.1, 6),
        ],
    ),
];

fn scene(story: &str, page: usize) -> Option<(Place, &'static [Placed])> {
    let pages = match story {
        "mug" => &MUG,
        "bus" => &BUS,
        "nap" => &NAP,
        "rug" => &RUG,
        "van" => &VAN,
        "sock" => &SOCK,
        "ship" => &SHIP,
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
        Place::Sea => ("#cfe6ff", "#2cc4f2"),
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
                        // The class lets a few things move a little; see stories.css.
                        Prop(name) => rsx! {
                            g { class: "is is-{name}", r#use { href: "#prop-{name}" } }
                        },
                        Pic(name) => rsx! {
                            g { class: "is is-{name}", r#use { href: "#pic-{name}", x: "-110", y: "-110", width: "220", height: "220" } }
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
