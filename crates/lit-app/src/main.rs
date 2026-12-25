//! Lit: from recognising letters to reading three-letter words.

mod art;
mod colours;
mod exercise;
mod grown_ups;
mod letter_shape;
mod notebook;
mod people;
mod platform;
mod players;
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
    progress::Availability,
    schedule::Outcome,
    stories::{STORIES, Story},
};

use players::Player;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    use_hook(platform::prepare_voice);
    use_hook(platform::prepare_sounds);
    use_hook(platform::steady_the_page);
    let saved = use_resource(platform::load);
    use_hook(platform::keep_offline);
    rsx! {
        style { {include_str!("../assets/lit.css")} }
        art::Drawings {}
        if let Some(s) = &*saved.read() {
            Main {
                offset_mins: s.offset_mins,
                family: s.family.clone(),
                players: s.players.clone(),
            }
        }
    }
}

#[derive(Clone, PartialEq)]
enum Screen {
    Setup(&'static [setup::Step]),
    /// Adding a brother or sister.
    NewChild,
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
    format!(
        "{paints}--sky: {}; --stage: {}; --pale: {}",
        p.sky, p.stage, p.pale
    )
}

#[component]
fn Main(offset_mins: i32, family: Option<Family>, players: Vec<Player>) -> Element {
    let mut family = use_signal(|| family);
    // Everyone else's things wait here, and are only changed on their turn.
    let mut waiting = use_signal(|| players);
    // Finds the child whose turn it is among those waiting.
    let mut take_turn = move |child: u32| {
        let at = waiting.peek().iter().position(|p| p.child == child);
        at.map(|at| waiting.write().remove(at))
    };
    let mut player = use_signal(|| {
        let child = family.peek().as_ref().map_or(0, |f| f.child().id);
        take_turn(child).unwrap_or_else(|| Player::new(child))
    });
    let mut play_as = move |child: u32| {
        if let Some(next) = take_turn(child) {
            waiting.write().push(player.replace(next));
            if let Some(f) = family.write().as_mut() {
                f.play_as(child);
                platform::save_family(f);
            }
        }
    };
    // Where a child starts: choosing a colour the first time, then the street.
    let child_start = move || match player.peek().colour {
        Some(_) => Screen::Street,
        None => Screen::Colours,
    };
    let mut screen = use_signal(|| match *family.peek() {
        Some(_) => child_start(),
        None => Screen::Setup(setup::EVERYTHING),
    });
    let clock = move || platform::clock(offset_mins);
    // Breaks and days end while the app stays open, so the street looks again.
    let mut now = use_signal(clock);
    use_future(move || async move {
        loop {
            platform::wait(10_000).await;
            now.set(clock());
        }
    });
    let availability = use_memo(move || {
        now();
        player.read().progress.availability(clock())
    });

    let next_exercise = move || {
        let p = &player.read().progress;
        let mut rng = fastrand::Rng::with_seed(clock().unix_secs.unsigned_abs());
        Exercise::build(p.next_skill(clock()), p, &mut rng)
    };
    let rest = use_callback(move |()| {
        let over = player.read().progress.availability(clock()) == Availability::DoneForToday;
        platform::say_goodbye(over);
        screen.set(Screen::Street);
    });
    let stories = move || {
        let p = &player.read().progress;
        STORIES.iter().filter(|s| p.can_read(s)).collect::<Vec<_>>()
    };
    let answered = move |(exercise, outcome): (Exercise, Outcome)| {
        let finished = player
            .write()
            .progress
            .record(&exercise.skill, outcome, clock());
        platform::save(&player.read());
        if finished {
            rest(());
        } else {
            screen.set(Screen::Playing(next_exercise()));
        }
    };

    let set_up = move |new: Family| {
        let child = new.child();
        if child.id != player.peek().child {
            waiting.write().push(player.replace(Player::new(child.id)));
        }
        player.write().progress.initial = child.initial();
        platform::save_child(&new, &player.read());
        let first_time = family.replace(Some(new)).is_none();
        screen.set(if first_time {
            child_start()
        } else {
            Screen::GrownUps
        });
    };

    let remove = move |child: u32| {
        let Some(mut left) = family() else { return };
        left.remove_child(child);
        if let Some(next) = take_turn(left.child().id) {
            player.set(next);
            platform::forget_child(&left, child);
            family.set(Some(left));
        }
    };

    let people = family().unwrap_or_default();
    // Somebody who already has a colour can play instead of one who has not.
    let someone_ready = waiting
        .read()
        .iter()
        .find(|p| p.colour.is_some())
        .map(|p| p.child);
    let view = match screen() {
        Screen::Setup(steps) => rsx! {
            setup::Setup {
                steps,
                start: people,
                ondone: set_up,
                oncancel: family.read().is_some().then(|| EventHandler::new(move |()| screen.set(Screen::GrownUps))),
            }
        },
        Screen::NewChild => rsx! {
            setup::Setup {
                steps: setup::CHILD,
                start: {
                    let mut more = people;
                    more.add_child();
                    more
                },
                ondone: set_up,
                oncancel: move |()| screen.set(Screen::GrownUps),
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
                chosen: player.read().colour.clone(),
                onpick: move |hex: String| {
                    player.write().colour = Some(hex);
                    platform::save_colour(&player.read());
                },
                ondone: move |()| screen.set(Screen::Street),
                onleave: someone_ready.map(|child| EventHandler::new(move |()| {
                    play_as(child);
                    screen.set(Screen::Street);
                })),
            }
        },
        Screen::Street => rsx! {
            street::Street {
                availability: availability(),
                known: LETTERS.iter().map(|l| l.ch).filter(|&c| player.read().progress.knows(c)).collect::<Vec<_>>(),
                family: people,
                onplayas: move |child| {
                    play_as(child);
                    screen.set(child_start());
                },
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
                    player.write().progress.finish_story(clock());
                    platform::save(&player.read());
                    rest(());
                },
                onhome: move |()| screen.set(Screen::Street),
            }
        },
        Screen::Playing(exercise) => rsx! {
            // A list of one, so that the key resets the exercise's state each time.
            for exercise in [exercise] {
                div {
                    key: "{player.read().progress.answers()}",
                    height: "100%",
                    // For the browser test in `e2e`.
                    "data-kind": "{exercise.skill.kind:?}",
                    "data-target": "{exercise.skill.target}",
                    exercise::Play {
                        exercise: exercise.clone(),
                        turn: player.read().progress.answers(),
                        done: match player.read().progress.availability(clock()) {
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
                player,
                family: people,
                clock: clock(),
                onhome: move |()| screen.set(child_start()),
                onchange: move |steps| screen.set(Screen::Setup(steps)),
                onrecord: move |()| screen.set(Screen::Voice),
                onplayas: play_as,
                onadd: move |()| screen.set(Screen::NewChild),
                onremove: remove,
            }
        },
        Screen::Voice => rsx! {
            recording::Recorder { onback: move |()| screen.set(Screen::GrownUps) }
        },
    };
    let adults = matches!(
        screen(),
        Screen::Setup(_) | Screen::NewChild | Screen::Gate | Screen::GrownUps | Screen::Voice
    );
    let favourite = player
        .read()
        .colour
        .clone()
        .or_else(|| adults.then(|| NO_FAVOURITE_YET.to_owned()));
    rsx! {
        // `cover` lets the page draw behind a phone's camera; see --cut-top in lit.css.
        // Zooming is off because a child who zooms in by accident cannot get back out.
        document::Meta {
            name: "viewport",
            content: "width=device-width, initial-scale=1, maximum-scale=1, user-scalable=no, viewport-fit=cover",
        }
        div { class: if player.read().progress.calm && !adults { "app calm" } else { "app" }, style: colours(favourite.as_deref()), {view} }
    }
}
