//! Lit: from recognising letters to reading three-letter words.

mod art;
mod closet;
mod colours;
mod exercise;
mod found;
mod game;
mod grown_ups;
mod hand;
mod letter_shape;
mod notebook;
mod painting;
mod people;
mod platform;
mod players;
mod reader;
mod recording;
mod review;
mod scenes;
mod setup;
mod street;
mod strip;

use dioxus::prelude::*;
use lit_core::{
    exercise::Exercise, family::Family, palette::Palette, progress::Progress,
    sittings::Availability, stories::Story, surprises::Surprise,
};

use game::use_game;
use players::Players;

fn main() {
    dioxus::launch(App);
}

/// One stylesheet, in this order: later rules win. A name for `@keyframes` is shared by
/// all of them, so it may be used only once.
const STYLES: &str = concat!(
    include_str!("../assets/css/base.css"),
    include_str!("../assets/css/street.css"),
    include_str!("../assets/css/questions.css"),
    include_str!("../assets/css/joints.css"),
    include_str!("../assets/css/stories.css"),
    include_str!("../assets/css/people.css"),
    include_str!("../assets/css/fun.css"),
    include_str!("../assets/css/notebook.css"),
    include_str!("../assets/css/recording.css"),
    include_str!("../assets/css/print.css"),
    include_str!("../assets/css/calm.css"),
);

#[component]
fn App() -> Element {
    use_hook(platform::prepare_voice);
    use_hook(platform::prepare_sounds);
    use_hook(platform::steady_the_page);
    let saved = use_resource(platform::load);
    use_hook(platform::keep_offline);
    rsx! {
        document::Link { rel: "icon", href: art::icon() }
        style { {STYLES} }
        style { {hand::grain_style()} }
        art::Drawings {}
        if let Some((offset_mins, players)) = &*saved.read() {
            Main { offset_mins: *offset_mins, start: players.clone() }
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
    /// Something turned up in the sitting that is over.
    Found(Surprise),
    /// Dressing Wiz up.
    Closet,
    Painting,
    /// Choosing a story.
    Shelf,
    Reading(&'static Story),
    /// The PIN, on the way to the grown-ups' page.
    Gate,
    GrownUps,
    /// Recording the app's voice.
    Voice,
    /// Checking the built-in voice, for a developer.
    Review,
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
fn Main(offset_mins: i32, start: Players) -> Element {
    let game = use_game(offset_mins, start);
    // Where a child starts: choosing a colour the first time, then the street.
    let child_start = move || match game.colour() {
        Some(_) => Screen::Street,
        None => Screen::Colours,
    };
    let mut screen = use_signal(|| {
        if game.is_set_up() {
            child_start()
        } else {
            Screen::Setup(setup::EVERYTHING)
        }
    });
    // Wiz has it on wherever he is, except in stories.
    let outfit = use_memo(move || game.progress(|p| p.outfit));
    use_context_provider(|| outfit);
    // Breaks and days end while the app stays open, so the street looks again.
    let mut looks = use_signal(|| 0_u32);
    use_future(move || async move {
        loop {
            platform::wait(10_000).await;
            looks += 1;
        }
    });
    let availability = use_memo(move || {
        looks();
        game.availability()
    });
    let time = use_memo(move || {
        looks();
        game.time_of_day()
    });

    // Leaving a screen stops what it was saying. Where something should go on being said,
    // such as goodbye, say it after this.
    let mut go = move |to: Screen| {
        platform::hush();
        screen.set(to);
    };
    let mut rest = move || {
        go(Screen::Street);
        platform::say_goodbye(game.availability() == Availability::DoneForToday);
    };
    // A sitting is over. What has turned up is seen before going home.
    let mut finish = move || match game.discover() {
        Some(surprise) => go(Screen::Found(surprise)),
        None => rest(),
    };
    let set_up = move |new: Family| {
        go(if game.set_up(new) {
            child_start()
        } else {
            Screen::GrownUps
        });
    };
    let view = match screen() {
        Screen::Setup(steps) => rsx! {
            setup::Setup {
                steps,
                start: game.family(),
                ondone: set_up,
                oncancel: game.is_set_up().then(|| EventHandler::new(move |()| go(Screen::GrownUps))),
            }
        },
        Screen::NewChild => rsx! {
            setup::Setup {
                steps: setup::CHILD,
                start: {
                    let mut more = game.family();
                    more.add_child();
                    more
                },
                ondone: set_up,
                oncancel: move |()| go(Screen::GrownUps),
            }
        },
        Screen::Gate => rsx! {
            setup::pin::Gate {
                family: game.family(),
                seed: game.clock().unix_secs.unsigned_abs(),
                onopen: move |()| go(Screen::GrownUps),
                onforgot: move |()| go(Screen::Setup(setup::PIN)),
                onhome: move |()| go(Screen::Street),
            }
        },
        Screen::Colours => rsx! {
            colours::Colours {
                chosen: game.colour(),
                onpick: move |hex| game.paint(hex),
                ondone: move |()| go(Screen::Street),
                dresses: game.progress(|p| !p.wardrobe().is_empty()),
                ondress: move |()| go(Screen::Closet),
                onpaint: move |()| go(Screen::Painting),
                // Somebody who already has a colour can play instead of one who has not.
                onleave: game.someone_ready().map(|child| EventHandler::new(move |()| {
                    game.play_as(child);
                    go(Screen::Street);
                })),
            }
        },
        Screen::Street => rsx! {
            street::Street {
                game,
                availability: availability(),
                time: time(),
                onplayas: move |child| {
                    game.play_as(child);
                    go(child_start());
                },
                onstories: move |()| go(Screen::Shelf),
                onstart: move |()| go(Screen::Playing(game.next_exercise())),
                oncolours: move |()| go(Screen::Colours),
                ongrownups: move |()| go(Screen::Gate),
            }
        },
        Screen::Found(surprise) => rsx! {
            found::Found { surprise, family: game.family(), ondone: move |()| rest() }
        },
        Screen::Closet => rsx! {
            closet::Closet { game, onhome: move |()| go(Screen::Street) }
        },
        Screen::Painting => rsx! {
            painting::Painting { onhome: move |()| go(Screen::Street) }
        },
        Screen::Shelf => rsx! {
            reader::Shelf {
                stories: game.stories(),
                onopen: move |story| go(Screen::Reading(story)),
                onhome: move |()| go(Screen::Street),
            }
        },
        Screen::Reading(story) => rsx! {
            reader::Reader {
                story,
                ondone: move |()| {
                    game.change(|p| p.finish_story(game.clock()));
                    finish();
                },
                onhome: move |()| go(Screen::Street),
            }
        },
        Screen::Playing(exercise) => rsx! {
            // A list of one, so that the key resets the exercise's state each time.
            for exercise in [exercise] {
                div {
                    key: "{game.progress(Progress::answers)}",
                    height: "100%",
                    // For the browser test in `e2e`.
                    "data-kind": "{exercise.skill.kind:?}",
                    "data-target": "{exercise.skill.target}",
                    exercise::Play {
                        exercise: exercise.clone(),
                        turn: game.progress(Progress::answers),
                        done: match game.availability() {
                            Availability::Ready { done } => done,
                            _ => 0,
                        },
                        calm: game.progress(|p| p.calm),
                        family: game.family(),
                        onanswer: move |(exercise, outcome)| {
                            if game.answer(&exercise, outcome) {
                                finish();
                            } else {
                                go(Screen::Playing(game.next_exercise()));
                            }
                        },
                        onhome: move |()| go(Screen::Street),
                    }
                }
            }
        },
        Screen::GrownUps => rsx! {
            grown_ups::GrownUps {
                game,
                onhome: move |()| go(child_start()),
                onchange: move |steps| go(Screen::Setup(steps)),
                onrecord: move |()| go(Screen::Voice),
                onreview: move |()| go(Screen::Review),
                onadd: move |()| go(Screen::NewChild),
            }
        },
        Screen::Voice => rsx! {
            recording::Recorder { onback: move |()| go(Screen::GrownUps) }
        },
        Screen::Review => rsx! {
            review::Review { onback: move |()| go(Screen::GrownUps) }
        },
    };
    let adults = matches!(
        screen(),
        Screen::Setup(_)
            | Screen::NewChild
            | Screen::Gate
            | Screen::GrownUps
            | Screen::Voice
            | Screen::Review
    );
    let favourite = game
        .colour()
        .or_else(|| adults.then(|| NO_FAVOURITE_YET.to_owned()));
    let calm = !adults && game.progress(|p| p.calm);
    rsx! {
        // `cover` lets the page draw behind a phone's camera; see --cut-top in base.css.
        // Zooming is off because a child who zooms in by accident cannot get back out.
        document::Meta {
            name: "viewport",
            content: "width=device-width, initial-scale=1, maximum-scale=1, user-scalable=no, viewport-fit=cover",
        }
        div { class: if calm { "app calm" } else { "app" }, style: colours(favourite.as_deref()),
            hand::Inks {}
            notebook::Wax {}
            {view}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_two_movements_share_a_name() {
        let mut names: Vec<&str> = STYLES
            .split("@keyframes ")
            .skip(1)
            .filter_map(|s| s.split_whitespace().next())
            .collect();
        let all = names.len();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), all, "the last of the two would win");
    }
}
