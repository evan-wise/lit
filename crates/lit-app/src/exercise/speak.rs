use dioxus::prelude::*;
use lit_core::{
    letters,
    progress::Listener,
    schedule::Outcome,
    skill::{Kind, Skill},
    words,
};

use super::answer;
use crate::{
    art::{Icon, Mood},
    letter_shape::LetterShape,
    platform::{self, Heard, say},
};

/// Say the letter's name or sound, or read the word, out loud. Either a grown-up judges, or Wiz
/// listens. Wiz can be sure of a right answer, but never says one was wrong.
#[component]
pub fn Speak(
    skill: Skill,
    listener: Listener,
    mood: Signal<Mood>,
    ondone: EventHandler<Outcome>,
) -> Element {
    let mut helped = use_signal(|| false);
    let mut listening = use_signal(|| false);
    let mut can_listen = use_signal(|| listener == Listener::Wiz);
    use_hook(|| {
        if listener == Listener::Wiz {
            platform::expect_speech();
        }
    });
    use_drop(platform::stop_listening);

    // No recogniser knows bare letter sounds, so those are never matched.
    let expected = match skill.kind {
        Kind::NameLetter => letters::heard_as(skill.letter()).to_vec(),
        Kind::SayWord => words::heard_as(&skill.target),
        _ => Vec::new(),
    };
    let expected: Vec<String> = expected.into_iter().map(str::to_owned).collect();
    let word = skill.kind == Kind::SayWord;
    // A word is only sounded out, which leaves putting it together to the child.
    let (hint, clips) = if word {
        ("Hear the sounds", vec![format!("slow_{}", skill.target)])
    } else {
        ("Hear the answer", answer(&skill))
    };
    let right = move || {
        ondone(if helped() {
            Outcome::Helped
        } else {
            Outcome::Unaided
        });
    };
    let listen = move |expected: Vec<String>| async move {
        if listening() {
            return;
        }
        listening.set(true);
        mood.set(Mood::Listening);
        // Sounding a word out leaves gaps, which are not the end of it.
        let heard = platform::listen(&expected, word).await;
        listening.set(false);
        mood.set(Mood::Happy);
        match heard {
            Heard::Right => right(),
            Heard::Voice => ondone(Outcome::Tried),
            Heard::Nothing => {}
            Heard::Unavailable => can_listen.set(false),
        }
    };

    rsx! {
        div { class: "block p0", flex: "1", LetterShape { text: skill.target.clone(), bold: true } }
        if !can_listen() {
            p { class: "note",
                if word { "Grown-up: did they read it?" } else { "Grown-up: did they say it?" }
            }
        }
        div { class: "bar",
            button {
                class: "block p3",
                aria_label: hint,
                disabled: listening(),
                onclick: move |_| {
                    helped.set(true);
                    say(clips.clone());
                },
                Icon { name: "ear" }
            }
            if can_listen() {
                button {
                    class: if listening() { "block p2 mic on" } else { "block p2 mic" },
                    aria_label: "Talk to Wiz",
                    onclick: move |_| listen(expected.clone()),
                    Icon { name: "mic" }
                }
            } else {
                button { class: "block p1", aria_label: "Not yet", onclick: move |_| ondone(Outcome::Missed), Icon { name: "later" } }
                button { class: "block p2", aria_label: "Yes", onclick: move |_| right(), Icon { name: "tick" } }
            }
        }
    }
}
