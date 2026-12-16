//! Lit: from recognising letters to reading three-letter words.

mod art;
mod colours;
mod exercise;
mod grown_ups;
mod letter_shape;
mod platform;
mod street;
mod strip;

use dioxus::prelude::*;
use lit_core::{
    exercise::Exercise,
    letters::LETTERS,
    palette::Palette,
    progress::{Availability, Progress},
    schedule::Outcome,
};

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let saved = use_resource(platform::load);
    use_hook(platform::keep_offline);
    rsx! {
        style { {include_str!("../assets/lit.css")} }
        art::Drawings {}
        if let Some(s) = &*saved.read() {
            Main { start: s.progress.clone(), offset_mins: s.offset_mins, colour: s.colour.clone() }
        }
    }
}

#[derive(Clone, PartialEq)]
enum Screen {
    Colours,
    Street,
    Playing(Exercise),
    GrownUps,
}

/// The palette as CSS variables. Before a colour is chosen, Wiz is plain paper.
fn colours(favourite: Option<&str>) -> String {
    let Some(p) = favourite.and_then(Palette::new) else {
        return "--sky: #ffd21f; --pale: #fff; --p0: #fff; --b0: #cfd6f2; --p1: #8f9bd0".to_owned();
    };
    let paints: String = p
        .paints
        .iter()
        .enumerate()
        .map(|(i, c)| format!("--p{i}: {}; --b{i}: {}; ", c.front, c.back))
        .collect();
    // Celebrations need a colour that is neither the sky nor common in pictures.
    let stage = if p.sky == "#ffd21f" {
        "#2cc4f2"
    } else {
        "#b9a2ff"
    };
    format!(
        "{paints}--sky: {}; --stage: {stage}; --pale: {}",
        p.sky, p.pale
    )
}

#[component]
fn Main(start: Progress, offset_mins: i32, colour: Option<String>) -> Element {
    let mut progress = use_signal(|| start);
    let mut colour = use_signal(|| colour.filter(|c| Palette::new(c).is_some()));
    let mut screen = use_signal(|| match *colour.peek() {
        Some(_) => Screen::Street,
        None => Screen::Colours,
    });
    let clock = move || platform::clock(offset_mins);

    let next_exercise = move || {
        let p = progress.read();
        let mut rng = fastrand::Rng::with_seed(clock().unix_secs.unsigned_abs());
        Exercise::build(p.next_skill(clock()), &p, &mut rng)
    };
    let answered = move |(exercise, outcome): (Exercise, Outcome)| {
        let finished = progress.write().record(&exercise.skill, outcome, clock());
        platform::save(&progress.read());
        if finished {
            let over = progress.read().availability(clock()) == Availability::DoneForToday;
            platform::say([if over { "say_done" } else { "say_rest" }]);
            screen.set(Screen::Street);
        } else {
            screen.set(Screen::Playing(next_exercise()));
        }
    };

    let view = match screen() {
        Screen::Colours => rsx! {
            colours::Colours {
                chosen: colour(),
                onpick: move |hex: String| {
                    platform::save_colour(&hex);
                    colour.set(Some(hex));
                },
                ondone: move |()| screen.set(Screen::Street),
            }
        },
        Screen::Street => rsx! {
            street::Street {
                availability: progress.read().availability(clock()),
                known: LETTERS.iter().map(|l| l.ch).filter(|&c| progress.read().knows(c)).collect::<Vec<_>>(),
                onstart: move |()| screen.set(Screen::Playing(next_exercise())),
                oncolours: move |()| screen.set(Screen::Colours),
                ongrownups: move |()| screen.set(Screen::GrownUps),
            }
        },
        Screen::Playing(exercise) => rsx! {
            // A list of one, so that the key resets the exercise's state each time.
            for exercise in [exercise] {
                div {
                    key: "{progress.read().history().len()}",
                    height: "100%",
                    // For the browser test in `scripts/e2e`.
                    "data-kind": "{exercise.skill.kind:?}",
                    "data-target": "{exercise.skill.target}",
                    exercise::Play {
                        exercise: exercise.clone(),
                        listener: progress.read().listener,
                        turn: progress.read().history().len(),
                        done: match progress.read().availability(clock()) {
                            Availability::Ready { done } => done,
                            _ => 0,
                        },
                        onanswer: answered,
                        onhome: move |()| screen.set(Screen::Street),
                    }
                }
            }
        },
        Screen::GrownUps => rsx! {
            div { class: "page",
                button { onclick: move |_| screen.set(Screen::Street), "Back" }
                grown_ups::GrownUps { progress, colour, clock: clock() }
            }
        },
    };
    rsx! {
        div { class: "app", style: colours(colour().as_deref()), {view} }
    }
}
