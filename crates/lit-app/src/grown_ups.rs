//! The grown-ups' page: a stack of books lying flat, one for each subject.

use dioxus::prelude::*;
use lit_core::{
    family::Family,
    progress::{Clock, Listener, Progress, SESSION_LENGTH, SESSIONS_PER_DAY},
    skill::Stage,
    stories::STORIES,
};

use crate::{
    art::Icon,
    letter_shape::Lettering,
    people::{GrownUpPeople, Person},
    platform,
    setup::{self, Step},
};

fn title(stage: Stage) -> &'static str {
    match stage {
        Stage::Letters => "Letters",
        Stage::Sounds => "Letter sounds",
        Stage::Blending => "Blending sounds",
        Stage::Words => "Reading and spelling words",
    }
}

const LISTENERS: [(Listener, &str); 3] = [
    (Listener::GrownUp, "A grown-up is here to listen"),
    (Listener::Wiz, "Wiz listens, using the microphone"),
    (Listener::Nobody, "Leave these questions out"),
];

/// One book in the stack. Pressing its spine opens it and closes the others.
#[component]
fn Volume(
    title: &'static str,
    paint: &'static str,
    #[props(default)] open: bool,
    children: Element,
) -> Element {
    rsx! {
        details { class: "volume {paint}", "name": "volume", open,
            summary { Lettering { text: title } }
            div { class: "leafs", {children} }
        }
    }
}

#[component]
pub fn GrownUps(
    progress: Signal<Progress>,
    colour: Signal<Option<String>>,
    family: Family,
    clock: Clock,
    onhome: EventHandler<()>,
    /// Goes back to some of the setting-up steps.
    onchange: EventHandler<&'static [Step]>,
) -> Element {
    let mut change = move |edit: &dyn Fn(&mut Progress)| {
        edit(&mut progress.write());
        platform::save(&progress.read());
    };
    let mut erasing = use_signal(|| false);
    let p = progress.read();
    let name = family.name.clone();

    rsx! {
        div { class: "adult office",
            header {
                button { class: "home", aria_label: "Home", onclick: move |_| onhome(()), Icon { name: "home" } }
                GrownUpPeople { people: family.grown_ups().to_vec() }
                Person { look: family.child, child: true }
            }
            Volume { title: "Progress", paint: "p0", open: true,
                for stage in Stage::ALL {
                    Meter { title: title(stage), score: p.mastered(stage),
                        button { onclick: move |_| change(&|p| p.start_at(stage, clock)), "Start here" }
                    }
                }
                p {
                    "{p.history().len()} answers so far. If {name} already knows the earlier steps, "
                    "press “Start here” beside the right one."
                }
            }
            Volume { title: "Stories", paint: "p3",
                p {
                    "Each story opens once {name} knows its letter sounds and can read a few words. "
                    "An open book then appears on the street. A story takes the place of a sitting."
                }
                ul {
                    for story in &STORIES {
                        li {
                            strong { "{story.title}" }
                            if p.can_read(story) { ": open" } else { ": not yet" }
                        }
                    }
                }
                div { class: "choices",
                    label {
                        input {
                            r#type: "checkbox",
                            checked: p.all_stories,
                            onchange: move |e| change(&|p| p.all_stories = e.checked()),
                        }
                        "Open every story now"
                    }
                }
            }
            Volume { title: "Saying it aloud", paint: "p1",
                Listening { progress }
            }
            Volume { title: "Your family", paint: "p2",
                div { class: "choices",
                    button { onclick: move |_| onchange(setup::GROWN_UPS), "Change the grown-ups" }
                    button { onclick: move |_| onchange(setup::CHILD), "Change {name}'s name or picture" }
                    button { onclick: move |_| onchange(setup::PIN), "Change the PIN" }
                    label {
                        "A favorite color that isn't on the palette"
                        input {
                            r#type: "color",
                            value: colour().unwrap_or_default(),
                            onchange: move |e| {
                                platform::save_colour(&e.value());
                                colour.set(Some(e.value()));
                            },
                        }
                    }
                }
                p { "Names, pictures, the PIN and every answer stay on this device." }
            }
            Volume { title: "Time limits", paint: "p0",
                p {
                    "{SESSIONS_PER_DAY} sittings of {SESSION_LENGTH} questions a day, at least an hour apart. "
                    "Little and often works better than one long go."
                }
                div { class: "choices",
                    button { onclick: move |_| change(&|p| p.skip_break()), "Skip the break" }
                    if erasing() {
                        button {
                            onclick: move |_| {
                                change(&Progress::erase);
                                erasing.set(false);
                            },
                            "Yes, erase everything {name} has learned"
                        }
                        button { onclick: move |_| erasing.set(false), "No, keep it" }
                    } else {
                        button { onclick: move |_| erasing.set(true), "Erase all progress" }
                    }
                }
            }
        }
    }
}

/// How much of one stage is going well.
#[component]
fn Meter(title: &'static str, score: (usize, usize), children: Element) -> Element {
    let (done, all) = score;
    rsx! {
        div { class: "meter",
            h2 { "{title}" }
            div { class: "track", "aria-hidden": "true",
                span { width: "{done * 100 / all.max(1)}%" }
            }
            p { "{done} of {all} going well" }
            {children}
        }
    }
}

#[component]
fn Listening(progress: Signal<Progress>) -> Element {
    let mut hearing = use_signal(|| None::<(bool, bool)>);
    let listener = progress.read().listener;
    rsx! {
        p { "Some questions are answered out loud. Who is listening?" }
        div { class: "choices",
            for (choice , text) in LISTENERS {
                label {
                    input {
                        r#type: "radio",
                        name: "listener",
                        checked: listener == choice,
                        onchange: move |_| async move {
                            progress.write().listener = choice;
                            platform::save(&progress.read());
                            hearing.set(None);
                            if choice == Listener::Wiz {
                                hearing.set(Some(platform::prepare_listening().await));
                            }
                        },
                    }
                    "{text}"
                }
            }
        }
        if let Some((microphone, names)) = hearing() {
            p { role: "status",
                strong {
                    if !microphone {
                        "The microphone is blocked. Allow it for Lit in your browser or device settings."
                    } else if names {
                        "Ready. Wiz can recognize letter names."
                    } else {
                        "Ready. This device can't recognize words privately, so Wiz notices that your "
                        "child has spoken, then says the answer for them to compare."
                    }
                }
            }
        }
        p {
            "Wiz listens on this device only. Sound is never saved or sent, and no answer "
            "is ever marked wrong. He can't judge letter sounds, so those count as practice."
        }
    }
}
