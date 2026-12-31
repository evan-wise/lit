//! What the answers to choose from are on. They take turns, whatever the question, so
//! that they are never a hint. All work the same: the front opens, and behind it is a
//! picture if it was right.

use dioxus::prelude::*;

use crate::hand::{BlockBox, BlockLid, Print, cut};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Toy {
    /// Wooden blocks, in a pile.
    Block,
    /// Picture books, on a shelf.
    Book,
    /// A child's drawings, taped to the wall.
    Drawing,
    /// Wagons of a toy train.
    Wagon,
}

impl Toy {
    const ALL: [Self; 4] = [Self::Block, Self::Drawing, Self::Wagon, Self::Book];

    /// Questions go round in threes, so each sort comes to every one of the four.
    pub fn at(turn: u32) -> Self {
        Self::ALL[turn as usize % Self::ALL.len()]
    }

    pub fn class(self) -> &'static str {
        match self {
            Self::Block => "of-blocks",
            Self::Book => "of-books",
            Self::Drawing => "of-drawings",
            Self::Wagon => "of-wagons",
        }
    }
}

/// What is behind the front, on a square of 200.
#[component]
pub fn Behind(toy: Toy, seed: u8) -> Element {
    let rough = |corners: &[(f32, f32)]| cut(corners, 1.8, seed);
    match toy {
        Toy::Block => rsx! {
            BlockBox { seed }
        },
        Toy::Book => rsx! {
            svg { class: "box", view_box: "0 0 200 200", "aria-hidden": "true", pointer_events: "none",
                path { class: "back", d: rough(&[(4.0, 2.0), (206.0, 2.0), (206.0, 198.0), (4.0, 198.0)]) }
                path { class: "paper", d: rough(&[(10.0, 10.0), (197.0, 10.0), (197.0, 190.0), (10.0, 190.0)]) }
                path { class: "rim", fill: "none", d: "M192 16V184" }
            }
        },
        Toy::Drawing => rsx! {
            svg { class: "box", view_box: "0 0 200 200", "aria-hidden": "true", pointer_events: "none",
                path { class: "paper", d: rough(&[(4.0, 4.0), (196.0, 4.0), (196.0, 196.0), (4.0, 196.0)]) }
            }
        },
        Toy::Wagon => rsx! {
            svg { class: "box", view_box: "0 0 200 200", "aria-hidden": "true", pointer_events: "none",
                path { fill: "none", d: "M-22 160H222" }
                path { class: "paper", d: rough(&[(6.0, 4.0), (194.0, 4.0), (194.0, 166.0), (6.0, 166.0)]) }
                for x in [48, 152] {
                    circle { cx: x, cy: 174, r: 23, fill: "var(--gold)" }
                    circle { cx: x, cy: 174, r: 5, fill: "none" }
                }
            }
        },
    }
}

#[component]
pub fn Front(toy: Toy, seed: u8) -> Element {
    let rough = |corners: &[(f32, f32)]| cut(corners, 2.5, seed);
    match toy {
        Toy::Block => rsx! {
            BlockLid { seed }
        },
        Toy::Book => rsx! {
            svg { class: "lid", view_box: "0 0 200 200", "aria-hidden": "true", pointer_events: "none",
                Print { d: rough(&[(2.0, 2.0), (198.0, 2.0), (198.0, 198.0), (2.0, 198.0)]), off: 6.0 }
                path { class: "back spine", d: rough(&[(2.0, 2.0), (26.0, 2.0), (26.0, 198.0), (2.0, 198.0)]) }
                path { class: "rim", fill: "none", d: "M42 18H184M42 182H184" }
            }
        },
        Toy::Drawing => rsx! {
            svg { class: "lid", view_box: "0 0 200 200", "aria-hidden": "true", pointer_events: "none",
                path { class: "paper", d: rough(&[(2.0, 2.0), (198.0, 2.0), (198.0, 198.0), (2.0, 198.0)]) }
                path { class: "front scribbled", stroke: "none", d: rough(&[(16.0, 16.0), (184.0, 16.0), (184.0, 184.0), (16.0, 184.0)]) }
                path { class: "tape", stroke: "none", d: "M68 -12L134 -8L132 18L66 14Z" }
            }
        },
        Toy::Wagon => rsx! {
            svg { class: "lid", view_box: "0 0 200 200", "aria-hidden": "true", pointer_events: "none",
                Print { d: rough(&[(2.0, 2.0), (198.0, 2.0), (190.0, 160.0), (10.0, 160.0)]), off: 6.0 }
                path { class: "rim", fill: "none", d: "M16 17H184M22 147H178" }
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sort_of_question_comes_on_every_toy() {
        for sort in 0..3 {
            for toy in Toy::ALL {
                assert!((0..4).any(|round| Toy::at(round * 3 + sort) == toy));
            }
        }
    }
}
