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
    voice,
};

use crate::{
    art::{HomeButton, Icon, Mood, Picture, Scraps},
    letter_shape::LetterShape,
    platform::say,
    strip::Strip,
};

/// The word that pictures this letter or word.
fn pictured(target: &str) -> String {
    let mut chars = target.chars();
    match (chars.next(), chars.next()) {
        (Some(ch), None) => letters::keyword(ch).to_owned(),
        _ => target.to_owned(),
    }
}

#[component]
pub fn Play(
    exercise: Exercise,
    /// Answers ever given, for a little variety.
    turn: u32,
    /// Answers given in this sitting. Wiz unfolds a little further with each.
    done: u8,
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

    let finish = use_callback({
        let skill = skill.clone();
        move |outcome: Outcome| {
            let opening = match outcome {
                Outcome::Unaided => "say_great",
                Outcome::Helped => "say_yes",
                Outcome::Missed => "say_look",
            };
            say([opening.to_owned()]
                .into_iter()
                .chain(voice::answer(&skill)));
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

/// Shows a new letter with its name, sound and picture before any question.
#[component]
fn Introduce(skill: Skill, onready: EventHandler<()>) -> Element {
    rsx! {
        div { class: "blocks",
            div { class: "block p0", LetterShape { text: skill.target.clone(), bold: true } }
            div { class: "block white", Picture { word: pictured(&skill.target) } }
        }
        Onward { onpress: onready }
    }
}

#[component]
pub fn Onward(onpress: EventHandler<()>) -> Element {
    rsx! {
        div { class: "bar",
            button { class: "block p2", aria_label: "Next", onclick: move |_| onpress(()), Icon { name: "go" } }
        }
    }
}

/// The answer, filling the screen. A party if the child found it, calm if not.
#[component]
fn Answer(skill: Skill, outcome: Outcome, turn: u32, onnext: EventHandler<()>) -> Element {
    let word = pictured(&skill.target);
    let mut pokes = use_signal(|| 0_u32);
    let cheer = matches!(outcome, Outcome::Unaided | Outcome::Helped);
    let movement = if pokes() > 0 {
        "poked".to_owned()
    } else {
        format!("trick{}", turn % 4)
    };
    rsx! {
        div { class: if cheer { "answer cheer" } else { "answer" },
            div { class: "half", LetterShape { text: skill.target.clone(), bold: cheer } }
            button {
                class: "half",
                aria_label: "{word}",
                onclick: {
                    let word = word.clone();
                    move |_| {
                        pokes += 1;
                        say([format!("word_{word}")]);
                    }
                },
                // A new key starts the movement again.
                for n in [pokes()] {
                    Picture { key: "{n}", word: word.clone(), class: movement.clone() }
                }
            }
            if outcome == Outcome::Unaided {
                Scraps {}
            }
        }
        Onward { onpress: onnext }
    }
}
