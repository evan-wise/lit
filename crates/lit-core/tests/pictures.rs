//! Every word the app can show has a drawing.

use std::collections::HashSet;

use lit_core::{
    family::Hair,
    letters::{LETTERS, TEAMS},
    words::{TEAM_WORDS, WORDS},
};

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
        .chain(TEAMS.iter().map(|t| t.keyword))
        .chain(WORDS.iter().chain(&TEAM_WORDS).map(|w| w.text))
        .collect();
    assert_eq!(unique, wanted);
}

#[test]
fn every_hairstyle_has_a_drawing() {
    let file = include_str!("../../lit-app/assets/people.svg");
    for (hair, _) in Hair::ALL {
        let drawn = file.contains(&format!("\"hair-{hair:?}\""));
        assert_eq!(drawn, hair != Hair::None, "{hair:?}");
    }
}
