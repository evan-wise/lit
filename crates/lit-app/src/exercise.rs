//! The exercises. Each one ends by calling `onanswer` exactly once.

mod choose;
mod draw;
mod speak;
mod spell;

use dioxus::prelude::*;
use lit_core::{
    exercise::Exercise,
    letters,
    schedule::Outcome,
    skill::{Kind, Skill},
    voice::{self, Line, Prompt},
};

use crate::{
    art::{HomeButton, Icon, Mood, Picture, Scraps, Sign, movement},
    letter_shape::LetterShape,
    platform::{Sound, play, quiet, say, wait},
    strip::Strip,
};

/// The word that pictures this letter, team of letters or word.
fn pictured(target: &str) -> &str {
    letters::pictured_by(target).unwrap_or(target)
}

/// The picture that goes with a skill. Little words, such as "the", have none.
fn picture_of(skill: &Skill) -> Option<String> {
    (skill.kind != Kind::FindWord).then(|| pictured(&skill.target).to_owned())
}

/// How long to leave a child to think before asking again.
const LOST_MS: u32 = 14_000;

#[component]
pub fn Play(
    exercise: Exercise,
    /// Answers ever given, for a little variety.
    turn: u32,
    /// Answers given in this sitting. Wiz unfolds a little further with each.
    done: u8,
    calm: bool,
    onanswer: EventHandler<(Exercise, Outcome)>,
    onhome: EventHandler<()>,
) -> Element {
    let mut introducing = use_signal(|| exercise.introduce);
    let mut result = use_signal(|| None::<Outcome>);
    let mut mood = use_signal(|| Mood::Happy);
    let skill = exercise.skill.clone();

    let ask = use_callback({
        let skill = skill.clone();
        move |()| {
            if result().is_some() {
                say(voice::answer(&skill));
            } else if introducing() {
                say(voice::introduction(&skill));
            } else {
                say(voice::prompt(&skill));
            }
        }
    });
    use_hook(|| ask(()));
    // A child who has drifted off, or missed it, hears it again. Twice at most, and
    // not when a grown-up has asked for calm.
    use_future(move || async move {
        for _ in 0..2 {
            quiet(LOST_MS).await;
            if calm || result.peek().is_some() {
                break;
            }
            mood.set(Mood::Leaning);
            ask(());
            wait(2_500).await;
            if *mood.peek() == Mood::Leaning {
                mood.set(Mood::Happy);
            }
        }
    });

    let finish = use_callback({
        let skill = skill.clone();
        move |outcome: Outcome| {
            let opening = match outcome {
                Outcome::Unaided => Prompt::Great,
                Outcome::Helped => Prompt::Yes,
                Outcome::Missed => Prompt::Look,
            };
            say([opening.into()].into_iter().chain(voice::answer(&skill)));
            let cheer = matches!(outcome, Outcome::Unaided | Outcome::Helped);
            mood.set(if cheer { Mood::Joy } else { Mood::Happy });
            result.set(Some(outcome));
        }
    });
    let choices = exercise.choices.clone();
    let stage = if let Some(outcome) = result() {
        rsx! {
            Answer { skill, outcome, turn, onnext: move |()| onanswer((exercise.clone(), outcome)) }
        }
    } else if introducing() {
        rsx! {
            Introduce {
                skill,
                onready: move |()| {
                    introducing.set(false);
                    ask(());
                },
            }
        }
    } else {
        match skill.kind {
            Kind::FindLetter
            | Kind::FindWord
            | Kind::FindSound
            | Kind::FirstSound
            | Kind::BlendWord
            | Kind::ReadWord => rsx! {
                choose::Choose { skill, choices, ondone: finish }
            },
            Kind::NameLetter | Kind::SaySound | Kind::SayWord => rsx! {
                speak::Speak { skill, ondone: finish }
            },
            Kind::DrawLetter => rsx! {
                draw::Draw { skill, trace: exercise.trace, ondone: finish }
            },
            Kind::SpellWord => rsx! {
                spell::Spell { skill, tiles: choices, ondone: finish }
            },
        }
    };
    rsx! {
        div { class: "child desk",
            Strip { folds: 2 + done, mood: mood(), onhear: ask,
                HomeButton { class: "small", onpress: onhome }
            }
            div { class: "main", {stage} }
        }
    }
}

/// Shows something new, with its picture if it has one, before any question.
#[component]
fn Introduce(skill: Skill, onready: EventHandler<()>) -> Element {
    rsx! {
        div { class: "blocks",
            div { class: "block p0", LetterShape { text: skill.target.clone(), bold: true } }
            if let Some(word) = picture_of(&skill) {
                div { class: "block white", Picture { word, alive: true } }
            }
        }
        Onward { onpress: onready }
    }
}

#[component]
pub fn Onward(onpress: EventHandler<()>) -> Element {
    rsx! {
        div { class: "bar",
            button { class: "block p2", aria_label: "Next", onclick: move |_| {
                play(Sound::Tap);
                onpress(());
            }, Icon { sign: Sign::Go } }
        }
    }
}

/// The answer, filling the screen. A party if the child found it, calm if not.
#[component]
fn Answer(skill: Skill, outcome: Outcome, turn: u32, onnext: EventHandler<()>) -> Element {
    let picture = picture_of(&skill);
    let word = pictured(&skill.target).to_owned();
    let cheer = matches!(outcome, Outcome::Unaided | Outcome::Helped);
    let trick = format!("trick{}", turn % 4);
    let moves = movement(&word).map_or(trick, str::to_owned);
    rsx! {
        div { class: if cheer { "answer cheer" } else { "answer" },
            div { class: "half", LetterShape { text: skill.target.clone(), bold: cheer } }
            if let Some(picture) = picture {
                button {
                    class: "half",
                    aria_label: "{word}",
                    onclick: move |_| {
                        play(Sound::Hop);
                        say([Line::Word(word.clone())]);
                    },
                    Picture { word: picture, class: moves, alive: true }
                }
            }
            if outcome == Outcome::Unaided {
                Scraps {}
            }
        }
        Onward { onpress: onnext }
    }
}
