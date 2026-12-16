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

pub fn find(ch: char) -> Option<&'static Letter> {
    LETTERS.iter().find(|l| l.ch == ch)
}

/// How a speech recogniser may write down a child saying the letter's name.
pub fn heard_as(ch: char) -> &'static [&'static str] {
    match ch {
        'a' => &["a", "hey", "eh"],
        'b' => &["b", "be", "bee"],
        'c' => &["c", "see", "sea"],
        'd' => &["d", "dee"],
        'e' => &["e", "he"],
        'f' => &["f", "ef", "eff"],
        'g' => &["g", "gee"],
        'h' => &["h", "age", "aitch"],
        'i' => &["i", "eye", "hi"],
        'j' => &["j", "jay"],
        'k' => &["k", "kay", "okay", "ok"],
        'l' => &["l", "el", "ell"],
        'm' => &["m", "em", "um"],
        'n' => &["n", "en", "and", "in"],
        'o' => &["o", "oh"],
        'p' => &["p", "pee", "pea"],
        'q' => &["q", "cue", "queue"],
        'r' => &["r", "are", "our"],
        's' => &["s", "es", "ess", "yes"],
        't' => &["t", "tea", "tee"],
        'u' => &["u", "you"],
        'v' => &["v", "vee", "we"],
        'w' => &["w", "double u", "double you"],
        'x' => &["x", "ex", "eggs"],
        'y' => &["y", "why"],
        'z' => &["z", "zee", "zed", "said"],
        _ => &[],
    }
}

/// Letters that are easily mistaken for one another by shape or by sound.
/// They are never offered as alternatives while a letter is still new.
pub fn confusable(a: char, b: char) -> bool {
    const GROUPS: [&str; 9] = ["bdpq", "mn", "nhu", "ij", "ilj", "ckq", "vwy", "ei", "sz"];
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
    fn nothing_heard_could_be_two_letters() {
        for a in LETTERS {
            for b in LETTERS.iter().filter(|b| b.ch != a.ch) {
                for w in heard_as(a.ch) {
                    assert!(!heard_as(b.ch).contains(w), "{w}");
                }
            }
        }
    }

    #[test]
    fn keywords_start_with_their_letter() {
        for l in LETTERS.iter().filter(|l| l.ch != 'x') {
            assert!(l.keyword.starts_with(l.ch), "{}", l.keyword);
        }
    }

    #[test]
    fn b_and_d_are_taught_far_apart() {
        let at = |c| LETTERS.iter().position(|l| l.ch == c).unwrap();
        assert!(at('b').abs_diff(at('d')) >= 5);
        assert!(confusable('b', 'd'));
        assert!(!confusable('b', 'b'));
    }
}
