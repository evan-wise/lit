//! Stories a child can read alone with three-letter words.
//!
//! Every word is either sounded out letter by letter or one of a few named
//! exceptions, and a test enforces it. Drafts, for use after the Words stage.

pub struct Story {
    pub title: &'static str,
    pub pages: &'static [&'static str],
}

/// Words taught whole because they cannot yet be sounded out.
pub const TAUGHT_WHOLE: [&str; 6] = ["the", "a", "is", "he", "i", "has"];

pub const STORIES: [Story; 3] = [
    Story {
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
];

/// Can this word be read with one usual sound per letter?
pub fn sounds_out(word: &str) -> bool {
    let w = word.as_bytes();
    let vowel = |b: &u8| b"aeiou".contains(b);
    let vowels = w.iter().filter(|b| vowel(b)).count();
    let doubled = w.windows(2).any(|p| p[0] == p[1]);
    // One short vowel, closed by a consonant that does not change its sound.
    (2..=3).contains(&w.len())
        && vowels == 1
        && !doubled
        && w.last().is_some_and(|b| !vowel(b) && !b"rwy".contains(b))
}

pub fn words(story: &Story) -> impl Iterator<Item = String> {
    std::iter::once(&story.title)
        .chain(story.pages)
        .flat_map(|p| p.split(|c: char| !c.is_ascii_alphabetic()))
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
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
    fn the_rule_is_strict() {
        for ok in ["cat", "in", "wiz", "web"] {
            assert!(sounds_out(ok), "{ok}");
        }
        for no in ["the", "to", "car", "saw", "egg", "frog", "she"] {
            assert!(!sounds_out(no), "{no}");
        }
    }
}
