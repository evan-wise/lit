//! Lit: from recognising letters to reading three-letter words.

mod art;
mod colours;
mod exercise;
mod grown_ups;
mod letter_shape;
mod people;
mod platform;
mod reader;
mod recording;
mod scenes;
mod setup;
mod street;
mod strip;

use dioxus::prelude::*;
use lit_core::{
    exercise::Exercise,
    family::Family,
    letters::LETTERS,
    palette::Palette,
    progress::{Availability, Progress},
    schedule::Outcome,
    stories::{STORIES, Story},
};

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    use_hook(platform::prepare_voice);
    let saved = use_resource(platform::load);
    use_hook(platform::keep_offline);
    rsx! {
        style { {include_str!("../assets/lit.css")} }
        art::Drawings {}
        if let Some(s) = &*saved.read() {
            Main {
                start: s.progress.clone(),
                offset_mins: s.offset_mins,
                colour: s.colour.clone(),
                family: s.family.clone(),
            }
        }
    }
}

#[derive(Clone, PartialEq)]
enum Screen {
    Setup(&'static [setup::Step]),
    Colours,
    Street,
    Playing(Exercise),
    /// Choosing a story.
    Shelf,
    Reading(&'static Story),
    /// The PIN, on the way to the grown-ups' page.
    Gate,
    GrownUps,
    /// Recording the app's voice.
    Voice,
}

/// Dresses the grown-ups' first screens, before the child has picked a colour.
const NO_FAVOURITE_YET: &str = "#2a6bff";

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
fn Main(
    start: Progress,
    offset_mins: i32,
    colour: Option<String>,
    family: Option<Family>,
) -> Element {
    let mut progress = use_signal(|| start);
    let mut colour = use_signal(|| colour.filter(|c| Palette::new(c).is_some()));
    let mut family = use_signal(|| family);
    // Where a child starts: choosing a colour the first time, then the street.
    let child_start = move || match *colour.peek() {
        Some(_) => Screen::Street,
        None => Screen::Colours,
    };
    let mut screen = use_signal(|| match *family.peek() {
        Some(_) => child_start(),
        None => Screen::Setup(setup::EVERYTHING),
    });
    let clock = move || platform::clock(offset_mins);

    let next_exercise = move || {
        let p = progress.read();
        let mut rng = fastrand::Rng::with_seed(clock().unix_secs.unsigned_abs());
        Exercise::build(p.next_skill(clock()), &p, &mut rng)
    };
    let rest = use_callback(move |()| {
        let over = progress.read().availability(clock()) == Availability::DoneForToday;
        platform::say([if over { "say_done" } else { "say_rest" }]);
        screen.set(Screen::Street);
    });
    let stories = move || {
        let p = progress.read();
        STORIES.iter().filter(|s| p.can_read(s)).collect::<Vec<_>>()
    };
    let answered = move |(exercise, outcome): (Exercise, Outcome)| {
        let finished = progress.write().record(&exercise.skill, outcome, clock());
        platform::save(&progress.read());
        if finished {
            rest(());
        } else {
            screen.set(Screen::Playing(next_exercise()));
        }
    };

    let set_up = move |new: Family| {
        progress.write().initial = new.initial();
        platform::save(&progress.read());
        platform::save_family(&new);
        let first_time = family.replace(Some(new)).is_none();
        screen.set(if first_time {
            child_start()
        } else {
            Screen::GrownUps
        });
    };

    let people = family().unwrap_or_default();
    let view = match screen() {
        Screen::Setup(steps) => rsx! {
            setup::Setup {
                steps,
                start: people,
                ondone: set_up,
                oncancel: family.read().is_some().then(|| EventHandler::new(move |()| screen.set(Screen::GrownUps))),
            }
        },
        Screen::Gate => rsx! {
            setup::pin::Gate {
                family: people,
                seed: clock().unix_secs.unsigned_abs(),
                onopen: move |()| screen.set(Screen::GrownUps),
                onforgot: move |()| screen.set(Screen::Setup(setup::PIN)),
                onhome: move |()| screen.set(Screen::Street),
            }
        },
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
                family: people,
                stories: !stories().is_empty(),
                onstories: move |()| screen.set(Screen::Shelf),
                onstart: move |()| screen.set(Screen::Playing(next_exercise())),
                oncolours: move |()| screen.set(Screen::Colours),
                ongrownups: move |()| screen.set(Screen::Gate),
            }
        },
        Screen::Shelf => rsx! {
            reader::Shelf {
                stories: stories(),
                onopen: move |story| screen.set(Screen::Reading(story)),
                onhome: move |()| screen.set(Screen::Street),
            }
        },
        Screen::Reading(story) => rsx! {
            reader::Reader {
                story,
                ondone: move |()| {
                    progress.write().finish_story(clock());
                    platform::save(&progress.read());
                    rest(());
                },
                onhome: move |()| screen.set(Screen::Street),
            }
        },
        Screen::Playing(exercise) => rsx! {
            // A list of one, so that the key resets the exercise's state each time.
            for exercise in [exercise] {
                div {
                    key: "{progress.read().history().len()}",
                    height: "100%",
                    // For the browser test in `e2e`.
                    "data-kind": "{exercise.skill.kind:?}",
                    "data-target": "{exercise.skill.target}",
                    exercise::Play {
                        exercise: exercise.clone(),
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
            grown_ups::GrownUps {
                progress,
                colour,
                family: people,
                clock: clock(),
                onhome: move |()| screen.set(child_start()),
                onchange: move |steps| screen.set(Screen::Setup(steps)),
                onrecord: move |()| screen.set(Screen::Voice),
            }
        },
        Screen::Voice => rsx! {
            recording::Recorder { onback: move |()| screen.set(Screen::GrownUps) }
        },
    };
    let adults = matches!(
        screen(),
        Screen::Setup(_) | Screen::Gate | Screen::GrownUps | Screen::Voice
    );
    let favourite = colour().or_else(|| adults.then(|| NO_FAVOURITE_YET.to_owned()));
    rsx! {
        // `cover` lets the page draw behind a phone's camera; see --cut-top in lit.css.
        document::Meta {
            name: "viewport",
            content: "width=device-width, initial-scale=1, viewport-fit=cover",
        }
        div { class: "app", style: colours(favourite.as_deref()), {view} }
    }
}
