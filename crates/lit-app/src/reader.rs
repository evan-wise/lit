//! Stories the child reads alone: a shelf to choose from, and the pages.

use dioxus::prelude::*;
use lit_core::{
    stories::{Story, plain, sentences},
    voice::{Line, Prompt, saying},
};

use crate::{
    art::{HomeButton, Icon, Mood, Scraps, Sign},
    exercise::Onward,
    letter_shape::{LetterShape, Lettering},
    platform::{Sound, play, say},
    scenes::Scene,
    strip::Strip,
};

/// Stories on one shelf, so that each cover stays big enough to press.
const TO_A_SHELF: usize = 6;

/// The stories that are open, as covers filling the screen. Past one shelf of them, the
/// newest are in sight first, and arrows lead to the rest.
#[component]
pub fn Shelf(
    stories: Vec<&'static Story>,
    onopen: EventHandler<&'static Story>,
    onhome: EventHandler<()>,
) -> Element {
    let shelves = stories.len().div_ceil(TO_A_SHELF).max(1);
    let mut at = use_signal(|| shelves - 1);
    let stories: Vec<_> = stories
        .into_iter()
        .skip(at() * TO_A_SHELF)
        .take(TO_A_SHELF)
        .collect();
    let many = if stories.len() > 3 || shelves > 1 {
        "many"
    } else {
        ""
    };
    let mut turn_to = move |to: usize| {
        play(Sound::Page);
        at.set(to);
    };
    rsx! {
        div { class: "child desk",
            Strip { folds: 4, mood: Mood::Happy, onhear: {
                let titles: Vec<Line> = stories.iter().map(|s| Line::Title(s.id)).collect();
                move |()| say(titles.clone())
            },
                HomeButton { class: "small", onpress: onhome }
            }
            div { class: "main",
                div { class: "blocks shelf {many}",
                    for (i , story) in stories.into_iter().enumerate() {
                        button {
                            key: "{story.id}",
                            class: "block p{i % 4}",
                            "data-wiggle": "shelf",
                            aria_label: story.title,
                            onclick: move |_| {
                                play(Sound::Page);
                                onopen(story);
                            },
                            div { class: "frame", Scene { story: story.id, page: 0 } }
                            Lettering { text: story.title }
                        }
                    }
                }
                if shelves > 1 {
                    div { class: "bar",
                        button {
                            class: "block white",
                            "data-wiggle": "no",
                            aria_label: "Stories before",
                            disabled: at() == 0,
                            onclick: move |_| turn_to(at() - 1),
                            Icon { sign: Sign::Back }
                        }
                        button {
                            class: "block white",
                            "data-wiggle": "no",
                            aria_label: "More stories",
                            disabled: at() + 1 == shelves,
                            onclick: move |_| turn_to(at() + 1),
                            Icon { sign: Sign::Go }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn Reader(
    story: &'static Story,
    /// The last page has been turned.
    ondone: EventHandler<()>,
    onhome: EventHandler<()>,
) -> Element {
    let mut page = use_signal(|| 0_usize);
    let mut pressed = use_signal(|| None::<(usize, usize)>);
    let over = page() >= story.pages.len();
    use_hook(|| say([Line::Title(story.id), Prompt::Story.into()]));
    rsx! {
        div { class: "child desk reading", "data-page": page() + 1,
            Strip {
                folds: 2 + page() as u8,
                mood: if over { Mood::Joy } else { Mood::Happy },
                // The child reads first. Wiz reads the page only if he is asked to.
                onhear: move |()| {
                    if over {
                        say([Prompt::TheEnd]);
                    } else {
                        say([Line::Page(story.id, page() + 1)]);
                    }
                },
                HomeButton { class: "small", onpress: onhome }
            }
            div { class: "main",
                if over {
                    div { class: "answer cheer",
                        div { class: "half the-end", Lettering { text: "The end" } }
                        Scraps {}
                    }
                    Onward { onpress: move |()| ondone(()) }
                } else {
                    // A new key brings each page in afresh.
                    for at in [page()] {
                        Scene { key: "{at}", story: story.id, page: at }
                    }
                    p { class: "text",
                        for (n , sentence) in sentences(story.pages[page()]).into_iter().enumerate() {
                            span { key: "{page()}-{n}",
                                for (i , word) in sentence.into_iter().enumerate() {
                                    button {
                                        class: if pressed() == Some((n, i)) { "said" },
                                        "data-wiggle": "no",
                                        aria_label: plain(word),
                                        onclick: move |_| {
                                            pressed.set(Some((n, i)));
                                            say(saying(word));
                                        },
                                        LetterShape { text: word }
                                    }
                                }
                            }
                        }
                    }
                    div { class: "bar",
                        if page() > 0 {
                            button {
                                class: "block white",
                                "data-wiggle": "no",
                                aria_label: "Page back",
                                onclick: move |_| {
                                    pressed.set(None);
                                    page -= 1;
                                    play(Sound::Page);
                                },
                                Icon { sign: Sign::Back }
                            }
                        }
                        button {
                            class: "block p2",
                            aria_label: "Next",
                            onclick: move |_| {
                                pressed.set(None);
                                page += 1;
                                let end = page() == story.pages.len();
                                play(if end { Sound::End } else { Sound::Page });
                                if end {
                                    say([Prompt::TheEnd]);
                                }
                            },
                            Icon { sign: Sign::Go }
                        }
                    }
                }
            }
        }
    }
}
