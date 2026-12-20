//! Recording the app's voice: a grown-up reads each clip, and Wiz uses theirs from
//! then on. Made for a thumb: record, stop and keep are one button in one place.

use std::collections::HashSet;

use dioxus::prelude::*;
use lit_core::voice::{Clip, clips, next_missing};

use crate::{
    art::Icon,
    grown_ups::Volume,
    letter_shape::Lettering,
    platform::{self, Take, say},
};

/// The book about the voice on the grown-ups' page.
#[component]
pub fn About(onrecord: EventHandler<()>) -> Element {
    let mut mine = use_resource(platform::recorded);
    let mut removing = use_signal(|| false);
    let done = mine.read().as_ref().map_or(0, HashSet::len);
    let all = use_hook(|| clips().len());
    rsx! {
        p {
            "Wiz has a built-in voice, but he can use yours instead. Record as many clips as you "
            "like, in any order, and stop whenever you like. He uses his own for the rest."
        }
        if done > 0 {
            Track { done, all }
        }
        div { class: "choices",
            button { onclick: move |_| onrecord(()),
                if done > 0 { "Go on recording your voice" } else { "Record your voice" }
            }
            if removing() {
                button {
                    onclick: move |_| async move {
                        platform::forget_recording(None).await;
                        removing.set(false);
                        mine.restart();
                    },
                    "Yes, delete all {done} recordings"
                }
                button { onclick: move |_| removing.set(false), "No, keep them" }
            } else if done > 0 {
                button { onclick: move |_| removing.set(true), "Go back to the built-in voice" }
            }
        }
        p { "Recordings stay on this device. They are never sent anywhere, so deleting the app deletes them too." }
    }
}

#[component]
fn Track(done: usize, all: usize) -> Element {
    rsx! {
        div { class: "meter",
            div { class: "track", "aria-hidden": "true",
                span { width: "{done * 100 / all.max(1)}%" }
            }
            p { "{done} of {all} recorded" }
        }
    }
}

/// Where one recording has got to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    Ready,
    /// Waiting for the microphone, or for a recording to be dealt with.
    Busy,
    Recording,
    /// Recorded, and waiting to be kept or done again.
    Taken,
}

#[component]
pub fn Recorder(onback: EventHandler<()>) -> Element {
    let mine = use_resource(platform::recorded);
    use_drop(platform::close_microphone);
    let clips = use_hook(clips);
    match &*mine.read() {
        Some(mine) => rsx! {
            Recording { clips, start: mine.clone(), onback }
        },
        None => rsx! {
            div { class: "adult" }
        },
    }
}

#[component]
fn Recording(clips: Vec<Clip>, start: HashSet<String>, onback: EventHandler<()>) -> Element {
    let clips = use_signal(|| clips);
    let mut mine = use_signal(|| start);
    let missing_after = move |at: usize| {
        let mine = mine.read();
        next_missing(&clips.read(), at, |name| mine.contains(name))
    };
    let last = clips.read().len() - 1;
    let mut at = use_signal(|| missing_after(last).unwrap_or(0));
    let mut stage = use_signal(|| Stage::Ready);
    let mut note = use_signal(|| None::<&str>);
    let mut choosing = use_signal(|| false);

    let mut go = move |to: usize| {
        if matches!(stage(), Stage::Ready | Stage::Taken) {
            platform::drop_take();
            stage.set(Stage::Ready);
            note.set(None);
            choosing.set(false);
            at.set(to);
        }
    };
    let record = move || async move {
        stage.set(Stage::Busy);
        note.set(None);
        if platform::record().await {
            stage.set(Stage::Recording);
        } else {
            stage.set(Stage::Ready);
            note.set(Some(
                "The microphone is blocked. Allow it for Lit in your browser or device settings.",
            ));
        }
    };
    let press = move || async move {
        match stage() {
            Stage::Busy => {}
            Stage::Ready => record().await,
            Stage::Recording => {
                stage.set(Stage::Busy);
                let take = platform::stop_recording().await;
                note.set(Some(match take {
                    Take::Good => "Sounds good? Keep it, or try again.",
                    Take::Quiet => "That was very quiet. Try again, closer to the microphone.",
                    Take::TooLoud => "That was too loud and may crackle. Try again, further away.",
                    Take::Nothing => "Nothing was heard. Try again, closer to the microphone.",
                }));
                stage.set(if take == Take::Nothing {
                    Stage::Ready
                } else {
                    Stage::Taken
                });
            }
            Stage::Taken => {
                stage.set(Stage::Busy);
                let name = clips.read()[at()].name.clone();
                if !platform::keep_take(&name).await {
                    stage.set(Stage::Taken);
                    note.set(Some(
                        "That could not be saved. This device may be out of space.",
                    ));
                    return;
                }
                mine.write().insert(name);
                stage.set(Stage::Ready);
                match missing_after(at()) {
                    Some(next) => go(next),
                    None => note.set(Some(
                        "That was the last one. Wiz now speaks with your voice!",
                    )),
                }
            }
        }
    };

    if choosing() {
        return rsx! {
            Contents {
                clips: clips(),
                mine: mine(),
                at: at(),
                onchoose: go,
                onback: move |()| choosing.set(false),
            }
        };
    }

    let clip = clips.read()[at()].clone();
    let own = mine.read().contains(&clip.name);
    let busy = !matches!(stage(), Stage::Ready | Stage::Taken);
    let (class, icon, label) = match stage() {
        Stage::Ready | Stage::Busy => ("block p3 main-way", "mic", "Record"),
        Stage::Recording => ("block p0 main-way", "stop", "Stop"),
        Stage::Taken => ("block p2 main-way", "tick", "Keep"),
    };
    rsx! {
        div {
            class: "adult recorder",
            onkeydown: move |e| match e.key() {
                Key::ArrowLeft if at() > 0 => go(at() - 1),
                Key::ArrowRight if at() < last => go(at() + 1),
                _ => {}
            },
            div { class: "script",
                header {
                    button { class: "home", aria_label: "Back to the grown-ups' page", onclick: move |_| onback(()),
                        Icon { name: "home" }
                    }
                    Track { done: mine.read().len(), all: last + 1 }
                    button { class: "plain", disabled: busy, onclick: move |_| choosing.set(true), "All clips" }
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
                p { role: "status",
                    if let Some(note) = note() {
                        strong { "{note}" }
                    } else if own && stage() == Stage::Ready {
                        "Wiz uses your voice for this. "
                        button {
                            class: "plain",
                            onclick: {
                                let name = clip.name.clone();
                                move |_| {
                                    let name = name.clone();
                                    async move {
                                        if platform::forget_recording(Some(&name)).await {
                                            mine.write().remove(&name);
                                        }
                                    }
                                }
                            },
                            "Use the built-in voice"
                        }
                    }
                }
            }
            div { class: "controls",
                button { class: "block white", disabled: busy || at() == 0, onclick: move |_| go(at() - 1),
                    Icon { name: "back" }
                    "Back"
                }
                button {
                    class: "block white",
                    disabled: busy,
                    onclick: {
                        let name = clip.name.clone();
                        move |_| if stage() == Stage::Taken { platform::hear_take() } else { say([&name]) }
                    },
                    Icon { name: "ear" }
                    "Hear it"
                }
                button { class: "block white", disabled: busy || at() == last, onclick: move |_| go(at() + 1),
                    "Skip"
                    Icon { name: "go" }
                }
                if stage() == Stage::Taken {
                    button { class: "block p1 again", onclick: move |_| record(), Icon { name: "later" } "Again" }
                }
                // Always the same button, so that it keeps the keyboard's attention.
                button {
                    key: "press",
                    class,
                    "aria-disabled": stage() == Stage::Busy,
                    onclick: move |_| press(),
                    onmounted: move |e| async move {
                        let _ = e.set_focus(true).await;
                    },
                    if stage() == Stage::Recording {
                        span { class: "level" }
                    }
                    Icon { name: icon }
                    span { "{label}" }
                }
            }
        }
    }
}

/// Every clip, to jump straight to one.
#[component]
fn Contents(
    clips: Vec<Clip>,
    mine: HashSet<String>,
    at: usize,
    onchoose: EventHandler<usize>,
    onback: EventHandler<()>,
) -> Element {
    let here = clips[at].group;
    let mut groups: Vec<(&'static str, Vec<(usize, Clip)>)> = Vec::new();
    for (i, clip) in clips.into_iter().enumerate() {
        match groups.last_mut() {
            Some((group, of)) if *group == clip.group => of.push((i, clip)),
            _ => groups.push((clip.group, vec![(i, clip)])),
        }
    }
    rsx! {
        div { class: "adult office contents",
            header {
                button { class: "home", aria_label: "Back to recording", onclick: move |_| onback(()), Icon { name: "back" } }
            }
            for (n , (group , of)) in groups.into_iter().enumerate() {
                Volume { title: group, paint: ["p0", "p1", "p2", "p3"][n % 4], open: group == here,
                    p { "{of.iter().filter(|(_, c)| mine.contains(&c.name)).count()} of {of.len()} recorded" }
                    div { class: "clips",
                        for (i , clip) in of {
                            button {
                                "aria-current": i == at,
                                onclick: move |_| onchoose(i),
                                "{clip.text}"
                                if mine.contains(&clip.name) {
                                    span { role: "img", aria_label: "recorded", Icon { name: "tick" } }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
