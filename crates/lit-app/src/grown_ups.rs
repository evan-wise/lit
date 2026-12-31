//! The grown-ups' page: a notebook, with a page for each subject.

use dioxus::prelude::*;
use lit_core::{
    family::Child,
    progress::{Listener, Progress},
    sittings::{LONGEST_SITTING, SESSIONS_PER_DAY, SHORTEST_SITTING},
    skill::Stage,
    stories::STORIES,
};

use crate::{
    art::{Sign, Track},
    game::Game,
    notebook::{Notebook, Page},
    people::{GrownUpPeople, Person},
    platform::{Sound, play},
    recording,
    setup::{self, Step},
};

fn title(stage: Stage) -> &'static str {
    match stage {
        Stage::Letters => "Letters",
        Stage::Sounds => "Letter sounds",
        Stage::Capitals => "Big letters",
        Stage::Blending => "Blending sounds",
        Stage::Words => "Reading and spelling words",
        Stage::LittleWords => "Little words, known by sight",
        Stage::Teams => "Letter teams: sh, ch, th, ck",
    }
}

/// The pages of the notebook, in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Section {
    Progress,
    Stories,
    Aloud,
    Sounds,
    Voice,
    Family,
    Time,
}

const SECTIONS: [(Section, Page); 7] = [
    section(
        Section::Progress,
        "Progress",
        "What is going well, and where to start",
    ),
    section(
        Section::Stories,
        "Stories",
        "Which can be read alone so far",
    ),
    section(
        Section::Aloud,
        "Saying it aloud",
        "Questions you listen to together",
    ),
    section(
        Section::Sounds,
        "Sounds and movement",
        "Turn them down for a calmer time",
    ),
    section(
        Section::Voice,
        "Wiz's voice",
        "Record yours in place of his",
    ),
    section(
        Section::Family,
        "Your family",
        "Names, pictures, colors and the PIN",
    ),
    section(
        Section::Time,
        "Time limits",
        "How long, how often, and starting over",
    ),
];

const fn section(section: Section, title: &'static str, about: &'static str) -> (Section, Page) {
    (section, Page { title, about })
}

/// This page is always about the child whose turn it is.
#[component]
pub fn GrownUps(
    game: Game,
    onhome: EventHandler<()>,
    /// Goes back to some of the setting-up steps.
    onchange: EventHandler<&'static [Step]>,
    onrecord: EventHandler<()>,
    onreview: EventHandler<()>,
    onadd: EventHandler<()>,
) -> Element {
    let at = use_signal(|| None::<usize>);
    rsx! {
        Notebook {
            title: "For grown-ups",
            pages: SECTIONS.map(|(_, page)| page).to_vec(),
            at,
            sign: Sign::Home,
            leave: "Home",
            onleave: onhome,
            onturn: move |()| {
                if !game.progress(|p| p.calm) {
                    play(Sound::Page);
                }
            },
            top: rsx! {
                Photos { game }
            },
            match at().map(|i| SECTIONS[i].0) {
                Some(Section::Progress) => rsx! { Stages { game } },
                Some(Section::Stories) => rsx! { Stories { game } },
                Some(Section::Aloud) => rsx! { Aloud { game } },
                Some(Section::Sounds) => rsx! { Sounds { game } },
                Some(Section::Voice) => rsx! { recording::About { onrecord, onreview } },
                Some(Section::Family) => rsx! { YourFamily { game, onchange, onadd } },
                Some(Section::Time) => rsx! { Time { game } },
                None => rsx! {},
            }
        }
    }
}

/// The family. With several children, a press on a photo makes the page about them.
#[component]
fn Photos(game: Game) -> Element {
    let family = game.family();
    let Child { id, look, .. } = family.child().clone();
    let several = family.children().len() > 1;
    rsx! {
        if several {
            div { class: "photos", role: "group", aria_label: "Whose page",
                for child in family.children().to_vec() {
                    button {
                        key: "{child.id}",
                        class: "photo",
                        aria_label: "{child.name}",
                        aria_pressed: child.id == id,
                        onclick: move |_| game.play_as(child.id),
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
    }
}

/// How each stage is going.
#[component]
fn Stages(game: Game) -> Element {
    let Child { name, .. } = game.family().child().clone();
    let several = game.family().children().len() > 1;
    let answers = game.progress(Progress::answers);
    rsx! {
                if several {
                    p { strong { "This is {name}'s progress. " } "Press another photo to see theirs." }
                }
                for stage in Stage::ALL {
                    Meter { title: title(stage), score: game.progress(|p| p.mastered(stage)),
                        button { onclick: move |_| game.change(|p| p.start_at(stage, game.clock())), "Start here" }
                    }
                }
                p {
                    "{answers} answers so far. If {name} already knows the earlier steps, "
                    "press “Start here” beside the right one."
                }
    }
}

/// Which stories are open.
#[component]
fn Stories(game: Game) -> Element {
    let Child { name, .. } = game.family().child().clone();
    let open = game.stories();
    rsx! {
                p {
                    "Each story opens once {name} knows its letter sounds and can read a few words. "
                    "An open book then appears on the street. A story takes the place of a sitting."
                }
                ul {
                    for story in &STORIES {
                        li {
                            strong { "{story.title}" }
                            if open.contains(&story) { ": open" } else { ": not yet" }
                        }
                    }
                }
                Tick { label: "Open every story now", on: game.progress(|p| p.all_stories), onchange: move |on| game.change(|p| p.all_stories = on) }
    }
}

/// Whether there are questions to answer out loud.
#[component]
fn Aloud(game: Game) -> Element {
    rsx! {
                p {
                    "Sometimes your child says a letter, a sound or a word out loud, and you say whether "
                    "they got it. Lit works best with you beside them."
                }
                Tick { label: "Leave these questions out", on: game.progress(|p| p.listener == Listener::Nobody), onchange: move |on| game.change(|p| p.listener = if on { Listener::Nobody } else { Listener::GrownUp }) }
    }
}

/// Whether things are kept calm.
#[component]
fn Sounds(game: Game) -> Element {
    let Child { name, .. } = game.family().child().clone();
    rsx! {
                p {
                    "Pressing things makes small, soft sounds, and the street and the pictures move a little. "
                    "If that is too much for {name}, turn it down. Wiz still talks."
                }
                Tick { label: "Keep things calm", on: game.progress(|p| p.calm), onchange: move |on| game.change(|p| p.calm = on) }
    }
}

/// Who is in the family, and what they look like.
#[component]
fn YourFamily(
    game: Game,
    onchange: EventHandler<&'static [Step]>,
    onadd: EventHandler<()>,
) -> Element {
    let family = game.family();
    let Child { id, name, .. } = family.child().clone();
    let several = family.children().len() > 1;
    // Who is about to be removed, so that a yes is never for another.
    let mut removing = use_signal(|| None::<u32>);
    rsx! {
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
                            onyes: move |()| game.remove(id),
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
                            value: game.colour().unwrap_or_default(),
                            onchange: move |e| game.paint(e.value()),
                        }
                    }
                }
                if several {
                    p { "Each child has their own questions, favorite color and time limits. On the street, they press their picture when it's their turn." }
                }
                p { "Names, pictures, the PIN and every answer stay on this device." }
    }
}

/// When the child may play, and starting over.
#[component]
fn Time(game: Game) -> Element {
    let family = game.family();
    let Child { id, name, .. } = family.child().clone();
    let several = family.children().len() > 1;
    // Who is about to lose everything, so that a yes is never for another.
    let mut erasing = use_signal(|| None::<u32>);
    let length = game.progress(|p| p.sitting_length(game.clock()));
    rsx! {
                p {
                    "{SESSIONS_PER_DAY} sittings a day, at least an hour apart. They start at {SHORTEST_SITTING} "
                    "questions and grow to {LONGEST_SITTING}, about five minutes, as new kinds of question open. "
                    if several { "{name}'s are now {length}. " } else { "They are now {length}. " }
                    "Little and often works better than one long go. You can start one now, even once "
                    "the day's are used up."
                }
                Tick {
                    label: "Keep sittings short",
                    on: game.progress(|p| p.short_sittings),
                    onchange: move |on| game.change(|p| p.short_sittings = on),
                }
                div { class: "choices",
                    button { onclick: move |_| game.change(Progress::skip_break),
                        if several { "Start a sitting now for {name}" } else { "Start a sitting now" }
                    }
                    Sure {
                        what: if several { "Erase all of {name}'s progress" } else { "Erase all progress" },
                        yes: "Yes, erase everything {name} has learned",
                        no: "No, keep it",
                        asking: erasing() == Some(id),
                        onask: move |ask: bool| erasing.set(ask.then_some(id)),
                        onyes: move |()| game.change(Progress::erase),
                    }
                }
    }
}

#[component]
fn Tick(label: &'static str, on: bool, onchange: EventHandler<bool>) -> Element {
    rsx! {
        div { class: "choices",
            label {
                input { r#type: "checkbox", checked: on, onchange: move |e| onchange(e.checked()) }
                "{label}"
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
