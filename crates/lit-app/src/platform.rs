//! Everything that touches the device: sound, saving and the clock.
//!
//! All of it goes through the web view, which every Dioxus target has, so the
//! rest of the app does not know which platform it is on.

use dioxus::prelude::*;
use lit_core::{
    family::Family,
    letters::LETTERS,
    progress::{Clock, Progress},
    stories,
    words::WORDS,
};
use web_time::{SystemTime, UNIX_EPOCH};

const VOICE: Asset = asset!("/assets/voice", AssetOptions::folder());
/// Every spoken prompt, so that all of them are stored for offline use.
const PROMPTS: [&str; 22] = [
    "say_hello",
    "say_colour",
    "say_find",
    "say_find_sound",
    "say_draw",
    "say_name_it",
    "say_say_sound",
    "say_starts_with",
    "say_blend",
    "say_read",
    "say_read_aloud",
    "say_spell",
    "say_this_is",
    "say_it_says",
    "say_yes",
    "say_great",
    "say_try_again",
    "say_look",
    "say_story",
    "say_the_end",
    "say_rest",
    "say_done",
];
const SAVE_KEY: &str = "lit-progress";
const COLOUR_KEY: &str = "lit-colour";
const FAMILY_KEY: &str = "lit-family";

/// Plays clips one after another, stopping anything already playing.
pub fn say<S: AsRef<str>>(clips: impl IntoIterator<Item = S>) {
    let urls: Vec<String> = clips
        .into_iter()
        .map(|c| format!("{VOICE}/{}.mp3", c.as_ref()))
        .collect();
    let urls = serde_json::to_string(&urls).unwrap_or_default();
    document::eval(&format!(
        r"
        window.litVoice?.pause();
        const turn = (window.litTurn = (window.litTurn ?? 0) + 1);
        for (const url of {urls}) {{
            if (window.litTurn !== turn) break;
            // Fetched whole, because browsers ask for audio in pieces and an
            // offline copy can only answer with all of it.
            const sound = await fetch(url).then((r) => r.blob()).catch(() => null);
            if (!sound || window.litTurn !== turn) continue;
            const clip = (window.litVoice = new Audio(URL.createObjectURL(sound)));
            await new Promise((next) => {{
                clip.onended = clip.onerror = clip.onpause = next;
                clip.play().catch(next);
            }});
            // Not at once: a clip stopped early may still be loading.
            setTimeout(() => URL.revokeObjectURL(clip.src), 10000);
        }}
        "
    ));
}

/// Lets something be seen before moving on.
pub async fn wait(ms: u32) {
    let script = format!("await new Promise((r) => setTimeout(r, {ms})); return true;");
    let _ = document::eval(&script).join::<bool>().await;
}

/// On the web, stores the app and every clip so it works with no connection.
/// Installed apps already have everything.
pub fn keep_offline() {
    if !cfg!(feature = "web") {
        return;
    }
    let letters = LETTERS.iter().flat_map(|l| {
        [
            format!("name_{}", l.ch),
            format!("sound_{}", l.ch),
            format!("word_{}", l.keyword),
        ]
    });
    let words = WORDS
        .iter()
        .flat_map(|w| [format!("word_{}", w.text), format!("slow_{}", w.text)]);
    let prompts = PROMPTS.iter().map(|p| (*p).to_owned());
    let clips: Vec<String> = letters
        .chain(words)
        .chain(prompts)
        .chain(stories::clips())
        .map(|c| format!("{VOICE}/{c}.mp3"))
        .collect();
    let clips = serde_json::to_string(&clips).unwrap_or_default();
    document::eval(&format!(
        r"
        if (!('serviceWorker' in navigator)) return;
        await navigator.serviceWorker.register('/offline.js');
        const worker = (await navigator.serviceWorker.ready).active;
        const loaded = performance.getEntriesByType('resource').map((r) => r.name);
        worker.postMessage([location.href, ...loaded, ...{clips}]);
        "
    ));
}

/// What the device remembers from last time.
pub struct Saved {
    pub progress: Progress,
    pub offset_mins: i32,
    /// The favourite colour, once one has been chosen.
    pub colour: Option<String>,
    /// Missing until a grown-up has set the app up.
    pub family: Option<Family>,
}

pub async fn load() -> Saved {
    let script = format!(
        "return [localStorage.getItem('{SAVE_KEY}') ?? '', -new Date().getTimezoneOffset(),
            localStorage.getItem('{COLOUR_KEY}'), localStorage.getItem('{FAMILY_KEY}') ?? ''];"
    );
    let (text, offset_mins, colour, family) = document::eval(&script)
        .join::<(String, i32, Option<String>, String)>()
        .await
        .unwrap_or_default();
    Saved {
        progress: serde_json::from_str(&text).unwrap_or_default(),
        offset_mins,
        colour,
        family: serde_json::from_str(&family).ok().filter(Family::complete),
    }
}

pub fn save_colour(hex: &str) {
    let hex = serde_json::to_string(hex).unwrap_or_default();
    document::eval(&format!("localStorage.setItem('{COLOUR_KEY}', {hex});"));
}

pub fn save(progress: &Progress) {
    store(SAVE_KEY, progress);
}

pub fn save_family(family: &Family) {
    store(FAMILY_KEY, family);
}

fn store(key: &str, value: &impl serde::Serialize) {
    let text = serde_json::to_string(value).unwrap_or_default();
    // Encoded twice: once as the saved text, once as a JavaScript string.
    let text = serde_json::to_string(&text).unwrap_or_default();
    document::eval(&format!("localStorage.setItem('{key}', {text});"));
}

pub fn clock(offset_mins: i32) -> Clock {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    Clock {
        unix_secs: i64::try_from(secs).unwrap_or_default(),
        offset_mins,
    }
}
