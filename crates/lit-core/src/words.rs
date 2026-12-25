//! Words that can be sounded out and shown as a picture, and little words that are
//! learned by sight.

use crate::letters::is_team;

/// Every letter makes its usual sound (`x` as in "fox"), and can be drawn as something a small
/// child can name without help. Ordered roughly by when its letters are taught.
pub const WORDS: [&str; 36] = [
    "man", "ant", "pin", "dog", "cat", "pig", "fan", "map", "mop", "pot", "pan", "sun", "nut",
    "cup", "hat", "log", "bug", "bus", "bat", "tub", "bag", "rat", "rug", "bed", "red", "leg",
    "hen", "net", "jam", "jug", "jet", "van", "web", "wig", "fox", "box",
];

/// Words with a team of letters in them, for once short words are going well.
pub const TEAM_WORDS: [&str; 10] = [
    "ship", "fish", "dish", "duck", "sock", "lock", "chick", "chin", "moth", "path",
];

/// Every word that is sounded out, in the order they are taught.
pub fn sounded_out() -> impl Iterator<Item = &'static str> {
    WORDS.into_iter().chain(TEAM_WORDS)
}

/// Common words that cannot be sounded out yet, so they are learned by sight. The
/// ones the stories use come first.
pub const LITTLE_WORDS: [&str; 12] = [
    "the", "is", "he", "has", "to", "she", "we", "go", "was", "you", "my", "said",
];

/// Pictures too alike to offer together.
const LOOK_ALIKE: [&[&str]; 4] = [
    &["cup", "jug"],
    &["bus", "van"],
    &["hen", "duck", "chick"],
    &["map", "rug"],
];

pub fn look_alike(a: &str, b: &str) -> bool {
    LOOK_ALIKE.iter().any(|g| g.contains(&a) && g.contains(&b))
}

/// A word split into the letters, and teams of letters, that each make one sound:
/// `sh`, `i`, `p`.
pub fn sounds(word: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = word;
    while !rest.is_empty() {
        let long = rest.get(..2).is_some_and(is_team);
        let one = rest.chars().next().map_or(0, char::len_utf8);
        let (sound, after) = rest.split_at(if long { 2 } else { one });
        out.push(sound);
        rest = after;
    }
    out
}

/// Whether a team of letters is in this word, or is all of it.
pub fn has_team(text: &str) -> bool {
    sounds(text).into_iter().any(is_team)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::letters;

    #[test]
    fn teams_make_one_sound() {
        assert_eq!(sounds("ship"), ["sh", "i", "p"]);
        assert_eq!(sounds("chick"), ["ch", "i", "ck"]);
        assert_eq!(sounds("cat"), ["c", "a", "t"]);
        assert!(TEAM_WORDS.iter().all(|w| has_team(w)));
        assert!(!WORDS.iter().any(|w| has_team(w)));
    }

    #[test]
    fn team_words_have_three_different_sounds() {
        for w in TEAM_WORDS {
            let s = sounds(w);
            assert_eq!(s.len(), 3, "{w}");
            assert!(s[0] != s[1] && s[1] != s[2] && s[0] != s[2], "{w}");
        }
    }

    #[test]
    fn words_are_three_known_letters() {
        for w in WORDS {
            assert_eq!(w.len(), 3, "{w}");
            assert!(w.chars().all(|c| letters::find(c).is_some()));
            // The spelling exercise uses up one tile per letter.
            let [a, b, c] = w.as_bytes() else {
                unreachable!()
            };
            assert!(a != b && b != c && a != c, "{w}");
        }
    }
}
