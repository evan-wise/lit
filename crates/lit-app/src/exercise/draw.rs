use dioxus::prelude::*;
use lit_core::{
    drawing,
    schedule::Outcome,
    skill::Skill,
    strokes::{self, Point, Stroke},
};

use crate::platform::say;

const SIZE: u32 = 320;

fn point(e: &PointerEvent) -> Point {
    let p = e.element_coordinates();
    (p.x as f32, p.y as f32)
}

fn points_attr(stroke: &Stroke) -> String {
    stroke
        .iter()
        .map(|(x, y)| format!("{x:.1},{y:.1} "))
        .collect()
}

/// Draw the letter with a finger. After one miss, the letter appears underneath
/// to copy.
#[component]
pub fn Draw(skill: Skill, ondone: EventHandler<Outcome>) -> Element {
    let mut ink = use_signal(Vec::<Stroke>::new);
    let mut pen_down = use_signal(|| false);
    let mut helped = use_signal(|| false);
    let letter = skill.letter();

    let check = move |_| {
        let Some(verdict) = drawing::judge(letter, &ink.read()) else {
            return;
        };
        match (verdict.accepted, helped()) {
            (true, false) => ondone(Outcome::Unaided),
            (true, true) => ondone(Outcome::Helped),
            (false, true) => ondone(Outcome::Missed),
            (false, false) => {
                helped.set(true);
                ink.write().clear();
                say(["say_try_again".to_owned(), format!("name_{letter}")]);
            }
        }
    };

    rsx! {
        svg {
            id: "draw",
            width: "{SIZE}",
            height: "{SIZE}",
            // `touch-action` stops the page scrolling while a finger is drawing.
            style: "border: 1px solid; touch-action: none",
            fill: "none",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            onpointerdown: move |e| {
                pen_down.set(true);
                ink.write().push(vec![point(&e)]);
            },
            onpointermove: move |e| {
                if pen_down() && let Some(stroke) = ink.write().last_mut() {
                    stroke.push(point(&e));
                }
            },
            onpointerup: move |_| pen_down.set(false),
            onpointerleave: move |_| pen_down.set(false),
            if helped() {
                g {
                    transform: "translate(90 30) scale(1.8)",
                    stroke: "silver",
                    stroke_width: "12",
                    pointer_events: "none",
                    for d in strokes::paths(letter) {
                        path { d }
                    }
                }
            }
            for stroke in ink.read().iter() {
                polyline {
                    points: points_attr(stroke),
                    stroke: "currentColor",
                    stroke_width: "14",
                    pointer_events: "none",
                }
            }
        }
        p {
            button { aria_label: "Rub out", font_size: "2rem", onclick: move |_| ink.write().clear(), "🧽" }
            button { aria_label: "Done", font_size: "2rem", onclick: check, "✅" }
        }
    }
}
