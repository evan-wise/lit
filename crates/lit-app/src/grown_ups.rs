//! The grown-ups' page: a notebook, with a tab for each subject.

use dioxus::prelude::*;
use lit_core::{
    family::{Child, Family},
    progress::{Clock, Listener, Progress, SESSION_LENGTH, SESSIONS_PER_DAY},
    skill::Stage,
    stories::STORIES,
};

use crate::{
    art::{Sign, Track},
    notebook::{Notebook, Tab},
    people::{GrownUpPeople, Person},
    platform::{self, Sound, play},
    players::Player,
    recording,
    setup::{self, Step},
};

fn title(stage: Stage) -> &'static str {
    match stage {
        Stage::Letters => "Letters",
        Stage::Sounds => "Letter sounds",
        Stage::Blending => "Blending sounds",
        Stage::Words => "Reading and spelling words",
        Stage::LittleWords => "Little words, known by sight",
        Stage::Teams => "Letter teams: sh, ch, th, ck",
    }
}

const TABS: [Tab; 7] = [
    tab("Progress", "Progress"),
    tab("Stories", "Stories"),
    tab("Saying it aloud", "Aloud"),
    tab("Sounds and movement", "Sounds"),
    tab("Wiz's voice", "Voice"),
    tab("Your family", "Family"),
    tab("Time limits", "Time"),
];

const fn tab(title: &'static str, short: &'static str) -> Tab {
    Tab { title, short }
}

#[component]
pub fn GrownUps(
    player: Signal<Player>,
    family: Family,
    clock: Clock,
    onhome: EventHandler<()>,
    /// Goes back to some of the setting-up steps.
    onchange: EventHandler<&'static [Step]>,
    onrecord: EventHandler<()>,
    /// Makes it another child's turn. This page is always about that child.
    onplayas: EventHandler<u32>,
    onadd: EventHandler<()>,
    onremove: EventHandler<u32>,
) -> Element {
    let mut change = move |edit: &dyn Fn(&mut Progress)| {
        edit(&mut player.write().progress);
        platform::save(&player.read());
    };
    // Which child is about to lose something, so that a yes is never for another.
    let mut erasing = use_signal(|| None::<u32>);
    let mut removing = use_signal(|| None::<u32>);
    let p = &player.read().progress;
    let Child { id, name, look } = family.child().clone();
    let several = family.children().len() > 1;
    let at = use_signal(|| 0_usize);
    let photos = rsx! {
        if several {
            div { class: "photos", role: "group", aria_label: "Whose page",
                for child in family.children().to_vec() {
                    button {
                        key: "{child.id}",
                        class: "photo",
                        aria_label: "{child.name}",
                        aria_pressed: child.id == id,
                        onclick: move |_| onplayas(child.id),
                        Person { look: child.look, child: true }
                        strong { "{child.name}" }
                    }
                }
            }
        } else {
            div { class: "photos",
                div { class: "photo",
                    GrownUpPeople { people: family.grown_ups().to_vec() }
                    Person { look, child: true }
                }
            }
        }
    };

    rsx! {
        Notebook {
            tabs: TABS.to_vec(),
            at,
            sign: Sign::Home,
            leave: "Home",
            onleave: onhome,
            cover: true,
            onturn: move |()| {
                if !player.peek().progress.calm {
                    play(Sound::Page);
                }
            },
            top: photos,
            match TABS[at()].title {
            "Progress" => rsx! {
                if several {
                    p { strong { "This is {name}'s progress. " } "Press another photo to see theirs." }
                }
                for stage in Stage::ALL {
                    Meter { title: title(stage), score: p.mastered(stage),
                        button { onclick: move |_| change(&|p| p.start_at(stage, clock)), "Start here" }
                    }
                }
                p {
                    "{p.answers()} answers so far. If {name} already knows the earlier steps, "
                    "press “Start here” beside the right one."
                }
            },
            "Stories" => rsx! {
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
            },
            "Saying it aloud" => rsx! {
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
            },
            "Sounds and movement" => rsx! {
                p {
                    "Pressing things makes small, soft sounds, and the street and the pictures move a little. "
                    "If that is too much for {name}, turn it down. Wiz still talks."
                }
                div { class: "choices",
                    label {
                        input {
                            r#type: "checkbox",
                            checked: p.calm,
                            onchange: move |e| change(&|p| p.calm = e.checked()),
                        }
                        "Keep things calm"
                    }
                }
            },
            "Wiz's voice" => rsx! {
                recording::About { onrecord }
            },
            "Your family" => rsx! {
                div { class: "choices",
                    button { onclick: move |_| onchange(setup::GROWN_UPS), "Change the grown-ups" }
                    button { onclick: move |_| onchange(setup::CHILD), "Change {name}'s name or picture" }
                    button { onclick: move |_| onchange(setup::PIN), "Change the PIN" }
                    if family.has_room() {
                        button { onclick: move |_| onadd(()), "Add a brother or sister" }
                    }
                    if several {
                        Sure {
                            what: "Remove {name} from Lit",
                            yes: "Yes, remove {name} and everything they have learned",
                            no: "No, keep {name}",
                            asking: removing() == Some(id),
                            onask: move |ask: bool| removing.set(ask.then_some(id)),
                            onyes: move |()| onremove(id),
                        }
                    }
                    label {
                        if several {
                            "A favorite color for {name} that isn't on the palette"
                        } else {
                            "A favorite color that isn't on the palette"
                        }
                        input {
                            r#type: "color",
                            value: player.read().colour.clone().unwrap_or_default(),
                            onchange: move |e| {
                                player.write().colour = Some(e.value());
                                platform::save_colour(&player.read());
                            },
                        }
                    }
                }
                if several {
                    p { "Each child has their own questions, favorite color and time limits. On the street, they press their picture when it's their turn." }
                }
                p { "Names, pictures, the PIN and every answer stay on this device." }
            },
            _ => rsx! {
                p {
                    "{SESSIONS_PER_DAY} sittings of {SESSION_LENGTH} questions a day, at least an hour apart. "
                    "Little and often works better than one long go. You can start one now, even once "
                    "the day's are used up."
                }
                div { class: "choices",
                    button { onclick: move |_| change(&|p| p.skip_break()),
                        if several { "Start a sitting now for {name}" } else { "Start a sitting now" }
                    }
                    Sure {
                        what: if several { "Erase all of {name}'s progress" } else { "Erase all progress" },
                        yes: "Yes, erase everything {name} has learned",
                        no: "No, keep it",
                        asking: erasing() == Some(id),
                        onask: move |ask: bool| erasing.set(ask.then_some(id)),
                        onyes: move |()| change(&Progress::erase),
                    }
                }
            }
            }
        }
    }
}

/// A button that asks again before doing something that cannot be undone.
#[component]
pub fn Sure(
    what: String,
    yes: String,
    no: String,
    asking: bool,
    onask: EventHandler<bool>,
    onyes: EventHandler<()>,
) -> Element {
    rsx! {
        if asking {
            button {
                onclick: move |_| {
                    onask(false);
                    onyes(());
                },
                "{yes}"
            }
            button { onclick: move |_| onask(false), "{no}" }
        } else {
            button { onclick: move |_| onask(true), "{what}" }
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
            Track { done, all, what: "going well" }
            {children}
        }
    }
}
