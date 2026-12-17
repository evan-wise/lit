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
    platform::{self, Heard, LastHeard},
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

/// Who listens, and whether they use Wiz's own speech model.
const LISTENERS: [(Listener, bool, &str); 4] = [
    (Listener::GrownUp, false, "A grown-up is here to listen"),
    (
        Listener::Wiz,
        true,
        "Wiz listens, and knows letter names and short words",
    ),
    (
        Listener::Wiz,
        false,
        "Wiz listens, with only what this device offers",
    ),
    (Listener::Nobody, false, "Leave these questions out"),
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

/// Lets a grown-up hear for themselves what Wiz's own model makes of a voice.
#[component]
fn Trial() -> Element {
    let mut result = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);
    let test = move |_| async move {
        if busy() {
            return;
        }
        busy.set(true);
        result.set(Some(
            "Listening. Say a letter name, like \u{201c}bee\u{201d}, or a word from the app, \
             like \u{201c}cat\u{201d}."
                .to_owned(),
        ));
        let (heard, last) = platform::test_listening().await;
        busy.set(false);
        result.set(Some(trial_result(heard, last)));
    };
    rsx! {
        div { class: "choices",
            button { onclick: test, disabled: busy(), "Test Wiz\u{2019}s listening" }
        }
        if let Some(text) = result() {
            p { role: "status", strong { "{text}" } }
        }
    }
}

fn trial_result(heard: Heard, last: Option<LastHeard>) -> String {
    let seconds = |ms: f64| format!("{:.1} seconds", ms / 1000.0);
    match (heard, last) {
        (Heard::Unavailable, _) => {
            "The microphone is blocked. Allow it for Lit in your device settings.".to_owned()
        }
        (Heard::Nothing, _) => {
            "Wiz didn\u{2019}t hear anyone. Try again a little louder.".to_owned()
        }
        (_, None) => {
            "Wiz\u{2019}s speech model isn\u{2019}t running. Choose it again above.".to_owned()
        }
        (_, Some(last)) => {
            let start = last
                .started_in
                .map(|ms| format!(" Getting ready took him {}.", seconds(ms)))
                .unwrap_or_default();
            let what = match (last.late.as_deref(), last.failed, last.heard.as_slice()) {
                (Some("starting"), _, _) => {
                    "Wiz was still getting ready, so this would count as practice.".to_owned()
                }
                (Some(_), _, _) => format!(
                    "Wiz took longer than {} to decide, so this would count as practice.",
                    seconds(8000.0)
                ),
                (None, true, _) => "Wiz\u{2019}s speech model stopped working. Try choosing it again above.".to_owned(),
                (None, false, []) => {
                    "Wiz heard a voice, but no letter or word he knows, so this would count as practice."
                        .to_owned()
                }
                (None, false, words) => format!(
                    "Wiz heard \u{201c}{}\u{201d}, in {}.",
                    words.join("\u{201d} or \u{201c}"),
                    seconds(last.ms)
                ),
            };
            what + &start
        }
    }
}

#[component]
fn Listening(progress: Signal<Progress>) -> Element {
    let mut model = use_signal(|| false);
    let mut status = use_signal(|| None::<&str>);
    use_future(move || async move { model.set(platform::uses_model().await) });
    let listener = progress.read().listener;
    let choose = move |who: Listener, with_model: bool| async move {
        progress.write().listener = who;
        platform::save(&progress.read());
        model.set(with_model);
        platform::use_model(with_model);
        if who != Listener::Wiz {
            status.set(None);
            return;
        }
        status.set(Some("Getting ready to listen\u{2026}"));
        let (microphone, names) = if with_model {
            platform::prepare_model().await
        } else {
            platform::prepare_listening().await
        };
        // Something else may have been chosen meanwhile.
        if progress.read().listener != who || model() != with_model {
            return;
        }
        if with_model && microphone && !names {
            model.set(false);
            platform::use_model(false);
        }
        status.set(Some(if !microphone {
            "The microphone is blocked. Allow it for Lit in your browser or device settings."
        } else if names {
            "Ready. Wiz can recognize letter names and short words."
        } else if with_model {
            "Wiz couldn't get ready to recognize words, so he'll only notice that your \
             child has spoken. You can try again."
        } else {
            "Ready. This device can't recognize words privately, so Wiz notices that your \
             child has spoken, then says the answer for them to compare."
        }));
    };
    rsx! {
        p { "Some questions are answered out loud. Who is listening?" }
        div { class: "choices",
            for (who , with_model , text) in LISTENERS {
                label {
                    input {
                        r#type: "radio",
                        name: "listener",
                        checked: listener == who && (who != Listener::Wiz || model() == with_model),
                        onchange: move |_| choose(who, with_model),
                    }
                    "{text}"
                }
            }
        }
        if let Some(status) = status() {
            p { role: "status", strong { "{status}" } }
        }
        p {
            "Wiz listens on this device only. Sound is never saved or sent, and no answer "
            "is ever marked wrong. He can't judge letter sounds, so those count as practice."
        }
        if listener == Listener::Wiz && model() {
            Trial {}
            p {
                "Wiz learned to listen from grown-up voices. He will miss some right answers, which "
                "count as practice too, and may now and then say yes to one that sounds alike. "
                "He works without the internet."
                if cfg!(feature = "web") {
                    " In a browser, he first needs a 26 MB download from this site."
                }
            }
        }
    }
}
