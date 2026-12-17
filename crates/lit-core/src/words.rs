//! Three-letter words that can be sounded out and shown as a picture.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Word {
    pub text: &'static str,
}

const fn w(text: &'static str) -> Word {
    Word { text }
}

/// Every letter makes its usual sound (`x` as in "fox"), and can be drawn as something a small
/// child can name without help. Ordered roughly by when its letters are taught.
pub const WORDS: [Word; 24] = [
    w("man"),
    w("ant"),
    w("pin"),
    w("dog"),
    w("cat"),
    w("pig"),
    w("fan"),
    w("map"),
    w("mop"),
    w("pot"),
    w("pan"),
    w("sun"),
    w("nut"),
    w("cup"),
    w("hat"),
    w("log"),
    w("bug"),
    w("bus"),
    w("bat"),
    w("bed"),
    w("red"),
    w("leg"),
    w("web"),
    w("fox"),
];

/// How a speech recogniser may write down a child reading the word aloud. The
/// word itself comes first.
pub fn heard_as(word: &str) -> Vec<&str> {
    let also = match word {
        "ant" => "aunt",
        "red" => "read",
        "sun" => "son",
        _ => return vec![word],
    };
    vec![word, also]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::letters;

    #[test]
    fn words_are_three_known_letters() {
        for w in WORDS {
            assert_eq!(w.text.len(), 3, "{}", w.text);
            assert!(w.text.chars().all(|c| letters::find(c).is_some()));
            // The spelling exercise uses up one tile per letter.
            let [a, b, c] = w.text.as_bytes() else {
                unreachable!()
            };
            assert!(a != b && b != c && a != c, "{}", w.text);
        }
    }
}
