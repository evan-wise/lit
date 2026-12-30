//! The alphabet, in teaching order.

/// A letter and a word that goes with its most common sound.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Letter {
    pub ch: char,
    /// A familiar word beginning with the letter's sound. For `x`, which hardly
    /// ever starts a word with its usual sound, the word ends with it. Each has a
    /// picture in the app's `pictures.svg`, as does every word.
    pub keyword: &'static str,
}

const fn l(ch: char, keyword: &'static str) -> Letter {
    Letter { ch, keyword }
}

/// Holdable sounds come first so early words can be stretched, a vowel appears
/// in each early group so words can be built, and `b` and `d` are kept apart.
pub const LETTERS: [Letter; 26] = [
    l('m', "moon"),
    l('s', "sun"),
    l('a', "apple"),
    l('t', "tiger"),
    l('i', "igloo"),
    l('n', "nose"),
    l('f', "fish"),
    l('p', "pig"),
    l('o', "octopus"),
    l('d', "dog"),
    l('c', "cat"),
    l('g', "goat"),
    l('l', "lion"),
    l('h', "hat"),
    l('u', "umbrella"),
    l('b', "bear"),
    l('r', "rabbit"),
    l('e', "egg"),
    l('k', "key"),
    l('j', "jam"),
    l('v', "violin"),
    l('w', "web"),
    l('x', "fox"),
    l('y', "yarn"),
    l('z', "zebra"),
    l('q', "queen"),
];

/// Two letters that make one sound together, and a word with that sound in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Team {
    pub text: &'static str,
    pub keyword: &'static str,
}

const fn team(text: &'static str, keyword: &'static str) -> Team {
    Team { text, keyword }
}

/// Taught once short words are going well. `th` is the quiet one, as in "moth".
pub const TEAMS: [Team; 4] = [
    team("sh", "ship"),
    team("ck", "duck"),
    team("ch", "chick"),
    team("th", "moth"),
];

pub fn is_team(text: &str) -> bool {
    TEAMS.iter().any(|t| t.text == text)
}

/// The word that pictures a letter or a team of letters.
pub fn pictured_by(target: &str) -> Option<&'static str> {
    let team = TEAMS.iter().find(|t| t.text == target);
    let letter = || LETTERS.iter().find(|l| target.chars().eq([l.ch]));
    team.map(|t| t.keyword)
        .or_else(|| letter().map(|l| l.keyword))
}

/// Letters that are easily mistaken for one another by shape or by sound.
/// They are never offered as alternatives while a letter is still new.
pub fn confusable(a: char, b: char) -> bool {
    const GROUPS: [&str; 9] = ["bdpq", "mn", "nhu", "ij", "ilj", "ckq", "vwy", "ei", "sz"];
    a != b && GROUPS.iter().any(|g| g.contains(a) && g.contains(b))
}

/// Capitals that are easily mistaken for one another, by their small letters. The
/// shapes differ from the small ones: "E" is like "F", but "e" is not like "f".
pub fn capitals_alike(a: char, b: char) -> bool {
    const GROUPS: [&str; 7] = ["ef", "mnw", "cgoqd", "bpr", "uvwy", "ijlt", "kxy"];
    a != b && GROUPS.iter().any(|g| g.contains(a) && g.contains(b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_letter_appears_once() {
        let mut all: Vec<char> = LETTERS.iter().map(|l| l.ch).collect();
        all.sort_unstable();
        assert_eq!(all, ('a'..='z').collect::<Vec<_>>());
    }

    #[test]
    fn keywords_start_with_their_letter() {
        for l in LETTERS.iter().filter(|l| l.ch != 'x') {
            assert!(l.keyword.starts_with(l.ch), "{}", l.keyword);
        }
    }

    #[test]
    fn letters_and_teams_have_pictures_but_words_do_not() {
        assert_eq!(pictured_by("m"), Some("moon"));
        assert_eq!(pictured_by("sh"), Some("ship"));
        assert_eq!(pictured_by("cat"), None);
        for t in TEAMS {
            assert!(t.keyword.contains(t.text), "{}", t.keyword);
        }
    }

    #[test]
    fn capitals_have_look_alikes_of_their_own() {
        assert!(capitals_alike('e', 'f') && !confusable('e', 'f'));
        assert!(!capitals_alike('b', 'd') && !capitals_alike('m', 'm'));
    }

    #[test]
    fn b_and_d_are_taught_far_apart() {
        let at = |c| LETTERS.iter().position(|l| l.ch == c).unwrap();
        assert!(at('b').abs_diff(at('d')) >= 5);
        assert!(confusable('b', 'd'));
        assert!(!confusable('b', 'b'));
    }
}
