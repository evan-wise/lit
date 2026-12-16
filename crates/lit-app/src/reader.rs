//! Stories the child reads alone: a shelf to choose from, and the pages.

use dioxus::prelude::*;
use lit_core::stories::{Story, plain, saying, sentences};

use crate::{
    art::{Icon, Mood},
    exercise::Onward,
    letter_shape::{LetterShape, Lettering},
    platform::say,
    scenes::Scene,
    strip::Strip,
};

/// The stories that are open, as covers filling the screen.
#[component]
pub fn Shelf(
    stories: Vec<&'static Story>,
    onopen: EventHandler<&'static Story>,
    onhome: EventHandler<()>,
) -> Element {
    rsx! {
        div { class: "child desk",
            Strip { folds: 4, mood: Mood::Happy, onhear: {
                let titles: Vec<String> = stories.iter().map(|s| format!("title_{}", s.id)).collect();
                move |()| say(titles.clone())
            },
                button { class: "small", aria_label: "Home", onclick: move |_| onhome(()), Icon { name: "home" } }
            }
            div { class: "main",
                div { class: "blocks shelf",
                    for (i , story) in stories.into_iter().enumerate() {
                        button {
                            key: "{story.id}",
                            class: "block p{i}",
                            aria_label: story.title,
                            onclick: move |_| onopen(story),
                            div { class: "frame", Scene { story: story.id, page: 0 } }
                            Lettering { text: story.title }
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
    use_hook(|| say([format!("title_{}", story.id), "say_story".to_owned()]));
    rsx! {
            div { class: "child desk reading", "data-page": page() + 1,
                Strip {
                    folds: 2 + page() as u8,
                    mood: if over { Mood::Joy } else { Mood::Happy },
                    // The child reads first. Wiz reads the page only if he is asked to.
                    onhear: move |()| {
                        if over {
                            say(["say_the_end"]);
                        } else {
                            say([format!("page_{}_{}", story.id, page() + 1)]);
                        }
                    },
                    button { class: "small", aria_label: "Home", onclick: move |_| onhome(()), Icon { name: "home" } }
                }
                div { class: "main",
                    if over {
                        div { class: "answer cheer",
                            div { class: "half the-end", Lettering { text: "The end" } }
                            for i in 0..16_u8 {
                                span {
                                    class: "scrap p{i % 4}",
                                    left: "{(f32::from(i) * 61.8) % 100.0}%",
                                    animation_delay: "{f32::from(i % 7) * 0.11}s",
                                }
                            }
                        }
                        Onward { onpress: move |()| ondone(()) }
                    } else {
                        Scene { story: story.id, page: page() }
                        p { class: "text",
    for (n , sentence) in sentences(story.pages[page()]).into_iter().enumerate() {
                                span { key: "{page()}-{n}",
                                    for (i , word) in sentence.into_iter().enumerate() {
                                        button {
                                            class: if pressed() == Some((n, i)) { "said" },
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
                                    aria_label: "Page back",
                                    onclick: move |_| {
                                        pressed.set(None);
                                        page -= 1;
                                    },
                                    Icon { name: "back" }
                                }
                            }
                            button {
                                class: "block p2",
                                aria_label: "Next",
                                onclick: move |_| {
                                    pressed.set(None);
                                    page += 1;
                                    if page() == story.pages.len() {
                                        say(["say_the_end"]);
                                    }
                                },
                                Icon { name: "go" }
                            }
                        }
                    }
                }
            }
        }
}
