//! Every word the app can show has a drawing.

use std::collections::HashSet;

use lit_core::{letters::LETTERS, words::WORDS};

#[test]
fn every_word_has_exactly_one_picture() {
    let file = include_str!("../../lit-app/assets/pictures.svg");
    let drawn: Vec<&str> = file
        .split("<symbol id=\"pic-")
        .skip(1)
        .filter_map(|s| s.split('"').next())
        .collect();
    let unique: HashSet<&str> = drawn.iter().copied().collect();
    assert_eq!(unique.len(), drawn.len(), "drawn twice");
    let wanted: HashSet<&str> = LETTERS
        .iter()
        .map(|l| l.keyword)
        .chain(WORDS.iter().map(|w| w.text))
        .collect();
    assert_eq!(unique, wanted);
}
