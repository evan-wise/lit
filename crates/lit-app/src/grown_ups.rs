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
    platform, recording,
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

/// One book in the stack. Pressing its spine opens it and closes the others.
#[component]
pub fn Volume(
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
    onrecord: EventHandler<()>,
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
                p {
                    "Sometimes your child says a letter, a sound or a word out loud, and you say whether "
                    "they got it. Lit works best with you beside them."
                }
                div { class: "choices",
                    label {
                        input {
                            r#type: "checkbox",
                            checked: p.listener == Listener::Nobody,
                            onchange: move |e| {
                                let nobody = e.checked();
                                change(&|p| p.listener = if nobody { Listener::Nobody } else { Listener::GrownUp });
                            },
                        }
                        "Leave these questions out"
                    }
                }
            }
            Volume { title: "Wiz's voice", paint: "p3",
                recording::About { onrecord }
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
                    "Little and often works better than one long go. You can start one now, even once "
                    "the day's are used up."
                }
                div { class: "choices",
                    button { onclick: move |_| change(&|p| p.skip_break()), "Start a sitting now" }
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
