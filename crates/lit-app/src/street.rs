//! Home: books standing on a shelf as a street of houses.

use dioxus::prelude::*;
use lit_core::{family::Family, letters::LETTERS, progress::Availability};

use crate::{
    art::{Icon, Mood, Sign, Wiz},
    letter_shape::LetterShape,
    people::{GrownUpPeople, Person},
    platform::{Sound, play, say, say_goodbye},
    setup::ChildTag,
};

const DEPTH: f32 = 46.0;
const LIFT: f32 = 28.0;
/// Clear space between a cover's hinge and its windows.
const HINGE: f32 = 24.0;

/// One book. Windows fill from the top, in the order letters are taught.
#[derive(Clone, Copy, PartialEq)]
struct House {
    paint: &'static str,
    width: f32,
    height: f32,
    cols: u8,
    rows: u8,
    /// Distance from one row of windows to the next.
    pitch: f32,
}

const fn house(
    paint: &'static str,
    width: f32,
    height: f32,
    cols: u8,
    rows: u8,
    pitch: f32,
) -> House {
    House {
        paint,
        width,
        height,
        cols,
        rows,
        pitch,
    }
}

#[derive(PartialEq)]
struct Plan {
    class: &'static str,
    size: (f32, f32),
    ground: f32,
    houses: &'static [House],
    door: f32,
    /// The house Wiz stands on, with his folds and their height.
    wiz: (usize, u8, f32),
}

/// Each plan has 26 windows, one for each letter. The second house has the door.
static PLANS: [Plan; 2] = [
    Plan {
        class: "wide",
        size: (1150.0, 862.0),
        ground: 700.0,
        houses: &[
            house("p1", 238.0, 420.0, 2, 3, 110.0),
            house("p0", 300.0, 560.0, 3, 3, 104.0),
            house("p2", 250.0, 300.0, 3, 1, 100.0),
            house("p3", 210.0, 510.0, 2, 4, 102.0),
        ],
        door: 190.0,
        wiz: (2, 4, 34.0),
    },
    Plan {
        class: "tall",
        size: (740.0, 1420.0),
        ground: 1290.0,
        houses: &[
            house("p1", 300.0, 620.0, 3, 4, 110.0),
            house("p0", 330.0, 1000.0, 2, 7, 92.0),
        ],
        door: 240.0,
        wiz: (0, 6, 46.0),
    },
];

/// Something in a drawing that can be pressed.
#[component]
fn Spot(label: String, onpress: EventHandler<()>, children: Element) -> Element {
    rsx! {
        g {
            class: "tap",
            role: "button",
            tabindex: "0",
            "aria-label": "{label}",
            onclick: move |_| onpress(()),
            onkeydown: move |e| {
                if e.key() == Key::Enter || e.key() == Key::Character(" ".into()) {
                    e.prevent_default();
                    onpress(());
                }
            },
            {children}
        }
    }
}

#[component]
pub fn Street(
    availability: Availability,
    /// Letters the child knows. Their windows are lit.
    known: Vec<char>,
    family: Family,
    onplayas: EventHandler<u32>,
    /// Whether any story is open yet.
    stories: bool,
    onstart: EventHandler<()>,
    onstories: EventHandler<()>,
    oncolours: EventHandler<()>,
    ongrownups: EventHandler<()>,
) -> Element {
    let mut entering = use_signal(|| false);
    let mut waves = use_signal(|| 0_u32);
    let open = matches!(availability, Availability::Ready { .. });
    let night = availability == Availability::DoneForToday;
    let mood = if open { Mood::Happy } else { Mood::Asleep };
    let waiting: Vec<_> = family
        .children()
        .iter()
        .filter(|c| c.id != family.child().id)
        .map(|c| (c.id, c.name.clone(), c.look))
        .collect();
    let press = move |()| {
        if open {
            entering.set(true);
            play(Sound::Door);
        } else {
            say_goodbye(night);
        }
    };
    rsx! {
        div { class: if night { "child night" } else { "child" },
            button { class: "corner palette", aria_label: "Choose a colour", onclick: move |_| oncolours(()),
                Icon { sign: Sign::Palette }
            }
            div {
                class: if entering() { "street entering" } else { "street" },
                height: "100%",
                onanimationend: move |e| {
                    if entering() && e.animation_name() == "enter" {
                        onstart(());
                    }
                },
                for plan in &PLANS {
                    svg {
                        class: plan.class,
                        view_box: "0 0 {plan.size.0} {plan.size.1}",
                        preserve_aspect_ratio: "xMidYMax meet",
                        if night {
                            Stars { width: plan.size.0 }
                        } else {
                            Clouds { width: plan.size.0 }
                        }
                        rect { x: -3000, y: plan.ground, width: 8000, height: 900, fill: "#ff5a36" }
                        rect { x: -3000, y: plan.ground, width: 8000, height: 30, fill: "#ff8a5c" }
                        Houses {
                            plan,
                            known: known.clone(),
                            open,
                            night,
                            mood,
                            onpress: press,
                            onstories: (stories && open).then_some(onstories),
                        }
                    }
                }
            }
            match availability {
                Availability::Ready { .. } => rsx! {},
                Availability::Resting { mins_left } => rsx! {
                    p { class: "corner note", "Resting: {mins_left} min" }
                },
                Availability::DoneForToday => rsx! {
                    p { class: "corner note", "All done for today." }
                },
            }
            div { class: if family.children().len() > 1 { "corner children several" } else { "corner children" },
                button { class: "child-tag", aria_label: "{family.child().name}", onclick: move |_| {
                    waves += 1;
                    play(Sound::Hop);
                },
                    // A new key starts the hop again.
                    for n in [waves()] {
                        span { key: "{n}", class: if n > 0 { "hop" }, ChildTag { child: family.child().clone() } }
                    }
                }
                // Brothers and sisters wait behind for their turn.
                for (id , name , look) in waiting {
                    button {
                        key: "{id}",
                        class: "waiting",
                        aria_label: "{name}",
                        onclick: move |_| {
                            if !entering() {
                                waves += 1;
                                play(Sound::Hop);
                                onplayas(id);
                            }
                        },
                        Person { look, child: true }
                    }
                }
            }
            button { class: "corner grown-ups", aria_label: "Grown-ups", onclick: move |_| ongrownups(()),
                GrownUpPeople { people: family.grown_ups().to_vec() }
            }
        }
    }
}

/// Paper clouds, drifting slowly behind the houses.
#[component]
fn Clouds(width: f32) -> Element {
    rsx! {
        for (i , (y , size)) in [(120.0, 1.0), (10.0, 0.7)].into_iter().enumerate() {
            g { transform: "translate({width * (0.34 + 0.42 * i as f32)} {y})",
                g { class: "cloud",
                    path {
                        class: "paper",
                        transform: "scale({size})",
                        d: "M-84 34Q-118 30-112 2Q-104-24-74-18Q-62-60-20-54Q14-72 38-38Q84-46 92-8Q120 4 106 34Z",
                    }
                }
            }
        }
    }
}

#[component]
fn Stars(width: f32) -> Element {
    rsx! {
        g {
            for i in 0..22_u8 {
                circle {
                    class: "star",
                    cx: (f32::from(i) * 0.618).fract() * width * 1.5 - width * 0.25,
                    cy: (f32::from(i) * 0.371).fract() * 420.0 - 160.0,
                    r: 4 + i % 4,
                }
            }
        }
    }
}

#[component]
fn Houses(
    plan: &'static Plan,
    known: Vec<char>,
    open: bool,
    night: bool,
    mood: Mood,
    onpress: EventHandler<()>,
    /// Missing while no story can be read.
    onstories: Option<EventHandler<()>>,
) -> Element {
    let gap = 26.0;
    let total: f32 = plan.houses.iter().map(|h| h.width + gap).sum::<f32>() - gap + DEPTH;
    let mut x = (plan.size.0 - total) / 2.0;
    let mut first = 0;
    let placed: Vec<(f32, usize, House)> = plan
        .houses
        .iter()
        .map(|h| {
            let spot = (x, first, *h);
            x += h.width + gap;
            first += usize::from(h.cols * h.rows);
            spot
        })
        .collect();
    let (on, folds, rise) = plan.wiz;
    let (wx, _, under) = placed[on];
    let wiz_at = (
        wx + under.width / 2.0 + DEPTH / 2.0,
        plan.ground - under.height - LIFT / 2.0,
    );
    rsx! {
        for (i , (x , first , h)) in placed.into_iter().enumerate() {
            g { class: h.paint, transform: "translate({x} {plan.ground})",
                Book { width: h.width, height: h.height }
                for n in 0..h.cols * h.rows {
                    Window {
                        x: HINGE + (h.width - HINGE) / f32::from(h.cols) * (f32::from(n % h.cols) + 0.5),
                        y: 84.0 - h.height + f32::from(n / h.cols) * h.pitch,
                        size: ((h.width - HINGE) / f32::from(h.cols) * 0.68).min(h.pitch - 32.0).min(70.0),
                        letter: LETTERS[first + usize::from(n)].ch,
                        lit: known.contains(&LETTERS[first + usize::from(n)].ch),
                        order: known.iter().position(|&c| c == LETTERS[first + usize::from(n)].ch).unwrap_or_default(),
                        open,
                        night,
                    }
                }
                // Stories appear in the book Wiz stands on.
                if let Some(read) = onstories.filter(|_| i == on) {
                    g { transform: "translate({h.width / 2.0 + HINGE / 2.0} -78)",
                        Spot { label: "Stories", onpress: read, OpenBook {} }
                    }
                }
                if i == 1 {
                    g { transform: "translate({h.width / 2.0 + HINGE / 2.0 - 66.0} 0)",
                        Spot { label: if open { "Play" } else { "Closed" }, onpress,
                            Door { height: plan.door, open }
                        }
                    }
                }
            }
        }
        g { transform: "translate({wiz_at.0} {wiz_at.1})",
            Spot { label: "Wiz", onpress, Wiz { folds: if open { folds } else { 2 }, rise, mood, up: true } }
        }
    }
}

/// A closed book standing up, its corner at 0,0.
#[component]
fn Book(width: f32, height: f32) -> Element {
    let (w, h) = (width, height);
    let top = -h - LIFT;
    rsx! {
        path { class: "paper", d: "M0 {-h}L{DEPTH} {top}H{w + DEPTH}L{w} {-h}Z" }
        for k in [0.3, 0.6] {
            path { class: "fine", d: "M{DEPTH * k + 12.0} {-h - LIFT * k}H{w + DEPTH * k - 12.0}" }
        }
        path { class: "back", d: "M{w} {-h}L{w + DEPTH} {top}V{-LIFT}L{w} 0Z" }
        path { class: "front", d: "M0 0V{-h}H{w}V0Z" }
        path { style: "stroke: var(--back)", d: "M{HINGE} {14.0 - h}V-14" }
    }
}

#[component]
fn Window(
    x: f32,
    y: f32,
    size: f32,
    letter: char,
    lit: bool,
    /// Its place among the lit ones, which light up one after another.
    order: usize,
    /// Whether it answers when pressed. Not while Wiz is resting.
    open: bool,
    night: bool,
) -> Element {
    let mut presses = use_signal(|| 0_u32);
    let wait = if presses() > 0 { 0 } else { 150 + 45 * order };
    let half = size / 2.0;
    let fill = match (lit, night) {
        (false, _) => "var(--ink)",
        (true, false) => "#fff",
        (true, true) => "#ffe680",
    };
    let shape = format!(
        "M{} {half}V{1}A{half} {half} 0 0 1 {half} {1}V{half}Z",
        -half,
        -size * 0.12
    );
    let frame = rsx! {
        path {
            stroke_width: "9",
            fill,
            d: "{shape}",
        }
    };
    let letter_in_it = rsx! {
        svg { x: -half, y: -half * 0.98, width: size, height: size * 1.02, overflow: "visible",
            LetterShape { text: letter }
        }
    };
    rsx! {
        g { transform: "translate({x} {y})",
            if lit && open {
                // A letter the child knows says its name and sound.
                Spot {
                    label: "Letter {letter}",
                    onpress: move |()| {
                        presses += 1;
                        say([format!("name_{letter}"), format!("sound_{letter}")]);
                    },
                    // Dark until its turn to light up.
                    path { stroke_width: "9", fill: "var(--ink)", d: "{shape}" }
                    for n in [presses()] {
                        g {
                            key: "{n}",
                            class: if n > 0 { "hop" } else { "lights" },
                            style: "animation-delay: {wait}ms",
                            {frame.clone()}
                            {letter_in_it.clone()}
                        }
                    }
                }
            } else if lit {
                {frame}
                {letter_in_it}
            } else {
                {frame}
                path { style: "stroke: #4a3fa0", stroke_width: "5", d: "M0 {-size * 0.52}V{half - 6.0}M{6.0 - half} {size * 0.06}H{half - 6.0}" }
            }
        }
    }
}

#[component]
fn Door(height: f32, open: bool) -> Element {
    let (w, h) = (132.0, height);
    rsx! {
        rect { y: -h, width: w, height: h, fill: "#ffd21f" }
        if open {
            path { class: "paper invite", d: "M{w * 0.34} {-h * 0.7}L{w * 0.8} {-h * 0.48}L{w * 0.34} {-h * 0.26}Z" }
            path { class: "back", d: "M0 0L{-w * 0.5} 26V{26.0 - h}L0 {-h}Z" }
            circle { cx: -w * 0.38, cy: -h * 0.42, r: 8, fill: "var(--ink)" }
        } else {
            rect { class: "back", y: -h, width: w, height: h }
            circle { cx: w * 0.8, cy: -h * 0.42, r: 9, fill: "#ffd21f" }
        }
    }
}

/// An open book, showing that there are stories to read.
#[component]
fn OpenBook() -> Element {
    rsx! {
        rect { x: -105, y: -62, width: 210, height: 124, fill: "transparent", stroke: "none" }
        path { fill: "#ffd21f", d: "M-96 -38V50Q-44 34 0 56Q44 34 96 50V-38" }
        path { class: "paper", d: "M0 -34Q-40 -62 -84 -48V36Q-40 22 0 46Q40 22 84 36V-48Q40 -62 0 -34ZV46" }
        path { class: "fine", fill: "none", d: "M-62 -24Q-42 -30 -20 -18M-62 0Q-42 -6 -20 6M62 -24Q42 -30 20 -18M62 0Q42 -6 20 6" }
    }
}
