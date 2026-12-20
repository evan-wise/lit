//! The app's voice: speaking, and recording a grown-up's own voice to use instead.

use std::collections::HashSet;

use dioxus::prelude::*;
use lit_core::voice::clips;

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

/// Plays clips one after another, stopping anything already playing. Uses the
/// grown-up's own recording of a clip if there is one.
pub fn say<S: AsRef<str>>(clips: impl IntoIterator<Item = S>) {
    let names: Vec<String> = clips.into_iter().map(|c| c.as_ref().to_owned()).collect();
    let names = serde_json::to_string(&names).unwrap_or_default();
    document::eval(&format!("window.litVoice.say({names});"));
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
