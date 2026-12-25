//! The little sounds that answer a touch. The voice is in `voice`.

use dioxus::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sound {
    /// Something was pressed.
    Tap,
    /// Something jumped.
    Hop,
    /// A page turned.
    Page,
    /// The door on the street.
    Door,
    /// The right answer. There is none for a wrong one: a funny noise would be a
    /// reason to be wrong.
    Right,
    /// The end of a story.
    End,
    /// One step of several, each a different note.
    Step(usize),
}

/// Gets the sounds ready. Must come before `play`.
pub fn prepare_sounds() {
    let script = include_str!("sounds.js");
    document::eval(&format!("{script}\nwindow.litSound ??= sounds();"));
}

/// Plays a sound, unless a grown-up has asked for calm.
pub fn play(sound: Sound) {
    let (name, n) = match sound {
        Sound::Tap => ("tap", 0),
        Sound::Hop => ("hop", 0),
        Sound::Page => ("page", 0),
        Sound::Door => ("door", 0),
        Sound::Right => ("right", 0),
        Sound::End => ("end", 0),
        Sound::Step(n) => ("step", n),
    };
    document::eval(&format!("window.litSound('{name}', {n});"));
}
