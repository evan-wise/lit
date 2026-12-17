//! The exercises. Each one ends by calling `onanswer` exactly once.

mod choose;
mod draw;
mod speak;
mod spell;

use dioxus::prelude::*;
use lit_core::{
    exercise::Exercise,
    letters,
    progress::Listener,
    schedule::Outcome,
    skill::{Kind, Skill},
};

use crate::{
    art::{Icon, Mood, Picture},
    letter_shape::LetterShape,
    platform::say,
    strip::Strip,
};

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
        Kind::SayWord => &["say_read_aloud"],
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
        Kind::BlendWord | Kind::ReadWord | Kind::SayWord | Kind::SpellWord => {
            vec![format!("slow_{t}"), format!("word_{t}")]
        }
    }
}

fn keyword(skill: &Skill) -> &'static str {
    letters::find(skill.letter()).map_or("", |l| l.keyword)
}

/// The word that pictures this letter or word.
fn pictured(target: &str) -> String {
    let mut chars = target.chars();
    match (chars.next(), chars.next()) {
        (Some(ch), None) => letters::find(ch).map_or("", |l| l.keyword).to_owned(),
        _ => target.to_owned(),
    }
}

#[component]
pub fn Play(
    exercise: Exercise,
    listener: Listener,
    /// Answers ever given, for a little variety.
    turn: usize,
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
                say(answer(&skill));
            } else if introducing() {
                say(introduction(&skill));
            } else {
                say(prompt(&skill));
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
                // Nobody knows whether it was right, so just say what it is.
                Outcome::Tried if skill.kind != Kind::NameLetter => "say_it_says",
                Outcome::Tried => "say_this_is",
            };
            say([opening.to_owned()].into_iter().chain(answer(&skill)));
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
                speak::Speak { skill, listener, mood, ondone: finish }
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
                button { class: "small", aria_label: "Home", onclick: move |_| onhome(()), Icon { name: "home" } }
            }
            div { class: "main", {stage} }
        }
    }
}

fn introduction(skill: &Skill) -> Vec<String> {
    let t = &skill.target;
    vec![
        "say_this_is".to_owned(),
        format!("name_{t}"),
        "say_it_says".to_owned(),
        format!("sound_{t}"),
        format!("word_{}", keyword(skill)),
    ]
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
fn Answer(skill: Skill, outcome: Outcome, turn: usize, onnext: EventHandler<()>) -> Element {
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
                for i in 0..16_u8 {
                    span {
                        class: "scrap p{i % 4}",
                        left: "{(f32::from(i) * 61.8) % 100.0}%",
                        animation_delay: "{f32::from(i % 7) * 0.11}s",
                    }
                }
            }
        }
        Onward { onpress: onnext }
    }
}
