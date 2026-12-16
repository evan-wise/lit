//! Proof of concept: from recognising letters to reading three-letter words.
//!
//! Deliberately unstyled. It exists to test the teaching, not the look.

mod exercise;
mod grown_ups;
mod letter_shape;
mod platform;

use dioxus::prelude::*;
use lit_core::{
    exercise::Exercise,
    progress::{Availability, Progress, SESSION_LENGTH},
    schedule::Outcome,
};

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let saved = use_resource(platform::load);
    use_hook(platform::keep_offline);
    match &*saved.read() {
        Some(s) => rsx! {
            Main { start: s.progress.clone(), offset_mins: s.offset_mins }
        },
        None => rsx! { "…" },
    }
}

#[derive(Clone, PartialEq)]
enum Screen {
    Home,
    Playing(Exercise),
    GrownUps,
}

#[component]
fn Main(start: Progress, offset_mins: i32) -> Element {
    let mut progress = use_signal(|| start);
    let mut screen = use_signal(|| Screen::Home);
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
            screen.set(Screen::Home);
        } else {
            screen.set(Screen::Playing(next_exercise()));
        }
    };

    match screen() {
        Screen::Home => rsx! {
            h1 { "Lit" }
            Start {
                availability: progress.read().availability(clock()),
                onstart: move |()| screen.set(Screen::Playing(next_exercise())),
            }
            hr {}
            button { onclick: move |_| screen.set(Screen::GrownUps), "Grown-ups" }
        },
        Screen::Playing(exercise) => rsx! {
            button { aria_label: "Home", onclick: move |_| screen.set(Screen::Home), "🏠" }
            if let Availability::Ready { done } = progress.read().availability(clock()) {
                progress { max: SESSION_LENGTH, value: done }
            }
            // A list of one, so that the key resets the exercise's state each time.
            for exercise in [exercise] {
                div {
                    key: "{progress.read().history().len()}",
                    // For the browser test in `scripts/e2e`.
                    "data-kind": "{exercise.skill.kind:?}",
                    "data-target": "{exercise.skill.target}",
                    exercise::Play { exercise: exercise.clone(), onanswer: answered }
                }
            }
        },
        Screen::GrownUps => rsx! {
            button { onclick: move |_| screen.set(Screen::Home), "Back" }
            grown_ups::GrownUps { progress, clock: clock() }
        },
    }
}

#[component]
fn Start(availability: Availability, onstart: EventHandler<()>) -> Element {
    match availability {
        Availability::Ready { .. } => rsx! {
            button { aria_label: "Play", font_size: "5rem", onclick: move |_| onstart(()), "▶️" }
        },
        Availability::Resting { mins_left } => rsx! {
            p { font_size: "5rem", "😴" }
            p { "Resting. Ready again in {mins_left} min." }
        },
        Availability::DoneForToday => rsx! {
            p { font_size: "5rem", "🌙" }
            p { "All done for today." }
        },
    }
}
