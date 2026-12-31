//! The app's voice: speaking, and recording a grown-up's own voice to use instead.

use std::collections::{HashMap, HashSet};

use dioxus::prelude::*;
use lit_core::{
    clips::clips,
    voice::{Line, Prompt},
};

const VOICE: Asset = asset!("/assets/voice", AssetOptions::folder());

/// Gets the voice ready. Must come before anything else here.
pub fn prepare_voice() {
    let script = include_str!("voice.js");
    document::eval(&format!("{script}\nwindow.litVoice ??= voice('{VOICE}');"));
}

/// Where each built-in clip is, to be stored for offline use.
pub fn built_in_clips() -> Vec<String> {
    let url = |name: String| format!("{VOICE}/{name}.mp3");
    clips().into_iter().map(|c| url(c.name)).collect()
}

/// Says one thing after another, stopping anything already playing.
pub fn say<L: Into<Line>>(lines: impl IntoIterator<Item = L>) {
    let names = lines.into_iter().map(|l| l.into().to_string());
    play_clips(&names.collect::<Vec<_>>());
}

/// Says a child's name: a grown-up's recording of it if there is one, or else in the
/// device's own voice, or else letter by letter.
pub fn say_name(child: u32, name: &str) {
    let letters: Vec<String> = name
        .to_lowercase()
        .chars()
        .filter(char::is_ascii_lowercase)
        .map(|c| Line::Name(c.into()).to_string())
        .collect();
    let (name, letters) = (super::json(&name), super::json(&letters));
    document::eval(&format!(
        "window.litVoice.name('child_{child}', {name}, {letters});"
    ));
}

/// Stops talking, as when the child leaves what was being talked about.
pub fn hush() {
    document::eval("window.litVoice.hush();");
}

/// Plays clips by name. Uses the grown-up's own recording of one if there is one.
pub fn play_clips(names: &[String]) {
    let names = super::json(&names);
    document::eval(&format!("window.litVoice.say({names});"));
}

/// Plays a built-in clip, even if a grown-up has recorded their own.
pub fn play_built_in(name: &str) {
    document::eval(&format!("window.litVoice.builtIn('{name}');"));
}

/// A mark for each built-in clip that changes when its sound does.
pub async fn clip_marks() -> HashMap<String, String> {
    let names = super::json(&clips().into_iter().map(|c| c.name).collect::<Vec<_>>());
    document::eval(&format!("return await window.litVoice.marks({names});"))
        .join()
        .await
        .unwrap_or_default()
}

/// Says that a sitting is over, or the whole day's.
pub fn say_goodbye(day_over: bool) {
    say([if day_over { Prompt::Done } else { Prompt::Rest }]);
}

/// How a recording turned out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
pub enum Take {
    Good,
    Quiet,
    TooLoud,
    /// Silence, so there is nothing to keep.
    Nothing,
}

/// Starts recording, asking for the microphone the first time. Returns whether it
/// may be used.
pub async fn record() -> bool {
    ask("return await window.litVoice.record();").await
}

/// Stops recording, and plays what was recorded.
pub async fn stop_recording() -> Take {
    document::eval("return await window.litVoice.stop();")
        .join()
        .await
        .unwrap_or(Take::Nothing)
}

pub fn hear_take() {
    document::eval("window.litVoice.hear();");
}

/// Uses the take for this clip from now on. Returns whether it was saved.
pub async fn keep_take(name: &str) -> bool {
    ask(&format!("return await window.litVoice.keep('{name}');")).await
}

/// Throws away a take that was not kept.
pub fn drop_take() {
    document::eval("window.litVoice.drop();");
}

/// Lets go of the microphone.
pub fn close_microphone() {
    document::eval("window.litVoice.close();");
}

/// The names of the clips a grown-up has recorded.
pub async fn recorded() -> HashSet<String> {
    document::eval("return await window.litVoice.recorded();")
        .join()
        .await
        .unwrap_or_default()
}

/// Goes back to the built-in voice, for one clip or for all of them.
pub async fn forget_recording(name: Option<&str>) -> bool {
    let name = name.map_or("null".to_owned(), |n| format!("'{n}'"));
    ask(&format!("return await window.litVoice.forget({name});")).await
}

async fn ask(script: &str) -> bool {
    document::eval(script).join().await.unwrap_or(false)
}
