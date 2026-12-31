//! What goes on around an answer found without help. They take turns, so that none is a
//! prize for anything. The picture and what it means stay the main thing.

use dioxus::prelude::*;
use lit_core::family::Family;

use crate::{
    art::Scraps,
    hand::Splash,
    notebook::Doodle,
    people::{Person, Pose},
    platform::{Sound, play},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Party {
    /// The people the child lives with jump up to see.
    Family,
    /// The picture lands in a splash of paint.
    Paint,
    /// Scraps of paper come down.
    Paper,
    /// Crayons draw all around it.
    Crayons,
    /// A toy train brings everyone past.
    Train,
    /// Books fly up like birds.
    Books,
}

impl Party {
    const ALL: [Self; 6] = [
        Self::Family,
        Self::Paint,
        Self::Paper,
        Self::Crayons,
        Self::Train,
        Self::Books,
    ];

    /// Questions go round in threes (`Progress::next_skill`), new ones among them.
    /// Shifting by one each round keeps any party from belonging to one sort.
    pub fn at(turn: u32) -> Self {
        let all = Self::ALL.len() as u32;
        Self::ALL[((turn + turn / all) % all) as usize]
    }

    pub fn class(self) -> &'static str {
        match self {
            Self::Family => "family",
            Self::Paint => "paint",
            Self::Paper => "",
            Self::Crayons => "crayoned",
            Self::Train => "railway",
            Self::Books => "library",
        }
    }

    /// Whether it is on white paper, where white letters would be lost.
    pub fn on_paper(self) -> bool {
        matches!(self, Self::Paint | Self::Crayons)
    }
}

#[component]
pub fn Around(party: Party, family: Family) -> Element {
    match party {
        Party::Family => rsx! {
            Crowd { family }
        },
        Party::Paint => rsx! {
            for i in 0..4_u8 {
                Splash { seed: i + 4, class: "p{(i + 1) % 4} corner{i}" }
            }
        },
        Party::Paper => rsx! {
            Scraps {}
        },
        Party::Crayons => rsx! {
            div { class: "drawings", "aria-hidden": "true",
                for which in [0, 1, 3, 6] {
                    Doodle { which }
                }
            }
        },
        Party::Train => rsx! {
            Train { family }
        },
        Party::Books => rsx! {
            for i in 0..9_u8 {
                FlyingBook { i }
            }
        },
    }
}

/// Everybody at home, children first.
fn everyone(family: &Family) -> Vec<(lit_core::look::Look, bool)> {
    let children = family.children().iter().map(|c| (c.look, true));
    let grown_ups = family.grown_ups().iter().map(|g| (g.look, false));
    children.chain(grown_ups).collect()
}

/// Everyone from the street, looking over the bar.
#[component]
fn Crowd(family: Family) -> Element {
    rsx! {
        div { class: "crowd",
            for (i , (look , child)) in everyone(&family).into_iter().enumerate() {
                button {
                    class: "fan",
                    style: "--i: {i}",
                    "data-wiggle": "crowd",
                    "data-poke": "hop",
                    aria_label: "Hooray",
                    onclick: move |_| play(Sound::Hop),
                    Person { look, child, pose: Pose::Peeking }
                }
            }
        }
    }
}

#[component]
fn Train(family: Family) -> Element {
    rsx! {
        div { class: "train", "aria-hidden": "true",
            for (i , (look , child)) in everyone(&family).into_iter().enumerate() {
                div { class: "wagon p{(i + 1) % 4}",
                    Person { look, child, pose: Pose::Peeking }
                    svg { view_box: "0 0 200 90",
                        path { d: "M-14 62H4", fill: "none" }
                        path { class: "front", d: "M6 4H194L188 66H12Z" }
                        Wheel { x: 50.0, y: 68.0, r: 19.0 }
                        Wheel { x: 150.0, y: 68.0, r: 19.0 }
                    }
                }
            }
            div { class: "wagon engine p0",
                svg { view_box: "0 0 220 200",
                    circle { class: "smoke", cx: 166, cy: 26, r: 15, fill: "#fff" }
                    circle { class: "smoke", style: "animation-delay: -0.6s", cx: 166, cy: 26, r: 15, fill: "#fff" }
                    path { d: "M-10 172H8", fill: "none" }
                    path { class: "p2 front", d: "M148 96L142 44H190L184 96Z" }
                    path { class: "front", d: "M8 176V36H98V92H206Q216 134 206 176Z" }
                    path { class: "p1 front", d: "M-4 40L4 18H104L112 40Z" }
                    path { class: "paper", d: "M28 56H78V94H28Z" }
                    Wheel { x: 54.0, y: 172.0, r: 26.0 }
                    Wheel { x: 164.0, y: 178.0, r: 20.0 }
                }
            }
        }
    }
}

#[component]
fn Wheel(x: f32, y: f32, r: f32) -> Element {
    rsx! {
        g { transform: "translate({x} {y})",
            g { class: "wheeling",
                circle { r, fill: "var(--gold)" }
                path { fill: "none", stroke_width: 7, d: "M{-r} 0H{r}M0 {-r}V{r}" }
            }
        }
    }
}

/// A book that flaps its covers. Where and when are different for each.
#[component]
fn FlyingBook(i: u8) -> Element {
    let n = f32::from(i);
    let (left, late) = ((n * 61.8 + 6.0) % 92.0, n * 0.17);
    let (size, lean) = (13.0 + (n * 3.7) % 7.0, (n * 23.0) % 36.0 - 18.0);
    rsx! {
        div {
            class: "flying p{i % 4}",
            style: "--late: {late}s; left: {left}%; width: {size}vmin; --lean: {lean}deg",
            "aria-hidden": "true",
            svg { view_box: "-100 -60 200 120",
                g { class: "flap",
                    path { class: "front", d: "M0 40L-92 22V-44L0 -22Z" }
                    path { class: "paper", d: "M0 26L-80 8V-50Q-30 -52 0 -26Z" }
                }
                g { class: "flap other",
                    path { class: "front", d: "M0 40L92 22V-44L0 -22Z" }
                    path { class: "paper", d: "M0 26L80 8V-50Q30 -52 0 -26Z" }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sort_of_question_gets_every_party() {
        for sort in 0..3 {
            let seen: Vec<Party> = (0..12).map(|round| Party::at(round * 3 + sort)).collect();
            for party in Party::ALL {
                assert!(seen.contains(&party), "{party:?} never comes for {sort}");
            }
        }
    }

    #[test]
    fn no_party_comes_twice_running() {
        for turn in 0..100 {
            assert_ne!(Party::at(turn), Party::at(turn + 1), "{turn}");
        }
    }
}
