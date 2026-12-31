//! The drawn parts shared by every screen: pictures, signs and Wiz.

use dioxus::prelude::*;
use lit_core::surprises::{Garment, Glasses, Hat, Outfit};

use std::sync::LazyLock;

use crate::hand::{Print, cut, inked};

static PICTURES: LazyLock<String> = LazyLock::new(|| inked(include_str!("../assets/pictures.svg")));

/// Everything drawn, in one piece.
static DRAWINGS: LazyLock<String> = LazyLock::new(|| {
    [
        &PICTURES,
        inked(include_str!("../assets/icons.svg")).as_str(),
        include_str!("../assets/people.svg"),
        inked(include_str!("../assets/props.svg")).as_str(),
        inked(include_str!("../assets/hats.svg")).as_str(),
    ]
    .concat()
});

/// The drawings themselves, placed in the page once and referred to by name.
#[component]
pub fn Drawings() -> Element {
    rsx! {
        div {
            position: "absolute",
            dangerous_inner_html: DRAWINGS.as_str(),
        }
    }
}

/// The app's icon for a browser's tab, as an address that holds the drawing itself.
/// Android's are made from the same drawing by `scripts/icon.mjs`.
pub fn icon() -> String {
    let drawing = include_str!("../assets/icon.svg")
        .replace('"', "'")
        .replace('#', "%23");
    format!("data:image/svg+xml,{}", drawing.replace('\n', " "))
}

/// How the thing in a picture moves when it is celebrated: a fish swims, a bus
/// drives in. Things that do not move by themselves have no entry.
pub fn movement(word: &str) -> Option<&'static str> {
    Some(match word {
        "bus" | "van" => "drive",
        "bat" | "jet" | "moth" => "fly",
        "fish" | "octopus" | "duck" | "ship" => "swim",
        "sun" | "moon" => "rise",
        "rabbit" | "goat" | "cat" | "dog" | "tiger" | "lion" | "chick" | "hen" | "fox"
        | "zebra" | "pig" => "leap",
        "ant" | "bug" | "rat" => "scuttle",
        "apple" | "nut" | "egg" => "drop",
        "fan" | "yarn" => "whirl",
        "key" | "lock" | "web" | "bag" => "swing",
        _ => return None,
    })
}

/// What is drawn for a word, without its frame.
fn drawing(word: &str) -> &'static str {
    let rest = PICTURES.split_once(&format!("\"pic-{word}\""));
    rest.and_then(|(_, r)| r.split_once('>'))
        .and_then(|(_, r)| r.split_once("</symbol>"))
        .map_or("", |(inside, _)| inside)
}

/// The picture for a word. `class` moves it as a whole, and `alive` its joints
/// (`joints.css`): ears, wings and wheels. Never where the child has to choose,
/// where whatever moves most would be pressed most.
#[component]
pub fn Picture(
    word: String,
    #[props(default)] class: String,
    #[props(default)] alive: bool,
) -> Element {
    if alive {
        // Drawn out in full, as what is shown by reference cannot move in parts.
        return rsx! {
            svg {
                class: "picture alive {class}",
                role: "img",
                "aria-label": "{word}",
                view_box: "-110 -110 220 220",
                pointer_events: "none",
                dangerous_inner_html: drawing(&word),
            }
        };
    }
    rsx! {
        svg { class: "picture {class}", role: "img", "aria-label": "{word}", pointer_events: "none",
            r#use { href: "#pic-{word}" }
        }
    }
}

/// A living picture inside a bigger drawing, centred on 0,0.
#[component]
pub fn Critter(word: &'static str, size: f32) -> Element {
    rsx! {
        svg {
            class: "critter alive",
            x: -size / 2.0,
            y: -size / 2.0,
            width: size,
            height: size,
            view_box: "-110 -110 220 220",
            fill: "none",
            dangerous_inner_html: drawing(word),
        }
    }
}

/// The signs on buttons, drawn in `icons.svg`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sign {
    Back,
    Brush,
    Ear,
    Go,
    Hat,
    Home,
    Later,
    Mic,
    Paper,
    Palette,
    Rubber,
    Signpost,
    Stop,
    Tick,
}

impl Sign {
    fn id(self) -> &'static str {
        match self {
            Self::Back => "icon-back",
            Self::Brush => "icon-brush",
            Self::Ear => "icon-ear",
            Self::Go => "icon-go",
            Self::Hat => "icon-hat",
            Self::Home => "icon-home",
            Self::Later => "icon-later",
            Self::Mic => "icon-mic",
            Self::Paper => "icon-paper",
            Self::Palette => "icon-palette",
            Self::Rubber => "icon-rubber",
            Self::Signpost => "icon-signpost",
            Self::Stop => "icon-stop",
            Self::Tick => "icon-tick",
        }
    }
}

#[component]
pub fn Icon(sign: Sign) -> Element {
    rsx! {
        svg { class: "icon", "aria-hidden": "true", pointer_events: "none",
            r#use { href: "#{sign.id()}" }
        }
    }
}

#[component]
pub fn HomeButton(class: &'static str, onpress: EventHandler<()>) -> Element {
    rsx! {
        button { class, "data-wiggle": "no", "data-rest": "no", aria_label: "Home", onclick: move |_| onpress(()), Icon { sign: Sign::Home } }
    }
}

/// How much is done of something. Says it in words too, as "3 of 9" and `what`.
#[component]
pub fn Track(done: usize, all: usize, what: &'static str) -> Element {
    rsx! {
        div { class: "track", "aria-hidden": "true",
            span { width: "{done * 100 / all.max(1)}%" }
        }
        p { "{done} of {all} {what}" }
    }
}

/// Scraps of paper falling over a celebration.
#[component]
pub fn Scraps() -> Element {
    rsx! {
        for i in 0..14_u8 {
            span {
                class: if i % 3 == 0 { "scrap round p{i % 4}" } else { "scrap p{i % 4}" },
                left: "{(f32::from(i) * 61.8) % 100.0}%",
                animation_delay: "{f32::from(i % 7) * 0.11}s",
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mood {
    Happy,
    Joy,
    /// Leaning in to hear a story or a friend.
    Leaning,
    Asleep,
}

const WIDTH: f32 = 92.0;
const HEAD: f32 = 76.0;

/// Wiz, a ribbon bookmark folded like a concertina. He starts at 0,0 and hangs
/// down, or stands up if `up`. `before` more folds come ahead of 0,0, to reach
/// past a phone's camera. Goes inside an SVG. He wears what the child has put on him,
/// or `wearing` instead.
#[component]
pub fn Wiz(
    folds: u8,
    rise: f32,
    mood: Mood,
    #[props(default)] up: bool,
    #[props(default)] before: u8,
    wearing: Option<Outfit>,
) -> Element {
    let his_own = try_use_context::<Memo<Outfit>>();
    let outfit = wearing.or_else(|| his_own.map(|o| o())).unwrap_or_default();
    let dir = if up { -1.0 } else { 1.0 };
    let (folds, before) = (i16::from(folds), i16::from(before));
    let at = |i: i16| {
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        (side * WIDTH * 0.27, dir * f32::from(i) * rise)
    };
    let half = WIDTH / 2.0;
    let strips = (-before..folds).map(|i| {
        let ((x1, y1), (x2, y2)) = (at(i), at(i + 1));
        let fold = [
            (x1 - half, y1),
            (x1 + half, y1),
            (x2 + half, y2),
            (x2 - half, y2),
        ];
        let d = cut(&fold, 1.6, i.unsigned_abs() as u8);
        (if i % 2 == 0 { "front" } else { "back" }, d)
    });
    let (x, y) = at(folds);
    let y = y + dir * WIDTH * if up { 0.42 } else { 0.56 };
    let class = match mood {
        Mood::Happy => "",
        Mood::Joy => "joy",
        Mood::Leaning => "leaning",
        Mood::Asleep => "asleep",
    };
    rsx! {
        g { class: "wiz p0 {class}", style: "--len: {y}",
            g { class: "folds",
                for (class , d) in strips {
                    path { class, d }
                }
            }
            g { class: "head",
                g { transform: "translate({x} {y}) scale(1.15)",
                    g { class: "face", Face { mood, outfit } }
                    if mood == Mood::Asleep {
                        for i in 0..3_u8 {
                            path { class: "snore", style: "animation-delay: {f32::from(i) * 1.3}s", d: "M70 -84h26l-26 30h26" }
                        }
                    }
                }
            }
        }
    }
}

/// The shape of one glass, about 0,0.
fn lens(glasses: Glasses) -> String {
    let around = |points: u8, far: fn(u8) -> f32| -> String {
        (0..points)
            .map(|i| {
                let turn = (f32::from(i) / f32::from(points) - 0.25) * std::f32::consts::TAU;
                let far = far(i) * HEAD;
                let step = if i == 0 { 'M' } else { 'L' };
                format!("{step}{:.1} {:.1}", turn.cos() * far, turn.sin() * far)
            })
            .collect::<String>()
            + "Z"
    };
    match glasses {
        Glasses::Round => "M-29 0A29 29 0 1 0 29 0A29 29 0 1 0 -29 0Z".to_owned(),
        Glasses::Star => around(10, |i| if i % 2 == 0 { 0.54 } else { 0.33 }),
        Glasses::Heart => {
            "M0 36Q-40 10 -36 -12Q-30 -36 -8 -28L0 -20L8 -28Q30 -36 36 -12Q40 10 0 36Z".to_owned()
        }
        Glasses::Square => "M-29 -27H29V27H-29Z".to_owned(),
        Glasses::Flower => {
            let petal = |i: u8| {
                let turn = f32::from(i) / 6.0 * std::f32::consts::TAU;
                let (x, y) = (turn.cos() * 28.0, turn.sin() * 28.0);
                let to = if i == 0 { "M" } else { "A15 15 0 0 1 " };
                format!("{to}{x:.1} {y:.1}")
            };
            (0..6).map(petal).collect::<String>() + "A15 15 0 0 1 28 0Z"
        }
    }
}

fn frame(glasses: Glasses) -> &'static str {
    match glasses {
        Glasses::Round => "var(--p1)",
        Glasses::Star => "#ffd21f",
        Glasses::Heart => "#ff7ab8",
        Glasses::Square => "#7ed957",
        Glasses::Flower => "#2cc4f2",
    }
}

fn hat_id(hat: Hat) -> &'static str {
    match hat {
        Hat::Party => "hat-party",
        Hat::Bobble => "hat-bobble",
        Hat::Bow => "hat-bow",
        Hat::Top => "hat-top",
        Hat::Crown => "hat-crown",
        Hat::Flower => "hat-flower",
        Hat::Pirate => "hat-pirate",
        Hat::Chef => "hat-chef",
        Hat::Wizard => "hat-wizard",
    }
}

/// Something for Wiz to wear, by itself.
#[component]
pub fn Worn(garment: Garment) -> Element {
    match garment {
        Garment::Hat(hat) => rsx! {
            svg { class: "worn", view_box: "-110 -226 220 200", "aria-hidden": "true", pointer_events: "none",
                r#use { href: "#{hat_id(hat)}" }
            }
        },
        Garment::Glasses(glasses) => rsx! {
            svg { class: "worn", view_box: "-88 -80 176 160", "aria-hidden": "true", pointer_events: "none",
                path { fill: "none", d: "M-9 -8q9 -8 18 0" }
                for side in [-0.46, 0.46] {
                    Glass { glasses, side }
                }
            }
        },
    }
}

/// One glass with its frame, on this side of the nose.
#[component]
fn Glass(glasses: Glasses, side: f32, children: Element) -> Element {
    let d = lens(glasses);
    rsx! {
        g { transform: "translate({side * HEAD} {-0.04 * HEAD})",
            path { d: d.clone(), fill: "#fff", stroke_width: 23 }
            path { d, fill: "#fff", style: "stroke: {frame(glasses)}", stroke_width: 10 }
            {children}
        }
    }
}

/// A folded square of ribbon with one corner turned down, and round glasses. Brows
/// and a mouth do the talking, as he has no arms: is he a bookmark or a worm?
#[component]
fn Face(mood: Mood, outfit: Outfit) -> Element {
    let r = HEAD;
    let closed = matches!(mood, Mood::Joy | Mood::Asleep);
    // Happy eyes curve up, sleeping ones down.
    let bend = if mood == Mood::Joy { -0.28 } else { 0.28 } * r;
    let lid = format!(
        "M{} {}q{} {} {} 0",
        -0.2 * r,
        0.02 * r,
        0.2 * r,
        bend,
        0.4 * r
    );
    let mouth = match mood {
        Mood::Happy => format!(
            "M{} {}q{} {} {} 0",
            -0.26 * r,
            0.5 * r,
            0.26 * r,
            0.26 * r,
            0.52 * r
        ),
        Mood::Asleep => format!("M{} {}h{}", -0.1 * r, 0.6 * r, 0.2 * r),
        Mood::Leaning => format!("M{} {}a10 12 0 1 0 0.1 0Z", 0.06 * r, 0.5 * r),
        Mood::Joy => format!(
            "M{} {}H{}Q{} {} 0 {}Q{} {} {} {}Z",
            -0.34 * r,
            0.46 * r,
            0.34 * r,
            0.28 * r,
            0.84 * r,
            0.84 * r,
            -0.28 * r,
            0.84 * r,
            -0.34 * r,
            0.46 * r
        ),
    };
    let open_mouth = matches!(mood, Mood::Joy | Mood::Leaning);
    // One brow goes up to listen, both for joy, and they sink in sleep.
    let brows = match mood {
        Mood::Happy => [0.0, 0.0],
        Mood::Joy => [-0.07, -0.07],
        Mood::Leaning => [0.02, -0.12],
        Mood::Asleep => [0.05, 0.05],
    };
    let head = format!(
        "M{0} {1}H{2}L{3} {4}V{2}Q{3} {5} {6} {5}H{7}Q{0} {5} {0} {2}Z",
        -r,
        -0.96 * r,
        0.62 * r,
        r,
        -0.6 * r,
        0.94 * r,
        0.68 * r,
        -0.68 * r
    );
    rsx! {
        Print { d: head }
        path {
            fill: "var(--pale)",
            d: "M{0.62 * r} {-0.96 * r}V{-0.6 * r}H{r}Z",
        }
        path { fill: "none", d: "M{-0.12 * r} {-0.1 * r}q{0.12 * r} {-0.1 * r} {0.24 * r} 0" }
        for side in [-0.46, 0.46] {
            Glass { glasses: outfit.glasses(), side,
                if closed {
                    path { fill: "none", d: lid.clone() }
                } else {
                    g { class: "look", g { class: "eye", stroke: "none", stroke_width: 0,
                        circle { cx: 0.04 * r, cy: 0.07 * r, r: 0.2 * r, fill: "var(--ink)" }
                        circle { cx: 0.12 * r, cy: -0.01 * r, r: 0.065 * r, fill: "#fff" }
                    } }
                }
            }
        }
        for (side , up) in [-0.46_f32, 0.46].into_iter().zip(brows) {
            g { transform: "translate({side * r} {(up - 0.68) * r})",
                path { class: "brow", fill: "none", d: "M{-0.17 * r} 0q{0.17 * r} {-0.13 * r} {0.34 * r} 0" }
            }
        }
        if let Some(hat) = outfit.hat() {
            g { class: "hat", r#use { href: "#{hat_id(hat)}" } }
        }
        path { d: mouth, fill: if open_mouth { "var(--ink)" } else { "none" } }
        if mood == Mood::Joy {
            path {
                fill: "#f5333f",
                stroke: "none",
                d: "M{-0.19 * r} {0.75 * r}Q0 {0.52 * r} {0.19 * r} {0.75 * r}Q0 {0.88 * r} {-0.19 * r} {0.75 * r}Z",
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_joint_moves() {
        let styles = include_str!("../assets/css/joints.css");
        let drawn = include_str!("../assets/pictures.svg");
        let joints: Vec<&str> = drawn
            .split("class=\"")
            .skip(1)
            .filter_map(|s| s.split('"').next())
            .flat_map(str::split_whitespace)
            .collect();
        assert!(joints.len() > 40);
        for joint in joints {
            assert!(styles.contains(&format!(".{joint} ")), "{joint}");
        }
        assert!(drawing("fish").contains("tail"));
        assert_eq!(drawing("no such word"), "");
    }

    #[test]
    fn everything_to_wear_is_drawn() {
        let hats = include_str!("../assets/hats.svg");
        for garment in lit_core::surprises::WARDROBE {
            match garment {
                Garment::Hat(hat) => assert!(hats.contains(&format!("\"{}\"", hat_id(hat)))),
                Garment::Glasses(glasses) => assert!(lens(glasses).ends_with('Z')),
            }
        }
    }

    #[test]
    fn every_sign_is_drawn() {
        use Sign::*;
        let drawn = include_str!("../assets/icons.svg");
        for sign in [
            Back, Brush, Ear, Go, Hat, Home, Later, Mic, Paper, Palette, Rubber, Signpost, Stop,
            Tick,
        ] {
            assert!(drawn.contains(&format!("\"{}\"", sign.id())), "{sign:?}");
        }
    }
}
