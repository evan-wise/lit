//! The PIN that keeps small children out of the grown-ups' page.

use dioxus::prelude::*;
use lit_core::family::{Family, PIN_LENGTH, forgotten_pin_sum};

use crate::{
    art::{HomeButton, Icon, Sign},
    letter_shape::{LetterShape, Lettering},
    people::GrownUpPeople,
    platform::{Sound, play, wait},
};

/// Whether what was typed was right, while that is being shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mark {
    Right,
    Wrong,
}

impl Mark {
    fn class(mark: Option<Self>) -> &'static str {
        match mark {
            Some(Self::Right) => "right",
            Some(Self::Wrong) => "wrong",
            None => "",
        }
    }
}

/// How long a mark is seen, in milliseconds (`notebook.css`). Typing again ends a
/// wrong one early.
const RIGHT_MS: u32 = 750;
const WRONG_MS: u32 = 900;

/// Choosing a PIN, typed twice in case of a slip.
#[component]
pub fn NewPin(onback: Option<Callback>, onpin: EventHandler<String>) -> Element {
    let mut first = use_signal(|| None::<String>);
    let mut differed = use_signal(|| false);
    let mut mark = use_signal(|| None::<Mark>);
    let again = first.read().is_some();
    rsx! {
        div { class: "adult split",
            div { class: "aside",
                h1 { Lettering { text: if again { "Once more" } else { "Choose a PIN" } } }
                if again {
                    p { "Type the same {PIN_LENGTH} numbers again." }
                } else {
                    if differed() {
                        p { role: "alert", strong { "Those two were different. Choose again." } }
                    }
                    p { "{PIN_LENGTH} numbers that open the grown-ups' page." }
                    p { "It only keeps small children out, so don't use your bank or phone PIN." }
                }
                if let Some(back) = onback {
                    button { class: "plain", onclick: move |_| back(()), "Back" }
                }
            }
            Keypad {
                length: PIN_LENGTH,
                mark,
                onfull: move |typed: String| {
                    match first.take() {
                        None => {
                            mark.set(None);
                            first.set(Some(typed));
                        }
                        Some(chosen) if chosen == typed => onpin(typed),
                        Some(_) => {
                            differed.set(true);
                            mark.set(Some(Mark::Wrong));
                        }
                    }
                },
            }
        }
    }
}

/// The way in to the grown-ups' page.
#[component]
pub fn Gate(
    family: Family,
    /// To choose the sum for a forgotten PIN.
    seed: u64,
    onopen: EventHandler<()>,
    onforgot: EventHandler<()>,
    onhome: EventHandler<()>,
) -> Element {
    let mut tries = use_signal(|| 0_u64);
    let mut sum = use_signal(|| None::<(u16, u16)>);
    let mut mark = use_signal(|| None::<Mark>);
    let mut new_sum = move || {
        sum.set(Some(forgotten_pin_sum(&mut fastrand::Rng::with_seed(
            seed + tries(),
        ))));
    };
    let wanted = match sum() {
        Some((a, b)) => (a * b).to_string(),
        None => family.pin.clone(),
    };
    rsx! {
        div { class: "adult split gate",
            div { class: "aside {Mark::class(mark())}",
                HomeButton { class: "home", onpress: onhome }
                // A new key starts the movement again for another wrong try.
                for n in [tries()] {
                    div { key: "{n}", class: "faces", GrownUpPeople { people: family.grown_ups().to_vec() } }
                }
                if let Some((a, b)) = sum() {
                    h1 { Lettering { text: "What is {a} × {b}?" } }
                    p { "Answer this, then choose a new PIN. Nothing else is lost." }
                } else {
                    h1 { Lettering { text: "Your PIN?" } }
                    button { class: "plain", onclick: move |_| new_sum(), "Forgot your PIN?" }
                }
                if tries() > 0 {
                    p { role: "alert", strong { "That's not it. Try again." } }
                }
            }
            // A fresh keypad for the sum, so that it is empty and ready to type on.
            for (key , wanted) in [(sum().is_some(), wanted)] {
                Keypad {
                    key: "{key}",
                    length: wanted.len(),
                    secret: sum().is_none(),
                    mark,
                    onfull: move |typed: String| {
                        if typed == wanted {
                            mark.set(Some(Mark::Right));
                            play(Sound::Right);
                            spawn(async move {
                                wait(RIGHT_MS).await;
                                if sum().is_some() { onforgot(()) } else { onopen(()) }
                            });
                        } else {
                            tries += 1;
                            mark.set(Some(Mark::Wrong));
                            let this = tries();
                            spawn(async move {
                                wait(WRONG_MS).await;
                                if tries() == this && mark() == Some(Mark::Wrong) {
                                    mark.set(None);
                                }
                            });
                            if sum().is_some() {
                                new_sum();
                            }
                        }
                    },
                }
            }
        }
    }
}

/// Numbers to press or type. Calls `onfull` as soon as there are enough.
#[component]
fn Keypad(
    length: usize,
    /// Show spots instead of the numbers.
    #[props(default = true)]
    secret: bool,
    /// What was typed last was this. It stays in the spots meanwhile.
    mark: ReadSignal<Option<Mark>>,
    onfull: EventHandler<String>,
) -> Element {
    let mut typed = use_signal(String::new);
    let mut before = use_signal(String::new);
    // How many times it was full, so that each wrong try shakes afresh.
    let mut fulls = use_signal(|| 0_u32);
    let mut press = move |digit: char| {
        if mark() == Some(Mark::Right) {
            return;
        }
        typed.write().push(digit);
        if typed.read().len() >= length {
            before.set(typed.take());
            fulls += 1;
            onfull(before());
        }
    };
    let marked = mark().filter(|_| typed.read().is_empty());
    let shown = if marked.is_some() { before() } else { typed() };
    rsx! {
        div {
            class: "keypad",
            tabindex: "-1",
            onmounted: move |e| async move {
                // So that a keyboard works straight away.
                let _ = e.set_focus(true).await;
            },
            onkeydown: move |e| match e.key() {
                Key::Character(c) => {
                    if let Some(digit) = c.chars().next().filter(char::is_ascii_digit) {
                        press(digit);
                    }
                }
                Key::Backspace => {
                    typed.write().pop();
                }
                _ => {}
            },
            for n in [fulls()] {
                div { key: "{n}", class: "spots {Mark::class(marked)}", role: "status", aria_label: "{typed.read().len()} of {length} numbers",
                    for i in 0..length {
                        span { class: if i < shown.len() { "spot full" } else { "spot" }, style: "--i: {i}",
                            if let Some(digit) = shown.chars().nth(i).filter(|_| !secret) {
                                LetterShape { text: digit }
                            }
                        }
                    }
                }
            }
            for digit in "1234567890".chars() {
                button {
                    class: if digit == '0' { "block p0 zero" } else { "block p0" },
                    "data-now": "",
                    aria_label: "{digit}",
                    onclick: move |_| press(digit),
                    LetterShape { text: digit, bold: true }
                }
            }
            button {
                class: "block back",
                "data-now": "",
                aria_label: "Delete",
                onclick: move |_| {
                    typed.write().pop();
                },
                Icon { sign: Sign::Rubber }
            }
        }
    }
}
