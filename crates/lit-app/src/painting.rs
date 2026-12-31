//! Painting whatever they like. The picture stays while the app is open, and is never
//! saved or judged.

use dioxus::prelude::*;
use lit_core::{palette::FAVOURITES, voice::Prompt};

use crate::{
    art::{HomeButton, Icon, Sign},
    platform::{self, Sound, play, say},
};

/// What a finger does to the paper.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tool {
    /// By its place in `FAVOURITES`.
    Crayon(usize),
    Rubber,
}

impl Tool {
    fn pick(self) {
        platform::paint_with(match self {
            Self::Crayon(i) => Some(FAVOURITES[i].1),
            Self::Rubber => None,
        });
    }
}

#[component]
pub fn Painting(onhome: EventHandler<()>) -> Element {
    let mut tool = use_signal(|| Tool::Crayon(5));
    use_hook(|| say([Prompt::Paint]));
    let mut take = move |new: Tool| {
        tool.set(new);
        new.pick();
        play(Sound::Tap);
    };
    rsx! {
        div { class: "child painting",
            canvas {
                id: "paint",
                aria_label: "Paper",
                onmounted: move |_| {
                    platform::begin_painting();
                    tool.peek().pick();
                },
            }
            div { class: "crayons",
                for (i , (name , hex)) in FAVOURITES.into_iter().enumerate() {
                    button {
                        key: "{name}",
                        class: "crayon",
                        style: "--front: {hex}",
                        "data-wiggle": "no",
                        aria_label: name,
                        aria_pressed: tool() == Tool::Crayon(i),
                        onclick: move |_| take(Tool::Crayon(i)),
                        svg { view_box: "0 0 60 150", "aria-hidden": "true", pointer_events: "none",
                            path { class: "front", d: "M8 150V52H52V150Z" }
                            path { class: "front", d: "M14 52L24 10Q30 2 36 10L46 52Z" }
                            path { fill: "none", stroke_width: 6, d: "M8 78H52M8 92H52" }
                        }
                    }
                }
                button {
                    class: "crayon tool",
                    "data-wiggle": "no",
                    aria_label: "Rub out",
                    aria_pressed: tool() == Tool::Rubber,
                    onclick: move |_| take(Tool::Rubber),
                    Icon { sign: Sign::Rubber }
                }
                button {
                    class: "crayon tool",
                    "data-wiggle": "no",
                    aria_label: "New paper",
                    onclick: move |_| {
                        play(Sound::Page);
                        platform::new_paper();
                        if tool() == Tool::Rubber {
                            take(Tool::Crayon(5));
                        }
                    },
                    Icon { sign: Sign::Paper }
                }
            }
            HomeButton { class: "way-out", onpress: onhome }
        }
    }
}
