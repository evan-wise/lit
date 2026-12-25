//! Stories a child can read alone with short words.
//!
//! Every word is either sounded out or one of a few named
//! exceptions, and a test enforces it. Each story opens once its sounds are known
//! (`Progress::can_read`).

use std::collections::BTreeSet;

use crate::words;

#[derive(Debug, PartialEq, Eq)]
pub struct Story {
    /// Names its voice clips: `title_{id}`, then `page_{id}_1` and so on.
    pub id: &'static str,
    pub title: &'static str,
    pub pages: &'static [&'static str],
}

/// Words taught whole because they cannot yet be sounded out.
pub const TAUGHT_WHOLE: [&str; 6] = ["the", "a", "is", "he", "i", "has"];

/// Children know Wiz by sight, so his name does not hold a story back.
const FAMILIAR: &str = "wiz";

pub const STORIES: [Story; 7] = [
    Story {
        id: "mug",
        title: "Wiz in a Mug",
        pages: &[
            "Wiz is in a mug.",
            "The mug is hot!",
            "Hop, Wiz, hop!",
            "Wiz hid in a hat.",
            "A cat sat on the hat.",
            "Get up, cat!",
        ],
    },
    Story {
        id: "bus",
        title: "The Big Red Bus",
        pages: &[
            "The big red bus is at the hut.",
            "A dog got on. A pig got on.",
            "A hen got on. Wiz got on.",
            "The pig is big. The pig sat.",
            "Pop! Wiz got up on top.",
            "Wiz had fun in the sun.",
        ],
    },
    Story {
        id: "nap",
        title: "Wiz Can Not Nap",
        pages: &[
            "Wiz is in bed.",
            "Tap, tap, tap. Is it a bat?",
            "Wiz got up. He hid in the tub.",
            "It is not a bat.",
            "It is a wet dog!",
            "Wiz and the dog nap in the bed.",
        ],
    },
    Story {
        id: "rug",
        title: "The Bug on the Rug",
        pages: &[
            "A bug sat on a rug.",
            "A rat sat on the rug.",
            "A cat sat on the rug.",
            "A dog sat on the rug.",
            "Get up! It is a big pig!",
            "The bug sat on the pig.",
        ],
    },
    Story {
        id: "van",
        title: "The Red Van",
        pages: &[
            "The hen has a red van.",
            "The hen got a big box.",
            "The van ran and ran.",
            "The van hit a log!",
            "Pop! It is jam!",
            "Wiz and the hen had jam.",
        ],
    },
    Story {
        id: "sock",
        title: "The Duck and the Sock",
        pages: &[
            "The duck has a red sock.",
            "It is not on a leg!",
            "Wiz can tug it. Tug, tug, tug!",
            "Pop! The sock is on Wiz.",
            "It is hot in the sock.",
            "Wiz can nap in it.",
        ],
    },
    Story {
        id: "ship",
        title: "The Ship and the Fish",
        pages: &[
            "Wiz is on a ship.",
            "The ship has a big net.",
            "A fish is in the net!",
            "The fish is sad.",
            "Wiz cut the net.",
            "The fish got a hug.",
        ],
    },
];

/// Can this word be read with one usual sound for each letter or team of letters?
pub fn sounds_out(word: &str) -> bool {
    let w = words::sounds(word);
    let vowel = |s: &str| ["a", "e", "i", "o", "u"].contains(&s);
    let vowels = w.iter().filter(|s| vowel(s)).count();
    let doubled = w.windows(2).any(|p| p[0] == p[1]);
    // One short vowel, closed by a consonant that does not change its sound.
    (2..=3).contains(&w.len())
        && vowels == 1
        && !doubled
        && w.last()
            .is_some_and(|s| !vowel(s) && !["r", "w", "y"].contains(s))
}

pub fn words(story: &Story) -> impl Iterator<Item = String> {
    std::iter::once(&story.title)
        .chain(story.pages)
        .flat_map(|p| p.split_whitespace())
        .map(plain)
}

/// The sentences on a page, each a list of words. They are kept apart so that each
/// can start on a new line.
pub fn sentences(page: &str) -> Vec<Vec<&str>> {
    let mut out = vec![Vec::new()];
    for word in page.split_whitespace() {
        if let Some(last) = out.last_mut() {
            last.push(word);
        }
        if word.ends_with(['.', '!', '?']) {
            out.push(Vec::new());
        }
    }
    out.retain(|s| !s.is_empty());
    out
}

/// A word as the voice clips name it, without capitals or punctuation.
pub fn plain(word: &str) -> String {
    word.chars()
        .filter(char::is_ascii_alphabetic)
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

/// How to say one word: stretched and then whole, or just whole if it cannot be
/// sounded out.
pub fn saying(word: &str) -> Vec<String> {
    let word = plain(word);
    let whole = format!("word_{word}");
    if TAUGHT_WHOLE.contains(&word.as_str()) {
        vec![whole]
    } else {
        vec![format!("slow_{word}"), whole]
    }
}

/// The letters, and teams of letters, whose sounds a child needs before reading this
/// alone.
pub fn sounds(story: &Story) -> BTreeSet<String> {
    words(story)
        .filter(|w| w != FAMILIAR && !TAUGHT_WHOLE.contains(&w.as_str()))
        .flat_map(|w| {
            let sounds = words::sounds(&w).into_iter();
            sounds.map(str::to_owned).collect::<Vec<_>>()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn children_can_read_every_word() {
        let hard: Vec<String> = STORIES
            .iter()
            .flat_map(words)
            .filter(|w| !TAUGHT_WHOLE.contains(&w.as_str()) && !sounds_out(w))
            .collect();
        assert!(hard.is_empty(), "too hard: {hard:?}");
    }

    #[test]
    fn stories_need_only_some_of_the_sounds() {
        let needs: Vec<String> = STORIES
            .iter()
            .map(|s| sounds(s).into_iter().collect())
            .collect();
        assert_eq!(
            needs,
            [
                "acdeghimnopstu",
                "abdefghinoprstu",
                "abcdeghinoptuw",
                "abcdeginoprstu",
                "abdeghijlmnoprtvx",
                "acckdeghilnoprstu",
                "abcdefghinopsshtu"
            ]
        );
    }

    #[test]
    fn pages_split_into_sentences() {
        let page = "Tap, tap. Is it a bat?";
        assert_eq!(
            sentences(page),
            [vec!["Tap,", "tap."], vec!["Is", "it", "a", "bat?"]]
        );
    }

    #[test]
    fn the_rule_is_strict() {
        for ok in ["cat", "in", "wiz", "web", "ship", "neck"] {
            assert!(sounds_out(ok), "{ok}");
        }
        for no in ["the", "to", "car", "saw", "egg", "frog", "she"] {
            assert!(!sounds_out(no), "{no}");
        }
    }

    #[test]
    fn a_pressed_word_is_stretched_and_then_said() {
        assert_eq!(saying("Mug."), ["slow_mug", "word_mug"]);
        assert_eq!(saying("The"), ["word_the"], "not one to sound out");
        assert_eq!(plain("Hop,"), "hop");
    }
}
