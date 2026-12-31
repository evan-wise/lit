use dioxus::prelude::*;
use lit_core::{
    drawing::Reading,
    schedule::{Outcome, Tries},
    skill::Skill,
    strokes::{self, Point, Stroke},
    voice::{Line, Prompt},
};

use crate::{
    art::{Icon, Sign},
    platform::{Sound, play, say},
};

fn point(e: &PointerEvent) -> Point {
    let p = e.element_coordinates();
    (p.x as f32, p.y as f32)
}

/// Wider than any fingertip, in pixels: a hand resting on the paper.
const PALM: f64 = 70.0;

fn points_attr(stroke: &Stroke) -> String {
    stroke
        .iter()
        .map(|(x, y)| format!("{x:.1},{y:.1} "))
        .collect()
}

/// Draw the letter with a finger. A letter still being learned is shown underneath
/// to `trace`, with the order to write it in. Otherwise it is drawn from memory,
/// and only appears after one miss. Copying beside it is as good as
/// going over it: only the shape is judged, never the place. It is on paper one time,
/// and on a chalkboard the next.
#[component]
pub fn Draw(skill: Skill, trace: bool, turn: u32, ondone: EventHandler<Outcome>) -> Element {
    let mut ink = use_signal(Vec::<Stroke>::new);
    // Which stroke each finger is drawing. A hand resting on the screen makes a
    // stroke of its own instead of dragging the letter about.
    let mut fingers = use_signal(Vec::<(i32, usize)>::new);
    let mut tries = use_signal(Tries::default);
    let letter = skill.letter();

    let mut rub_out = move || {
        ink.write().clear();
        fingers.write().clear();
    };
    let mut lift = move |e: PointerEvent| fingers.write().retain(|f| f.0 != e.pointer_id());
    let check = move |_| {
        let Some(reading) = Reading::new(&ink.read()) else {
            return;
        };
        if reading.passes_as(letter) {
            play(Sound::Right);
            ondone(tries().right());
        } else {
            let over = tries.write().slip();
            if let Some(outcome) = over {
                ondone(outcome);
            } else {
                rub_out();
                say([Prompt::TryAgain.into(), Line::Name(letter.into())]);
            }
        }
    };

    let (left, right) = strokes::extent(letter);
    let middle = f32::midpoint(left, right);
    rsx! {
        svg {
            id: "draw",
            class: if turn.is_multiple_of(2) { "" } else { "chalk" },
            onpointerdown: move |e| {
                if e.width() > PALM {
                    return;
                }
                lift(e.clone());
                fingers.write().push((e.pointer_id(), ink.read().len()));
                ink.write().push(vec![point(&e)]);
            },
            onpointermove: move |e| {
                let finger = fingers.read().iter().copied().find(|f| f.0 == e.pointer_id());
                if let Some((_, stroke)) = finger {
                    ink.write()[stroke].push(point(&e));
                }
            },
            onpointerup: lift,
            onpointercancel: lift,
            onpointerleave: lift,
            // The paper: lines to write on, and the letter to copy if needed.
            svg {
                view_box: "{middle - 80.0} -18 160 176",
                overflow: "visible",
                pointer_events: "none",
                g { class: "rules",
                    path { class: "top", d: "M-3000 0H3000M-3000 40H3000" }
                    path { d: "M-3000 100H3000" }
                }
                if trace || tries().helped() {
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
            button { class: "block p1", "data-wiggle": "no", aria_label: "Rub out", onclick: move |_| rub_out(), Icon { sign: Sign::Rubber } }
            button { class: "block p2", aria_label: "Done", onclick: check, Icon { sign: Sign::Tick } }
        }
    }
}
