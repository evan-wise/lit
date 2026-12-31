//! Recording the app's voice: a grown-up reads each clip, and Wiz uses theirs from
//! then on. Made for a thumb: record, stop and keep are one button in one place.

use std::collections::HashSet;

use dioxus::prelude::*;
use lit_core::clips::{Clip, clips, next_missing};

use crate::{
    art::{Icon, Sign, Track},
    grown_ups::Sure,
    letter_shape::Lettering,
    notebook::{Notebook, Page},
    platform::{self, Take},
};

/// The book about the voice on the grown-ups' page.
#[component]
pub fn About(onrecord: EventHandler<()>, onreview: EventHandler<()>) -> Element {
    let developer = use_resource(platform::for_developer);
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
            div { class: "meter", Track { done, all, what: "recorded" } }
        }
        div { class: "choices",
            button { onclick: move |_| onrecord(()),
                if done > 0 { "Go on recording your voice" } else { "Record your voice" }
            }
            if done > 0 {
                Sure {
                    what: "Go back to the built-in voice",
                    yes: "Yes, delete all {done} recordings",
                    no: "No, keep them",
                    asking: removing(),
                    onask: move |ask| removing.set(ask),
                    onyes: move |()| {
                        spawn(async move {
                            platform::forget_recording(None).await;
                            mine.restart();
                        });
                    },
                }
            }
        }
        if developer() == Some(true) {
            div { class: "choices",
                button { onclick: move |_| onreview(()), "Check the built-in voice" }
            }
        }
        p { "Recordings stay on this device. They are never sent anywhere, so deleting the app deletes them too." }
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
                clips,
                mine,
                at: at(),
                onchoose: go,
                onback: move |()| choosing.set(false),
            }
        };
    }

    let clip = clips.read()[at()].clone();
    let own = mine.read().contains(&clip.name);
    let busy = !matches!(stage(), Stage::Ready | Stage::Taken);
    let (class, sign, label) = match stage() {
        Stage::Ready | Stage::Busy => ("block p3 main-way", Sign::Mic, "Record"),
        Stage::Recording => ("block p0 main-way", Sign::Stop, "Stop"),
        Stage::Taken => ("block p2 main-way", Sign::Tick, "Keep"),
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
                    div { class: "meter", Track { done: mine.read().len(), all: last + 1, what: "recorded" } }
                    button { class: "plain", disabled: busy, onclick: move |_| choosing.set(true), "All clips" }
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
                    Icon { sign: Sign::Back }
                    "Back"
                }
                button {
                    class: "block white",
                    disabled: busy,
                    onclick: {
                        let name = clip.name.clone();
                        move |_| if stage() == Stage::Taken { platform::hear_take() } else { platform::play_clips(std::slice::from_ref(&name)) }
                    },
                    Icon { sign: Sign::Ear }
                    "Hear it"
                }
                button { class: "block white", disabled: busy || at() == last, onclick: move |_| go(at() + 1),
                    "Skip"
                    Icon { sign: Sign::Go }
                }
                if stage() == Stage::Taken {
                    button { class: "block p1 again", onclick: move |_| record(), Icon { sign: Sign::Later } "Again" }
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
                    Icon { sign }
                    span { "{label}" }
                }
            }
        }
    }
}

/// Every clip, to jump straight to one.
#[component]
pub fn Contents(
    clips: ReadSignal<Vec<Clip>>,
    /// Those that are done.
    mine: ReadSignal<HashSet<String>>,
    /// What has been done to them.
    #[props(default = "recorded")]
    what: &'static str,
    #[props(default = "Back to recording")] leave: &'static str,
    at: usize,
    onchoose: EventHandler<usize>,
    onback: EventHandler<()>,
) -> Element {
    let (clips, mine) = (clips.read(), mine.read());
    let here = clips[at].group;
    let numbered: Vec<(usize, &Clip)> = clips.iter().enumerate().collect();
    let groups = numbered.chunk_by(|(_, a), (_, b)| a.group == b.group);
    let groups: Vec<_> = groups.collect();
    let open = groups.iter().position(|of| of[0].1.group == here);
    let page = use_signal(|| open);
    let of = groups[page().unwrap_or_default()];
    rsx! {
        Notebook {
            title: "All clips",
            pages: groups
                .iter()
                .map(|of| Page {
                    title: of[0].1.group,
                    about: "",
                })
                .collect::<Vec<_>>(),
            at: page,
            sign: Sign::Back,
            leave,
            onleave: onback,
            p { "{of.iter().filter(|(_, c)| mine.contains(&c.name)).count()} of {of.len()} {what}" }
            div { class: "clips",
                for (i , clip) in of.iter().copied() {
                    button {
                        "aria-current": i == at,
                        onclick: move |_| onchoose(i),
                        "{clip.text}"
                        if mine.contains(&clip.name) {
                            span { role: "img", aria_label: what, Icon { sign: Sign::Tick } }
                        }
                    }
                }
            }
        }
    }
}
