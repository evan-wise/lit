//! Checking the built-in voice, for whoever makes Lit: hear each clip, and say what is
//! wrong with it. `npm run notes` in `scripts/voice` fetches the answers.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use dioxus::prelude::*;
use lit_core::clips::{Clip, clips, next_missing};
use serde::{Deserialize, Serialize};

use crate::{
    art::{Icon, Sign, Track},
    letter_shape::Lettering,
    platform,
    recording::Contents,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Fault {
    WrongSound,
    ExtraSound,
    CutOff,
    TooShort,
    TooLong,
    TooQuiet,
    Unnatural,
}

impl Fault {
    const ALL: [Self; 7] = [
        Self::WrongSound,
        Self::ExtraSound,
        Self::CutOff,
        Self::TooShort,
        Self::TooLong,
        Self::TooQuiet,
        Self::Unnatural,
    ];

    fn text(self) -> &'static str {
        match self {
            Self::WrongSound => "Wrong sound",
            Self::ExtraSound => "Extra sound",
            Self::CutOff => "Cut off",
            Self::TooShort => "Too short",
            Self::TooLong => "Too long",
            Self::TooQuiet => "Too quiet",
            Self::Unnatural => "Unnatural",
        }
    }
}

/// What was said about one clip. With no faults and no words, it is good.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Note {
    #[serde(default)]
    faults: BTreeSet<Fault>,
    #[serde(default)]
    words: String,
    /// The mark of the sound that was heard. A clip made again needs checking again.
    #[serde(default)]
    mark: String,
}

impl Note {
    fn good(&self) -> bool {
        self.faults.is_empty() && self.words.trim().is_empty()
    }
}

/// By the name of the clip.
pub type Notes = BTreeMap<String, Note>;

/// The clips with something wrong, a line each.
fn problems(notes: &Notes) -> String {
    let line = |(name, note): (&String, &Note)| {
        let faults: Vec<_> = note.faults.iter().map(|f| f.text().to_owned()).collect();
        let words = Some(note.words.trim().to_owned()).filter(|w| !w.is_empty());
        let all: Vec<_> = faults.into_iter().chain(words).collect();
        format!("{name}: {}", all.join(", "))
    };
    let wrong = notes.iter().filter(|(_, note)| !note.good());
    wrong.map(line).collect::<Vec<_>>().join("\n")
}

/// Every clip, starting with those that teach the most and can go most wrong.
fn in_order() -> Vec<Clip> {
    let mut all = clips();
    all.sort_by_key(|c| match c.group {
        "Letter sounds" => 0,
        "Stretched words" | "Stretched story words" => 1,
        "Letter names" => 2,
        _ => 3,
    });
    all
}

#[component]
pub fn Review(onback: EventHandler<()>) -> Element {
    let start = use_resource(|| async {
        let marks = platform::clip_marks().await;
        let mut notes = platform::voice_notes().await;
        // If the clips cannot be read, keep every note.
        if !marks.is_empty() {
            notes.retain(|name, note| marks.get(name) == Some(&note.mark));
        }
        (marks, notes)
    });
    match &*start.read() {
        Some((marks, notes)) => rsx! {
            Checking { marks: marks.clone(), start: notes.clone(), onback }
        },
        None => rsx! {
            div { class: "adult" }
        },
    }
}

#[component]
fn Checking(marks: HashMap<String, String>, start: Notes, onback: EventHandler<()>) -> Element {
    let clips = use_signal(in_order);
    let mut notes = use_signal(|| start);
    let checked = use_memo(move || notes.read().keys().cloned().collect::<HashSet<_>>());
    let unchecked_after = move |at: usize| {
        let notes = notes.read();
        next_missing(&clips.read(), at, |name| notes.contains_key(name))
    };
    let last = clips.read().len() - 1;
    let mut at = use_signal(|| unchecked_after(last).unwrap_or(0));
    // What is being said about this clip, before it is saved.
    let noted = move |at: usize| {
        let name = &clips.read()[at].name;
        notes.read().get(name).cloned().unwrap_or_default()
    };
    let mut note = use_signal(|| noted(at()));
    let mut told = use_signal(|| None::<&str>);
    let mut choosing = use_signal(|| false);

    let hear = move || platform::play_built_in(&clips.read()[at()].name);
    let mut go = move |to: usize| {
        choosing.set(false);
        told.set(None);
        at.set(to);
        note.set(noted(to));
        hear();
    };
    use_hook(hear);

    if choosing() {
        return rsx! {
            Contents {
                clips,
                mine: checked,
                what: "checked",
                leave: "Back to checking",
                at: at(),
                onchoose: go,
                onback: move |()| choosing.set(false),
            }
        };
    }

    let clip = clips.read()[at()].clone();
    let wrong = notes.read().values().filter(|n| !n.good()).count();
    let good = note.read().good();
    let save = move |_| {
        let name = clips.read()[at()].name.clone();
        let mark = marks.get(&name).cloned().unwrap_or_default();
        notes.write().insert(name, Note { mark, ..note() });
        platform::save_voice_notes(&notes.read());
        match unchecked_after(at()) {
            Some(next) => go(next),
            None => told.set(Some("Every clip is checked. Thank you!")),
        }
    };
    rsx! {
        div { class: "adult recorder",
            div { class: "script",
                header {
                    div { class: "meter", Track { done: notes.read().len(), all: last + 1, what: "checked" } }
                    button { class: "plain", onclick: move |_| choosing.set(true), "All clips" }
                    button { class: "home", aria_label: "Back to the grown-ups' page", onclick: move |_| onback(()),
                        Icon { sign: Sign::Home }
                    }
                }
                h1 {
                    class: match clip.text.len() {
                        ..=3 => "words short",
                        4..=12 => "words",
                        _ => "words long",
                    },
                    Lettering { text: clip.text.clone() }
                }
                p { strong { "{clip.group}. " } "{clip.hint}" }
                div { class: "faults", role: "group", aria_label: "What is wrong",
                    for fault in Fault::ALL {
                        button {
                            key: "{fault:?}",
                            aria_pressed: note.read().faults.contains(&fault),
                            onclick: move |_| {
                                let faults = &mut note.write().faults;
                                if !faults.remove(&fault) {
                                    faults.insert(fault);
                                }
                            },
                            {fault.text()}
                        }
                    }
                    input {
                        aria_label: "Anything else",
                        placeholder: "Anything else, such as “sounds like v”",
                        value: "{note.read().words}",
                        oninput: move |e| note.write().words = e.value(),
                    }
                }
                p { role: "status",
                    if let Some(told) = told() {
                        strong { "{told} " }
                    }
                    if wrong > 0 {
                        button {
                            class: "plain",
                            onclick: move |_| async move {
                                let copied = platform::copy(&problems(&notes.read())).await;
                                told.set(Some(if copied { "Copied." } else { "This device would not copy them." }));
                            },
                            "Copy the {wrong} with problems"
                        }
                    }
                }
            }
            div { class: "controls",
                button { class: "block white", disabled: at() == 0, onclick: move |_| go(at() - 1),
                    Icon { sign: Sign::Back }
                    "Back"
                }
                button { class: "block white", onclick: move |_| hear(),
                    Icon { sign: Sign::Ear }
                    "Hear it"
                }
                button { class: "block white", disabled: at() == last, onclick: move |_| go(at() + 1),
                    "Skip"
                    Icon { sign: Sign::Go }
                }
                button { class: if good { "block p2 main-way" } else { "block p0 main-way" }, onclick: save,
                    Icon { sign: if good { Sign::Tick } else { Sign::Go } }
                    span { if good { "Sounds good" } else { "Save problem" } }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_clips_with_something_wrong_are_listed() {
        let note = |faults: &[Fault], words: &str| Note {
            faults: faults.iter().copied().collect(),
            words: words.to_owned(),
            mark: String::new(),
        };
        let notes = Notes::from([
            (
                "sound_f".into(),
                note(&[Fault::TooShort, Fault::WrongSound], " like v "),
            ),
            ("sound_m".into(), note(&[], " ")),
            ("word_cat".into(), note(&[], "bored")),
        ]);
        let expected = "sound_f: Wrong sound, Too short, like v\nword_cat: bored";
        assert_eq!(problems(&notes), expected);
    }

    #[test]
    fn letter_sounds_are_checked_first_and_nothing_is_left_out() {
        let order = in_order();
        assert_eq!(order[0].group, "Letter sounds");
        assert_eq!(order.len(), clips().len());
    }
}
