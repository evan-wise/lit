//! Everything that touches the device: sound, saving and the clock.
//!
//! All of it goes through the web view, which every Dioxus target has, so the
//! rest of the app does not know which platform it is on.

mod sounds;
mod voice;

pub use sounds::*;
pub use voice::*;

use std::collections::HashMap;

use dioxus::prelude::*;
use lit_core::{family::Family, progress::Clock};
use web_time::{SystemTime, UNIX_EPOCH};

use crate::players::{self, FAMILY_KEY, Player};

/// Stops pinches and long presses from upsetting the page, and makes light, shaky
/// presses count. Once, at the start.
pub fn steady_the_page() {
    let touch = include_str!("platform/touch.js");
    let press = include_str!("platform/press.js");
    document::eval(&format!("{touch}\n{press}\ntouch();\npresses();"));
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
    let clips = json(&voice::built_in_clips());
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
    pub offset_mins: i32,
    /// Missing until a grown-up has set the app up.
    pub family: Option<Family>,
    /// One for each child.
    pub players: Vec<Player>,
}

pub async fn load() -> Saved {
    let script = "return [-new Date().getTimezoneOffset(), { ...localStorage }];";
    let (offset_mins, saved) = document::eval(script)
        .join::<(i32, HashMap<String, String>)>()
        .await
        .unwrap_or_default();
    let (family, players) = players::read(&saved);
    Saved {
        offset_mins,
        family,
        players,
    }
}

/// Says that a sitting is over, or the whole day's.
pub fn say_goodbye(day_over: bool) {
    say([if day_over { "say_done" } else { "say_rest" }]);
}

pub fn save_colour(player: &Player) {
    store(vec![(
        Player::colour_key(player.child),
        player.colour.clone(),
    )]);
}

pub fn save(player: &Player) {
    store(vec![(
        Player::progress_key(player.child),
        Some(json(&player.progress)),
    )]);
}

pub fn save_family(family: &Family) {
    store(vec![(FAMILY_KEY.to_owned(), Some(json(family)))]);
}

/// Saves the family together with everything of one child's.
pub fn save_child(family: &Family, player: &Player) {
    store(vec![
        (
            Player::progress_key(player.child),
            Some(json(&player.progress)),
        ),
        (Player::colour_key(player.child), player.colour.clone()),
        (FAMILY_KEY.to_owned(), Some(json(family))),
    ]);
}

/// Saves the family without a child who has been removed, and forgets the child.
pub fn forget_child(family: &Family, child: u32) {
    store(vec![
        (FAMILY_KEY.to_owned(), Some(json(family))),
        (Player::progress_key(child), None),
        (Player::colour_key(child), None),
    ]);
}

/// Never falls back to an empty text, which would be saved over what is there.
fn json(value: &impl serde::Serialize) -> String {
    serde_json::to_string(value).expect("everything saved or said is plain data")
}

/// Saves or forgets several things in one go, so that closing the app cannot come
/// in between.
fn store(entries: Vec<(String, Option<String>)>) {
    let entries = json(&entries);
    document::eval(&format!(
        "for (const [key, text] of {entries})
            text === null ? localStorage.removeItem(key) : localStorage.setItem(key, text);"
    ));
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
