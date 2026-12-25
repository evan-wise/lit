use dioxus::prelude::*;
use lit_core::{
    schedule::{Outcome, Tries},
    skill::{Kind, Skill},
    voice::{self, Line},
};

use crate::{
    art::{Icon, Sign},
    letter_shape::LetterShape,
    platform::{Sound, play, say},
};

/// Say the letter's name or sound, or read the word, out loud to a grown-up.
#[component]
pub fn Speak(skill: Skill, ondone: EventHandler<Outcome>) -> Element {
    let mut tries = use_signal(Tries::default);
    // A word is only sounded out, which leaves putting it together to the child.
    let (question, hint, clips) = if skill.kind == Kind::SayWord {
        let sounds = vec![Line::Slow(skill.target.clone())];
        ("did they read it?", "Hear the sounds", sounds)
    } else {
        ("did they say it?", "Hear the answer", voice::answer(&skill))
    };
    rsx! {
        div { class: "block p0", flex: "1", LetterShape { text: skill.target.clone(), bold: true } }
        p { class: "note", "Grown-up: {question}" }
        div { class: "bar",
            button {
                class: "block p3",
                aria_label: hint,
                onclick: move |_| {
                    tries.write().help();
                    say(clips.clone());
                },
                Icon { sign: Sign::Ear }
            }
            button { class: "block p1", "data-wiggle": "no", aria_label: "Not yet", onclick: move |_| ondone(Outcome::Missed), Icon { sign: Sign::Later } }
            button { class: "block p2", "data-wiggle": "no", aria_label: "Yes", onclick: move |_| {
                play(Sound::Right);
                ondone(tries().right());
            }, Icon { sign: Sign::Tick } }
        }
    }
}
