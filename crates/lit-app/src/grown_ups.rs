use dioxus::prelude::*;
use lit_core::{
    letters::LETTERS,
    progress::{Clock, Listener, Progress, SESSION_LENGTH, SESSIONS_PER_DAY},
    skill::Stage,
};

use crate::platform;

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

#[component]
pub fn GrownUps(
    progress: Signal<Progress>,
    colour: Signal<Option<String>>,
    clock: Clock,
) -> Element {
    let mut hearing = use_signal(|| None::<(bool, bool)>);
    let mut change = move |edit: &dyn Fn(&mut Progress)| {
        edit(&mut progress.write());
        platform::save(&progress.read());
    };
    let p = progress.read();
    let initial = p.initial.map(String::from).unwrap_or_default();

    rsx! {
        h2 { "Progress" }
        table {
            for stage in Stage::ALL {
                tr {
                    td { {title(stage)} }
                    td { "{p.mastered(stage).0} of {p.mastered(stage).1} going well" }
                    td {
                        button { onclick: move |_| change(&|p| p.start_at(stage, clock)), "Start here" }
                    }
                }
            }
        }
        p { "{p.history().len()} answers so far. Everything stays on this device." }

        h2 { "Settings" }
        p { "When a question is answered out loud:" }
        for (choice , text) in LISTENERS {
            label {
                input {
                    r#type: "radio",
                    name: "listener",
                    checked: p.listener == choice,
                    onchange: move |_| async move {
                        change(&|p| p.listener = choice);
                        hearing.set(None);
                        if choice == Listener::Wiz {
                            hearing.set(Some(platform::prepare_listening().await));
                        }
                    },
                }
                " {text}"
            }
        }
        p {
            "Wiz listens on this device only. Sound is never saved or sent, and no answer "
            "is ever marked wrong. He can't judge letter sounds, so those count as practice."
        }
        match hearing() {
            Some((false, _)) => rsx! {
                p { "The microphone is blocked. Allow it for Lit in your browser or device settings." }
            },
            Some((true, true)) => rsx! {
                p { "Ready. Wiz can recognise letter names." }
            },
            Some((true, false)) => rsx! {
                p {
                    "Ready. This device can't recognise words privately, so Wiz notices that your "
                    "child has spoken, then says the answer for them to compare."
                }
            },
            None => rsx! {},
        }
        p {
            label {
                "First letter of the child's name: "
                select {
                    onchange: move |e| change(&|p| p.initial = e.value().chars().next()),
                    option { value: "", selected: initial.is_empty(), "not set" }
                    for ch in LETTERS.iter().map(|l| l.ch.to_string()) {
                        option { value: "{ch}", selected: initial == ch, "{ch}" }
                    }
                }
            }
        }

        p {
            label {
                "A favourite color that isn't on the palette: "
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

        h2 { "For testing" }
        p { "{SESSIONS_PER_DAY} sittings of {SESSION_LENGTH} a day, at least an hour apart." }
        button { onclick: move |_| change(&|p| p.skip_break()), "Skip the break" }
        button { onclick: move |_| change(&|p| *p = Progress::default()), "Erase all progress" }
    }
}
