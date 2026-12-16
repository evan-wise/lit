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
    words,
};

use crate::{letter_shape::LetterShape, platform::say};

/// What to say when asking.
fn prompt(skill: &Skill) -> Vec<String> {
    let t = &skill.target;
    let clips: &[&str] = match skill.kind {
        Kind::FindLetter => &["say_find", &format!("name_{t}")],
        Kind::NameLetter => &["say_name_it"],
        Kind::DrawLetter => &["say_draw", &format!("name_{t}")],
        Kind::FindSound => &["say_find_sound", &format!("sound_{t}")],
        Kind::SaySound => &["say_say_sound"],
        Kind::FirstSound => &["say_starts_with", &format!("sound_{t}")],
        Kind::BlendWord => &["say_blend", &format!("slow_{t}")],
        Kind::ReadWord => &["say_read"],
        Kind::SpellWord => &["say_spell", &format!("word_{t}")],
    };
    clips.iter().map(|&c| c.to_owned()).collect()
}

/// What to say once the answer is known, right or wrong.
fn answer(skill: &Skill) -> Vec<String> {
    let t = &skill.target;
    match skill.kind {
        Kind::FindLetter | Kind::NameLetter | Kind::DrawLetter => vec![format!("name_{t}")],
        Kind::FindSound | Kind::SaySound => vec![format!("sound_{t}")],
        Kind::FirstSound => vec![format!("sound_{t}"), format!("word_{}", keyword(skill))],
        Kind::BlendWord | Kind::ReadWord | Kind::SpellWord => {
            vec![format!("slow_{t}"), format!("word_{t}")]
        }
    }
}

fn keyword(skill: &Skill) -> &'static str {
    letters::find(skill.letter()).map_or("", |l| l.keyword)
}

/// The picture for a letter's keyword or for a word.
fn picture(target: &str) -> &'static str {
    match target.chars().next() {
        Some(ch) if target.len() == 1 => letters::find(ch).map_or("", |l| l.picture),
        _ => words::find(target).map_or("", |w| w.picture),
    }
}

#[component]
pub fn Play(exercise: Exercise, onanswer: EventHandler<(Exercise, Outcome)>) -> Element {
    let mut introducing = use_signal(|| exercise.introduce);
    let mut result = use_signal(|| None::<Outcome>);
    let skill = exercise.skill.clone();

    let ask = use_callback({
        let skill = skill.clone();
        move |()| say(prompt(&skill))
    });
    use_hook(|| {
        if !introducing() {
            ask(());
        }
    });

    if introducing() {
        return rsx! {
            Introduce {
                skill,
                onready: move |()| {
                    introducing.set(false);
                    ask(());
                },
            }
        };
    }

    if let Some(outcome) = result() {
        return rsx! {
            Feedback { skill, outcome, onnext: move |()| onanswer((exercise.clone(), outcome)) }
        };
    }

    let done = {
        let skill = skill.clone();
        move |outcome: Outcome| {
            let opening = match outcome {
                Outcome::Unaided => "say_great",
                Outcome::Helped => "say_yes",
                Outcome::Missed => "say_look",
            };
            say([opening.to_owned()].into_iter().chain(answer(&skill)));
            result.set(Some(outcome));
        }
    };
    let choices = exercise.choices.clone();
    rsx! {
        p {
            button { aria_label: "Hear it again", font_size: "2rem", onclick: move |_| ask(()), "🔊" }
        }
        match skill.kind {
            Kind::FindLetter
            | Kind::FindSound
            | Kind::FirstSound
            | Kind::BlendWord
            | Kind::ReadWord => rsx! {
                choose::Choose { skill, choices, ondone: done }
            },
            Kind::NameLetter | Kind::SaySound => rsx! {
                speak::Speak { skill, ondone: done }
            },
            Kind::DrawLetter => rsx! {
                draw::Draw { skill, ondone: done }
            },
            Kind::SpellWord => rsx! {
                spell::Spell { skill, tiles: choices, ondone: done }
            },
        }
    }
}

/// Shows a new letter with its name, sound and picture before any question.
#[component]
fn Introduce(skill: Skill, onready: EventHandler<()>) -> Element {
    let (t, word) = (skill.target.clone(), keyword(&skill));
    let teach = use_callback(move |()| {
        say([
            "say_this_is".to_owned(),
            format!("name_{t}"),
            "say_it_says".to_owned(),
            format!("sound_{t}"),
            format!("word_{word}"),
        ]);
    });
    use_hook(|| teach(()));
    rsx! {
        p {
            button { aria_label: "Hear it again", font_size: "2rem", onclick: move |_| teach(()), "🔊" }
        }
        LetterShape { text: skill.target.clone(), height: 240 }
        span { font_size: "8rem", {picture(&skill.target)} }
        p {
            button { aria_label: "Next", font_size: "3rem", onclick: move |_| onready(()), "➡️" }
        }
    }
}

#[component]
fn Feedback(skill: Skill, outcome: Outcome, onnext: EventHandler<()>) -> Element {
    let again = skill.clone();
    rsx! {
        p { font_size: "3rem", if outcome == Outcome::Missed { "👀" } else { "🎉" } }
        LetterShape { text: skill.target.clone(), height: 200 }
        span { font_size: "6rem", {picture(&skill.target)} }
        p {
            button {
                aria_label: "Hear it again",
                font_size: "2rem",
                onclick: move |_| say(answer(&again)),
                "🔊"
            }
            button { aria_label: "Next", font_size: "3rem", onclick: move |_| onnext(()), "➡️" }
        }
    }
}
