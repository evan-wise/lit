//! The drawings on the street: books for houses, their windows, and the sky.

use dioxus::prelude::*;
use lit_core::{
    progress::Window as Taught, sittings::TimeOfDay, skill::Kind, surprises::Place, voice::Line,
};

use super::{
    land::{Behind, Ground},
    visitors::{Spot as Perch, Visit, Visitor},
};
use crate::{
    art::{Critter, Mood, Wiz},
    hand::{Print, cut},
    letter_shape::LetterShape,
    platform::{Sound, play, say},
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
    /// How far it leans to the right, in degrees.
    lean: f32,
}

const fn house(
    paint: &'static str,
    width: f32,
    height: f32,
    cols: u8,
    rows: u8,
    pitch: f32,
    lean: f32,
) -> House {
    House {
        paint,
        width,
        height,
        cols,
        rows,
        pitch,
        lean,
    }
}

impl House {
    /// How far its lean carries something at this height.
    fn carries(&self, height: f32) -> f32 {
        height * self.lean.to_radians().tan()
    }
}

#[derive(PartialEq)]
pub struct Plan {
    class: &'static str,
    size: (f32, f32),
    ground: f32,
    houses: &'static [House],
    door: f32,
    /// The house Wiz stands on, with his folds and their height.
    wiz: (usize, u8, f32),
    /// Where the sun is in the morning, at noon and in the evening. The moon goes where
    /// it was at noon.
    sun: [(f32, f32); 3],
    /// Where somebody can stand in front of the houses, away from the family.
    front: (f32, f32),
}

/// A window as the child sees it.
#[derive(Clone, PartialEq)]
pub struct Pane {
    pub taught: Taught,
    /// If it is known, its place among those that are. They light up in turn.
    pub lit: Option<usize>,
}

/// Each plan has 26 windows, as many as every place has to show. The second house has the door.
pub static PLANS: [Plan; 2] = [
    Plan {
        class: "wide",
        size: (1150.0, 862.0),
        ground: 700.0,
        houses: &[
            house("p1", 238.0, 420.0, 2, 3, 110.0, -1.8),
            house("p0", 300.0, 560.0, 3, 3, 104.0, 1.2),
            house("p2", 250.0, 300.0, 3, 1, 100.0, -1.5),
            house("p3", 210.0, 510.0, 2, 4, 102.0, 1.6),
        ],
        door: 190.0,
        wiz: (2, 4, 34.0),
        sun: [(292.0, 95.0), (690.0, 60.0), (912.0, 170.0)],
        front: (690.0, 800.0),
    },
    Plan {
        class: "tall",
        size: (740.0, 1420.0),
        ground: 1290.0,
        houses: &[
            house("p1", 300.0, 620.0, 3, 4, 110.0, -1.6),
            house("p0", 330.0, 1000.0, 2, 7, 92.0, 1.0),
        ],
        door: 240.0,
        wiz: (0, 6, 46.0),
        sun: [(318.0, 560.0), (420.0, 150.0), (640.0, 225.0)],
        front: (560.0, 1375.0),
    },
];

/// Something in a drawing that can be pressed.
#[component]
fn Spot(
    label: String,
    /// How it takes part in wiggling (`wiggle.js`).
    wiggle: Option<&'static str>,
    /// What it does when pressed, if it is only there for fun (`press.js`).
    poke: Option<&'static str>,
    onpress: EventHandler<()>,
    children: Element,
) -> Element {
    rsx! {
        g {
            class: "tap",
            role: "button",
            tabindex: "0",
            "aria-label": "{label}",
            "data-wiggle": wiggle,
            "data-poke": poke,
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

/// One drawing of the whole street, sky and ground.
#[component]
pub fn Scenery(
    plan: &'static Plan,
    place: Place,
    panes: Vec<Pane>,
    visits: Vec<Visit>,
    open: bool,
    time: TimeOfDay,
    onpress: EventHandler<()>,
    /// Missing while no story can be read.
    onstories: Option<EventHandler<()>>,
) -> Element {
    let (width, height) = plan.size;
    let night = time == TimeOfDay::Night;
    let (sky, sun) = match time {
        TimeOfDay::Morning => ("sun", plan.sun[0]),
        TimeOfDay::Noon => ("sun", plan.sun[1]),
        TimeOfDay::Evening => ("sun", plan.sun[2]),
        TimeOfDay::Night => ("moon", plan.sun[1]),
    };
    let in_front = visits.iter().filter(|v| v.spot == Perch::Front).cloned();
    rsx! {
        svg {
            class: plan.class,
            view_box: "0 0 {width} {height}",
            preserve_aspect_ratio: "xMidYMax meet",
            if night {
                Stars { width }
            }
            g { transform: "translate({sun.0} {sun.1})",
                Neighbour { word: sky, size: 170.0, poke: "spin", open }
            }
            // In front of the sun, as clouds are.
            if !night {
                Clouds { width, open }
            }
            Behind { place, width, ground: plan.ground }
            Ground { place, ground: plan.ground }
            Houses { plan, panes, visits: visits.clone(), open, night, onpress, onstories }
            for visit in in_front {
                g { key: "{visit.n}", transform: "translate({plan.front.0} {plan.front.1})",
                    Visitor { visit, size: 128.0, open }
                }
            }
        }
    }
}

/// An animal, or the sun, that lives on the street. It stands on 0,0 and says its
/// name when pressed, for no reason but fun.
#[component]
pub fn Neighbour(word: &'static str, size: f32, poke: &'static str, open: bool) -> Element {
    let drawn = rsx! {
        Critter { word, size }
    };
    if !open {
        return drawn;
    }
    rsx! {
        Spot { label: word, wiggle: "neighbours", poke, onpress: move |()| {
                play(Sound::Hop);
                say([Line::Word(word.to_owned())]);
            },
            {drawn}
        }
    }
}

/// A cloud that rains when it is pressed.
#[component]
fn Cloud(size: f32, open: bool) -> Element {
    let mut showers = use_signal(|| 0_u32);
    let shape = rsx! {
        path {
            class: "paper",
            transform: "scale({size})",
            d: "M-84 34Q-118 30-112 2Q-104-24-74-18Q-62-60-20-54Q14-72 38-38Q84-46 92-8Q120 4 106 34Z",
        }
    };
    if !open {
        return shape;
    }
    rsx! {
        // A new key makes it rain afresh.
        for n in (1..=showers()).rev().take(1) {
            g { key: "{n}",
                for i in 0..5_u8 {
                    path {
                        class: "drip",
                        style: "animation-delay: {f32::from(i * 3 % 5) * 0.09}s",
                        transform: "translate({(f32::from(i) - 2.0) * 36.0 * size} {52.0 * size})",
                        d: "M0 -14Q12 4 0 9Q-12 4 0 -14Z",
                    }
                }
            }
        }
        Spot { label: "Cloud", wiggle: "neighbours", poke: "puff", onpress: move |()| {
                showers += 1;
                play(Sound::Hop);
            },
            {shape}
        }
    }
}

/// Paper clouds, drifting slowly behind the houses.
#[component]
fn Clouds(width: f32, open: bool) -> Element {
    rsx! {
        for (i , (y , size)) in [(120.0, 1.0), (10.0, 0.7)].into_iter().enumerate() {
            g { transform: "translate({width * (0.34 + 0.35 * i as f32)} {y})",
                g { class: "cloud", Cloud { size, open } }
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
    panes: Vec<Pane>,
    visits: Vec<Visit>,
    open: bool,
    night: bool,
    onpress: EventHandler<()>,
    onstories: Option<EventHandler<()>>,
) -> Element {
    // Roofs with nobody standing on them already.
    let roofs: Vec<usize> = (0..plan.houses.len())
        .filter(|i| *i != plan.wiz.0)
        .collect();
    let on_roof = |house: usize| {
        let here = |v: &&Visit| matches!(v.spot, Perch::Roof(n) if roofs[usize::from(n) % roofs.len()] == house);
        visits.iter().find(here).cloned()
    };
    let callers: Vec<_> = (0..plan.houses.len()).map(on_roof).collect();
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
        wx + under.width / 2.0 + DEPTH / 2.0 + under.carries(under.height),
        plan.ground - under.height - LIFT / 2.0,
    );
    rsx! {
        for (i , (x , first , h)) in placed.into_iter().enumerate() {
            g { class: h.paint, transform: "translate({x} {plan.ground})",
              g { transform: "skewX({-h.lean})",
                // Behind the roof, so that only the head shows.
                if let Some(visit) = callers[i].clone() {
                    g { key: "{visit.n}", transform: "translate({h.width * 0.62} {-h.height - LIFT - 34.0})",
                        Visitor { visit, size: 118.0, open }
                    }
                }
                Book { width: h.width, height: h.height, seed: i as u8 }
                for n in 0..h.cols * h.rows {
                    Window {
                        x: HINGE + (h.width - HINGE) / f32::from(h.cols) * (f32::from(n % h.cols) + 0.5),
                        y: 84.0 - h.height + f32::from(n / h.cols) * h.pitch,
                        size: ((h.width - HINGE) / f32::from(h.cols) * 0.68).min(h.pitch - 32.0).min(70.0),
                        pane: panes[first + usize::from(n)].clone(),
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
                        Spot { label: if open { "Play" } else { "Closed" }, wiggle: open.then_some("first"), onpress,
                            Door { height: plan.door, open }
                        }
                    }
                }
              }
            }
        }
        g { transform: "translate({wiz_at.0} {wiz_at.1})",
            Spot { label: "Wiz", onpress, Wiz {
                    folds: if open { folds } else { 2 },
                    rise,
                    mood: if open { Mood::Happy } else { Mood::Asleep },
                    up: true,
                } }
        }
    }
}

/// A closed book standing up, its corner at 0,0.
#[component]
fn Book(width: f32, height: f32, seed: u8) -> Element {
    let (w, h) = (width, height);
    let top = -h - LIFT;
    let far = w + DEPTH;
    let by_hand = |corners: &[(f32, f32)]| cut(corners, 3.0, seed);
    rsx! {
        path { class: "paper", d: by_hand(&[(0.0, -h), (DEPTH, top), (far, top), (w, -h)]) }
        for k in [0.3, 0.6] {
            path { class: "fine", d: "M{DEPTH * k + 12.0} {-h - LIFT * k}H{w + DEPTH * k - 12.0}" }
        }
        path { class: "back", d: by_hand(&[(w, -h), (far, top), (far, -LIFT), (w, 0.0)]) }
        Print { d: by_hand(&[(0.0, 0.0), (0.0, -h), (w, -h), (w, 0.0)]) }
        path { style: "stroke: var(--back)", d: "M{HINGE} {14.0 - h}V-14" }
    }
}

#[component]
fn Window(
    x: f32,
    y: f32,
    size: f32,
    pane: Pane,
    /// Whether it answers when pressed. Not while Wiz is resting.
    open: bool,
    night: bool,
) -> Element {
    let mut peeps = use_signal(|| 0_u32);
    let Pane { taught, lit } = pane;
    let target = taught.skill.target.clone();
    let (label, shown, said) = match taught.skill.kind {
        Kind::ReadWord => (
            format!("Word {target}"),
            None,
            vec![Line::Word(target.clone())],
        ),
        Kind::FindCapital => (
            format!("Big {target}"),
            Some(target.to_uppercase()),
            vec![Line::Name(target.clone())],
        ),
        _ => (
            format!("Letter {target}"),
            Some(target.clone()),
            vec![Line::Name(target.clone()), Line::Sound(target.clone())],
        ),
    };
    let crooked = f32::from(taught.skill.letter() as u8 % 5) - 2.0;
    let half = size / 2.0;
    let fill = match (lit.is_some(), night) {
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
    let bars = rsx! {
        path { style: "stroke: #4a3fa0", stroke_width: "5", d: "M0 {-size * 0.52}V{half - 6.0}M{6.0 - half} {size * 0.06}H{half - 6.0}" }
    };
    let letter_in_it = rsx! {
        if let Some(text) = shown {
            svg { x: -half, y: -half * 0.98, width: size, height: size * 1.02, overflow: "visible",
                LetterShape { text }
            }
        } else {
            svg { x: -half * 0.84, y: -half * 0.74, width: size * 0.84, height: size * 0.84, view_box: "-110 -110 220 220", stroke_width: 13,
                r#use { href: "#pic-{target}", x: -110, y: -110, width: 220, height: 220 }
            }
        }
    };
    rsx! {
        // Nobody hung them with a ruler.
        g { transform: "translate({x} {y}) rotate({crooked})",
            if let Some(order) = lit.filter(|_| open) {
                // What the child knows says itself.
                Spot {
                    label,
                    wiggle: "windows",
                    onpress: move |()| say(said.clone()),
                    // Dark until its turn to light up.
                    path { stroke_width: "9", fill: "var(--ink)", d: "{shape}" }
                    g { class: "lights", style: "animation-delay: {150 + 45 * order}ms",
                        {frame}
                        {letter_in_it}
                    }
                }
            } else if lit.is_some() {
                {frame}
                {letter_in_it}
            } else if open {
                // Somebody is in there, waiting to be learned.
                Spot { label: "Dark window", wiggle: "no", onpress: move |()| {
                        peeps += 1;
                        play(Sound::Tap);
                    },
                    {frame}
                    {bars}
                    for n in (1..=peeps()).rev().take(1) {
                        g { key: "{n}", class: "peep",
                            path { stroke: "none", fill: "var(--ink)", transform: "scale(0.9)", d: "{shape}" }
                            for side in [-0.2, 0.2] {
                                circle { cx: side * size, r: size * 0.16, fill: "#fff", stroke: "none" }
                                circle { cx: (side + 0.03) * size, cy: size * 0.03, r: size * 0.075, fill: "var(--ink)", stroke: "none" }
                            }
                        }
                    }
                }
            } else {
                {frame}
                {bars}
            }
        }
    }
}

#[component]
fn Door(height: f32, open: bool) -> Element {
    let (w, h) = (132.0, height);
    rsx! {
        rect { y: -h, width: w, height: h, fill: "url(#ink-ffd21f)" }
        if open {
            path { class: "paper arrow", d: "M{w * 0.34} {-h * 0.7}L{w * 0.8} {-h * 0.48}L{w * 0.34} {-h * 0.26}Z" }
            path { class: "back", d: "M0 0L{-w * 0.5} 26V{26.0 - h}L0 {-h}Z" }
            circle { cx: -w * 0.38, cy: -h * 0.42, r: 8, fill: "var(--ink)" }
        } else {
            rect { class: "back", y: -h, width: w, height: h }
            circle { cx: w * 0.8, cy: -h * 0.42, r: 9, fill: "url(#ink-ffd21f)" }
        }
    }
}

/// An open book, showing that there are stories to read.
#[component]
fn OpenBook() -> Element {
    rsx! {
        rect { x: -105, y: -62, width: 210, height: 124, fill: "transparent", stroke: "none" }
        path { fill: "url(#ink-ffd21f)", d: "M-96 -38V50Q-44 34 0 56Q44 34 96 50V-38" }
        path { class: "paper", d: "M0 -34Q-40 -62 -84 -48V36Q-40 22 0 46Q40 22 84 36V-48Q40 -62 0 -34ZV46" }
        path { class: "fine", fill: "none", d: "M-62 -24Q-42 -30 -20 -18M-62 0Q-42 -6 -20 6M62 -24Q42 -30 20 -18M62 0Q42 -6 20 6" }
    }
}
