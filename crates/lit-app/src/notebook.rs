//! The grown-ups' notebook: lined paper, with a page of contents to choose from and
//! crayon drawings a child has left in the empty places.

use dioxus::prelude::*;

use crate::{
    art::{Icon, Sign},
    letter_shape::Lettering,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Page {
    pub title: &'static str,
    /// What is there, for the contents. May be empty.
    pub about: &'static str,
}

/// The contents, or one open page. The caller shows whichever page `at` says, as
/// `children`.
#[component]
pub fn Notebook(
    title: &'static str,
    pages: Vec<Page>,
    at: Signal<Option<usize>>,
    /// Where the button in the top right corner leads.
    sign: Sign,
    leave: &'static str,
    onleave: EventHandler<()>,
    /// Called as each page turns.
    #[props(default)]
    onturn: EventHandler<()>,
    /// Stuck to the top of every page.
    #[props(default = VNode::empty())]
    top: Element,
    children: Element,
) -> Element {
    let mut turns = use_signal(|| 0_u32);
    let mut back = use_signal(|| false);
    let mut turn_to = move |to: Option<usize>| {
        if to != at() {
            // The contents come before the first page.
            back.set(to < at());
            turns += 1;
            at.set(to);
            onturn(());
        }
    };
    let here = at();
    let doodle = here.map_or(0, |i| i + 1);
    let name = here.map_or(title, |i| pages[i].title);
    let class = match (turns(), back()) {
        (0, _) => "leafs",
        (_, true) => "leafs from-left",
        (_, false) => "leafs from-right",
    };
    let beside = |to: Option<usize>| to.and_then(|i| pages.get(i).map(|p| (i, p.title)));
    let before = beside(here.and_then(|i| i.checked_sub(1)));
    let after = beside(here.map(|i| i + 1));
    rsx! {
        div { class: "adult notebook",
            header { class: "binding",
                if here.is_some() {
                    button { class: "to-contents", aria_label: "All pages", onclick: move |_| turn_to(None),
                        Icon { sign: Sign::Back }
                        span { "All pages" }
                    }
                }
                button { class: "home", aria_label: leave, onclick: move |_| onleave(()), Icon { sign } }
            }
            // A new key turns the page, and starts it from the top.
            for n in [turns()] {
                section { key: "{n}", class, aria_label: name,
                    div { class: "top-of-page",
                        {top.clone()}
                        Doodle { which: doodle }
                    }
                    h1 { Lettering { text: name } }
                    if here.is_some() {
                        {children.clone()}
                        nav { class: "beside",
                            if let Some((i, title)) = before {
                                button { aria_label: "Turn back to {title}", onclick: move |_| turn_to(Some(i)),
                                    Icon { sign: Sign::Back }
                                    span { "{title}" }
                                }
                            }
                            if let Some((i, title)) = after {
                                button { class: "after", aria_label: "Turn to {title}", onclick: move |_| turn_to(Some(i)),
                                    span { "{title}" }
                                    Icon { sign: Sign::Go }
                                }
                            }
                        }
                    } else {
                        nav { class: "contents",
                            for (i , page) in pages.iter().copied().enumerate() {
                                button { key: "{page.title}", aria_label: page.title, onclick: move |_| turn_to(Some(i)),
                                    span { class: "blob p{i % 4}" }
                                    span { class: "entry",
                                        strong { "{page.title}" }
                                        if !page.about.is_empty() {
                                            small { "{page.about}" }
                                        }
                                    }
                                    Icon { sign: Sign::Go }
                                }
                            }
                        }
                    }
                    div { class: "foot-of-page", Doodle { which: doodle + 3 } Doodle { which: doodle + 6 } }
                }
            }
        }
    }
}

/// Crayon lines, each with its colour, on a sheet 200 by 120.
type Scribble = &'static [(&'static str, &'static str)];

const DOODLES: [Scribble; 8] = [
    // A house with the sun over it.
    &[
        ("#ff7d1f", "M40 112L42 58L112 56L114 112Z"),
        ("#f5333f", "M30 60L76 20L124 58"),
        ("#8a4b2a", "M68 112V82H88V111"),
        ("#2a6bff", "M52 68h12v12h-12z"),
        (
            "#ffd21f",
            "M160 34q14-14 24 0q4 16-12 18q-16-2-12-18M172 6v12M146 20l8 8M198 18l-8 8M142 44h10M172 64v-8",
        ),
        ("#17b26a", "M4 114q20-6 40-1t50 0t50-1t50 0"),
    ],
    // A rainbow.
    &[
        ("#f5333f", "M20 110Q36 14 104 14Q168 16 182 110"),
        ("#ff7d1f", "M36 110Q48 32 104 31Q154 32 166 110"),
        ("#ffd21f", "M52 110Q62 48 104 47Q140 48 150 110"),
        ("#17b26a", "M68 110Q76 64 103 63Q128 64 134 110"),
        ("#2a6bff", "M83 110Q88 80 102 79Q115 80 119 110"),
    ],
    // Two people holding hands.
    &[
        (
            "#f5333f",
            "M64 34q-14-2-14 12t15 13t14-14t-15-11M64 60V92M64 92L50 114M64 92L80 114M64 72L42 62M64 72L98 78",
        ),
        (
            "#8247f5",
            "M130 48q-10-2-11 9t11 11t11-10t-11-10M130 69V96M130 96L120 115M130 96L142 115M130 80L98 78M130 80L150 68",
        ),
        (
            "#1a1150",
            "M59 44v2M69 44v2M58 51q7 6 13 0M126 56v1M134 56v1M125 62q5 4 10 0",
        ),
        (
            "#ff7ab8",
            "M98 26q-9-13-15-2q-2 9 15 20q18-12 15-21q-7-10-15 3",
        ),
    ],
    // A flower and a worm.
    &[
        (
            "#17b26a",
            "M54 114Q58 84 52 60M55 96Q74 92 80 76Q62 78 55 95",
        ),
        (
            "#ff7ab8",
            "M52 44q-2-22 10-20q12 4-2 18q20-6 20 6q-4 12-20 2q10 16-2 18q-12 0-8-17q-16 10-20-2q0-14 20-6",
        ),
        ("#ffd21f", "M50 46q4-6 9 0q0 8-6 6q-5-2-3-7"),
        (
            "#2a6bff",
            "M104 112Q112 84 124 108Q132 122 144 96Q150 78 164 80q14 2 10 14q-8 8-16-2",
        ),
        ("#1a1150", "M164 84v1M171 85v1"),
    ],
    // A boat.
    &[
        ("#8a4b2a", "M50 78H148Q140 102 118 102H80Q58 100 50 78"),
        ("#1a1150", "M98 78V16"),
        ("#f5333f", "M104 20Q140 46 142 70H104Z"),
        ("#ffd21f", "M92 30L62 70H92Z"),
        (
            "#2cc4f2",
            "M10 108q14-12 28 0t28 0t28 0t28 0t28 0t28 0M22 96q8-8 16 0M160 94q8-8 18 0",
        ),
    ],
    // A cat.
    &[
        (
            "#ff7d1f",
            "M56 56L58 28L74 42Q84 38 94 42L108 28L110 56Q112 80 84 80Q56 80 56 56M66 78Q50 114 84 114Q120 114 102 78M108 106Q140 110 142 82Q142 66 130 70",
        ),
        (
            "#1a1150",
            "M74 54v3M94 54v3M80 64h8l-4 4zM50 60l12 3M118 60l-12 3",
        ),
    ],
    // Balloons.
    &[
        ("#f5333f", "M58 22q-20 0-19 22t19 22t19-22t-19-22"),
        ("#2a6bff", "M104 10q-20 0-19 22t19 22t19-22t-19-22"),
        ("#17b26a", "M148 26q-18 0-17 20t17 20t17-20t-17-20"),
        (
            "#1a1150",
            "M58 66Q66 92 98 114M104 54Q100 88 98 114M148 66Q132 96 98 114",
        ),
    ],
    // Scribbling, for the joy of it.
    &[
        (
            "#8247f5",
            "M22 84Q40 22 52 60T70 84T84 40T102 86T118 42T134 86T150 46T170 74",
        ),
        (
            "#ffd21f",
            "M96 12l5 11 12 1-9 8 3 12-11-6-11 6 3-12-9-8 12-1z",
        ),
        ("#17b26a", "M30 106q18-10 34 0t36-2t38 2t34-2"),
    ],
];

#[component]
pub fn Doodle(which: usize) -> Element {
    rsx! {
        svg { class: "doodle", view_box: "0 0 200 120", "aria-hidden": "true",
            for (i , (colour , d)) in DOODLES[which % DOODLES.len()].iter().copied().enumerate() {
                path { fill: "none", style: "stroke: {colour}; --i: {i}", path_length: 1, d }
            }
        }
    }
}

/// Makes a line look like wax on paper. Once in the page, for every `.doodle`.
#[component]
pub fn Wax() -> Element {
    rsx! {
        svg { width: "0", height: "0", style: "position: absolute", "aria-hidden": "true",
            filter { id: "wax", x: "-5%", y: "-5%", width: "110%", height: "110%",
                feTurbulence { r#type: "fractalNoise", "baseFrequency": "0.55", "numOctaves": "2", seed: "4", result: "bumps" }
                feColorMatrix { "in": "bumps", r#type: "matrix", values: "0 0 0 0 0  0 0 0 0 0  0 0 0 0 0  0 0 0 -7 4.4", result: "holes" }
                feComposite { "in": "SourceGraphic", in2: "holes", operator: "in" }
            }
        }
    }
}
