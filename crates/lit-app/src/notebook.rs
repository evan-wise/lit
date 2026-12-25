//! The grown-ups' notebook: ruled pages on a coil, with a tab down the side for
//! each section.

use dioxus::prelude::*;

use crate::{
    art::{Icon, Sign},
    letter_shape::Lettering,
};

/// The most sheets seen turning at once, however far apart two tabs are.
const MOST_SHEETS: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tab {
    pub title: &'static str,
    /// What fits on the tab itself.
    pub short: &'static str,
}

/// One open page. The caller shows whichever section `at` says, as `children`.
#[component]
pub fn Notebook(
    tabs: Vec<Tab>,
    at: Signal<usize>,
    /// Where the button above the tabs leads.
    sign: Sign,
    leave: &'static str,
    onleave: EventHandler<()>,
    /// The front cover opens first.
    #[props(default)]
    cover: bool,
    /// Called as each page turns.
    #[props(default)]
    onturn: EventHandler<()>,
    /// Stuck to the top of every page.
    #[props(default = VNode::empty())]
    top: Element,
    children: Element,
) -> Element {
    let mut turns = use_signal(|| 0_u32);
    let mut from = use_signal(|| None::<usize>);
    let mut turn_to = move |to: usize| {
        if to != at() {
            from.set(Some(at()));
            turns += 1;
            at.set(to);
            onturn(());
        }
    };
    let here = at();
    // Turning on lifts sheets away. Turning back lays the page down again.
    let (sheets, back) = match from() {
        None => (usize::from(cover), false),
        Some(from) => (here.saturating_sub(from).min(MOST_SHEETS), from > here),
    };
    let sheet = if from().is_none() {
        "sheet front-cover"
    } else {
        "sheet"
    };
    let next = tabs.get(here + 1).copied();
    rsx! {
        div { class: "adult notebook",
            div { class: "pages",
                // A new key turns the page, and starts it from the top.
                for n in [turns()] {
                    div {
                        key: "{n}",
                        class: if back { "leafs ruled laid" } else { "leafs ruled" },
                        role: "tabpanel",
                        aria_label: tabs[here].title,
                        {top.clone()}
                        h1 { Lettering { text: tabs[here].title } }
                        {children.clone()}
                        if let Some(next) = next {
                            button { class: "turn", onclick: move |_| turn_to(here + 1), "Turn to {next.title}" }
                        }
                    }
                }
                for i in 0..sheets {
                    div {
                        key: "{turns}-{i}",
                        class: sheet,
                        style: "--i: {i}; z-index: {sheets - i}",
                        "aria-hidden": "true",
                    }
                }
            }
            div { class: "side",
                button { class: "home", aria_label: leave, onclick: move |_| onleave(()), Icon { sign } }
                div { class: "tabs", role: "tablist", aria_label: "Sections",
                    for (i , tab) in tabs.iter().copied().enumerate() {
                        button {
                            key: "{tab.title}",
                            class: "p{i % 4}",
                            role: "tab",
                            aria_label: tab.title,
                            aria_selected: i == here,
                            onclick: move |_| turn_to(i),
                            // Long lists of tabs scroll.
                            onmounted: move |e| async move {
                                if i == here {
                                    let _ = e.scroll_to(ScrollBehavior::Instant).await;
                                }
                            },
                            span { "{tab.short}" }
                        }
                    }
                }
            }
        }
    }
}
