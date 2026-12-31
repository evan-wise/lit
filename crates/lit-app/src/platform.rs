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
use lit_core::sittings::Clock;
use web_time::{SystemTime, UNIX_EPOCH};

use crate::{
    players::{FAMILY_KEY, Player, Players},
    review::Notes,
};

/// Stops pinches and long presses from upsetting the page, and makes light, shaky
/// presses count. Things to press wiggle now and then. Once, at the start.
pub fn steady_the_page() {
    let touch = include_str!("platform/touch.js");
    let press = include_str!("platform/press.js");
    let wiggle = include_str!("platform/wiggle.js");
    let paint = include_str!("platform/paint.js");
    document::eval(&format!(
        "{touch}\n{press}\n{wiggle}\n{paint}\ntouch();\npresses();\nwiggles();\npainting();"
    ));
}

/// The paper is on the screen (`paint.js`), with whatever was painted on it before.
pub fn begin_painting() {
    document::eval("window.litPaint.begin();");
}

/// Takes a crayon of this colour, or the rubber.
pub fn paint_with(colour: Option<&str>) {
    document::eval(&format!("window.litPaint.with({});", json(&colour)));
}

pub fn new_paper() {
    document::eval("window.litPaint.fresh();");
}

/// Lets something be seen before moving on.
pub async fn wait(ms: u32) {
    let script = format!("await new Promise((r) => setTimeout(r, {ms})); return true;");
    let _ = document::eval(&script).join::<bool>().await;
}

/// Keeps anything from being pressed for a moment, while something happens that
/// the child should see. New screens do this by themselves (`press.js`).
pub fn hold(ms: u32) {
    document::eval(&format!("window.litHold({ms});"));
}

/// Waits until nobody has touched the screen for this long.
pub async fn quiet(ms: u32) {
    let script = format!("return await window.litQuiet({ms});");
    let _ = document::eval(&script).join::<bool>().await;
}

/// On the web, stores the app and every clip so it works with no connection.
/// Installed apps already have everything.
pub fn keep_offline() {
    if !cfg!(feature = "web") {
        return;
    }
    let clips = json(&voice::built_in_clips());
    // Found from the page, as the app may be in a folder of its site.
    document::eval(&format!(
        r"
        if (!('serviceWorker' in navigator)) return;
        await navigator.serviceWorker.register('offline.js');
        const worker = (await navigator.serviceWorker.ready).active;
        const loaded = performance.getEntriesByType('resource').map((r) => r.name);
        worker.postMessage([location.href, ...loaded, ...{clips}]);
        "
    ));
}

/// Whether to show the pages for whoever makes Lit.
pub async fn for_developer() -> bool {
    cfg!(feature = "developer")
        || document::eval("return location.hash === '#developer';")
            .join()
            .await
            .unwrap_or(false)
}

const NOTES_KEY: &str = "lit-voice-notes";

/// What a developer has noted about the built-in clips.
pub async fn voice_notes() -> Notes {
    let script = format!("return localStorage.getItem('{NOTES_KEY}');");
    let saved = document::eval(&script).join::<Option<String>>().await;
    let saved = saved.ok().flatten().unwrap_or_default();
    serde_json::from_str(&saved).unwrap_or_default()
}

pub fn save_voice_notes(notes: &Notes) {
    store(&[(NOTES_KEY.to_owned(), Some(json(notes)))]);
}

/// Puts text where it can be pasted from. Returns whether that was allowed.
pub async fn copy(text: &str) -> bool {
    let script = format!(
        "return await navigator.clipboard.writeText({}).then(() => true, () => false);",
        json(&text)
    );
    document::eval(&script).join().await.unwrap_or(false)
}

/// The family's distance from UTC in minutes, and everything saved last time.
pub async fn load() -> (i32, Players) {
    let script = "return [-new Date().getTimezoneOffset(), { ...localStorage }];";
    let (offset_mins, saved) = document::eval(script)
        .join::<(i32, HashMap<String, String>)>()
        .await
        .unwrap_or_default();
    (offset_mins, Players::read(&saved))
}

type Entry = (String, Option<String>);

fn progress(player: &Player) -> Entry {
    let key = Player::progress_key(player.child);
    (key, Some(json(&player.progress)))
}

fn colour(player: &Player) -> Entry {
    (Player::colour_key(player.child), player.colour.clone())
}

fn family(players: &Players) -> Entry {
    (FAMILY_KEY.to_owned(), players.family().map(json))
}

pub fn save_progress(player: &Player) {
    store(&[progress(player)]);
}

pub fn save_colour(player: &Player) {
    store(&[colour(player)]);
}

/// Saves who is in the family, and whose turn it is.
pub fn save_family(players: &Players) {
    store(&[family(players)]);
}

/// Saves the family together with everything of the child whose turn it is.
pub fn save_child(players: &Players) {
    let player = players.playing();
    store(&[progress(player), colour(player), family(players)]);
}

/// Saves the family without a child who has been removed, and forgets the child.
pub fn forget_child(players: &Players, child: u32) {
    store(&[
        family(players),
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
fn store(entries: &[Entry]) {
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
