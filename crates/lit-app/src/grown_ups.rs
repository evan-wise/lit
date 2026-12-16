use dioxus::prelude::*;
use lit_core::{
    letters::LETTERS,
    progress::{Clock, Progress, SESSION_LENGTH, SESSIONS_PER_DAY},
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

#[component]
pub fn GrownUps(progress: Signal<Progress>, clock: Clock) -> Element {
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
                    td { "{p.mastered(stage).0} of {p.mastered(stage).1} mastered" }
                    td {
                        button { onclick: move |_| change(&|p| p.start_at(stage, clock)), "Start here" }
                    }
                }
            }
        }
        p { "{p.history().len()} answers so far. Everything stays on this device." }

        h2 { "Settings" }
        p {
            label {
                input {
                    r#type: "checkbox",
                    checked: p.grown_up_here,
                    onchange: move |e| change(&|p| p.grown_up_here = e.checked()),
                }
                " A grown-up is here to listen (adds questions answered out loud)"
            }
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

        h2 { "For testing" }
        p { "{SESSIONS_PER_DAY} sittings of {SESSION_LENGTH} a day, at least an hour apart." }
        button { onclick: move |_| change(&|p| p.skip_break()), "Skip the break" }
        button { onclick: move |_| change(&|p| *p = Progress::default()), "Erase all progress" }
    }
}
