use dioxus::prelude::*;
use lit_core::{
    drawing::Reading,
    schedule::Outcome,
    skill::Skill,
    strokes::{self, Point, Stroke},
};

use crate::{art::Icon, platform::say};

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
/// to copy, and shows the order to write it in.
#[component]
pub fn Draw(skill: Skill, ondone: EventHandler<Outcome>) -> Element {
    let mut ink = use_signal(Vec::<Stroke>::new);
    let mut pen_down = use_signal(|| false);
    let mut helped = use_signal(|| false);
    let letter = skill.letter();

    let check = move |_| {
        let Some(reading) = Reading::new(&ink.read()) else {
            return;
        };
        match (reading.passes_as(letter), helped()) {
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

    let (left, right) = strokes::extent(letter);
    let middle = f32::midpoint(left, right);
    rsx! {
        svg {
            id: "draw",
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
            // The paper: lines to write on, and the letter to copy if needed.
            svg {
                view_box: "{middle - 80.0} -18 160 176",
                overflow: "visible",
                pointer_events: "none",
                g { class: "rules",
                    path { class: "top", d: "M-3000 0H3000M-3000 40H3000" }
                    path { d: "M-3000 100H3000" }
                }
                if helped() {
                    g { class: "guide",
                        for d in strokes::paths(letter) {
                            path { d }
                        }
                    }
                    for (i , stroke) in strokes::strokes(letter).into_iter().enumerate() {
                        circle { class: "begin", cx: stroke[0].0, cy: stroke[0].1, r: if i == 0 { 8 } else { 5 } }
                    }
                    for (i , d) in strokes::paths(letter).enumerate() {
                        path { class: "show", d, path_length: 1, style: "animation-delay: {0.4 + i as f32 * 1.1}s" }
                    }
                }
            }
            for stroke in ink.read().iter() {
                polyline { class: "ink", points: points_attr(stroke), pointer_events: "none" }
            }
        }
        div { class: "bar",
            button { class: "block p1", aria_label: "Rub out", onclick: move |_| ink.write().clear(), Icon { name: "rubber" } }
            button { class: "block p2", aria_label: "Done", onclick: check, Icon { name: "tick" } }
        }
    }
}
