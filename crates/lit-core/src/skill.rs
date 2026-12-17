//! The things a child can learn. One letter or word, in one direction.

use serde::{Deserialize, Serialize};

use crate::{letters::LETTERS, words::WORDS};

/// The stages of the path. Later stages open while earlier ones continue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Stage {
    Letters,
    Sounds,
    Blending,
    Words,
}

impl Stage {
    pub const ALL: [Stage; 4] = [Self::Letters, Self::Sounds, Self::Blending, Self::Words];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Kind {
    /// Hear a letter's name, tap the letter.
    FindLetter,
    /// See a letter, say its name.
    NameLetter,
    /// Hear a letter's name, draw it.
    DrawLetter,
    /// Hear a sound, tap the letter.
    FindSound,
    /// See a letter, say its sound.
    SaySound,
    /// Hear a sound, tap the picture that starts with it.
    FirstSound,
    /// Hear a stretched word, tap the picture.
    BlendWord,
    /// See a word, tap the picture.
    ReadWord,
    /// See a word, read it aloud.
    SayWord,
    /// Hear a word, build it from letters.
    SpellWord,
}

impl Kind {
    pub const ALL: [Kind; 10] = [
        Self::FindLetter,
        Self::NameLetter,
        Self::DrawLetter,
        Self::FindSound,
        Self::SaySound,
        Self::FirstSound,
        Self::BlendWord,
        Self::ReadWord,
        Self::SayWord,
        Self::SpellWord,
    ];

    /// Answered out loud, so someone has to be listening.
    pub fn spoken(self) -> bool {
        matches!(self, Self::NameLetter | Self::SaySound | Self::SayWord)
    }

    pub fn stage(self) -> Stage {
        match self {
            Self::FindLetter | Self::NameLetter | Self::DrawLetter => Stage::Letters,
            Self::FindSound | Self::SaySound | Self::FirstSound => Stage::Sounds,
            Self::BlendWord => Stage::Blending,
            Self::ReadWord | Self::SayWord | Self::SpellWord => Stage::Words,
        }
    }

    /// What must be settled, for the same letter or word, before this opens.
    fn follows(self) -> Option<Kind> {
        match self {
            Self::FindLetter | Self::BlendWord => None,
            Self::NameLetter | Self::DrawLetter | Self::FindSound => Some(Self::FindLetter),
            Self::SaySound | Self::FirstSound => Some(Self::FindSound),
            Self::ReadWord => Some(Self::BlendWord),
            Self::SayWord | Self::SpellWord => Some(Self::ReadWord),
        }
    }
}

/// `target` is a single letter or a whole word, depending on `kind`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Skill {
    pub kind: Kind,
    pub target: String,
}

impl Skill {
    pub fn new(kind: Kind, target: impl Into<String>) -> Self {
        Self {
            kind,
            target: target.into(),
        }
    }

    /// The letter this is about. For a word, its first letter.
    pub fn letter(&self) -> char {
        self.target.chars().next().unwrap_or_default()
    }

    /// Skills that must be settled before this one is taught.
    pub fn needs(&self) -> Vec<Skill> {
        match self.kind.follows() {
            Some(kind) => vec![Skill::new(kind, self.target.as_str())],
            None if self.kind == Kind::BlendWord => self
                .target
                .chars()
                .map(|c| Skill::new(Kind::FindSound, c))
                .collect(),
            None => Vec::new(),
        }
    }

    /// Every skill, with the furthest along first. Choosing new material in this
    /// order means known letters turn into words before more letters arrive.
    pub fn all() -> impl Iterator<Item = Skill> {
        let of = |kind: Kind| {
            let targets: Vec<String> = if kind.stage() >= Stage::Blending {
                WORDS.iter().map(|w| w.text.to_owned()).collect()
            } else {
                LETTERS.iter().map(|l| l.ch.to_string()).collect()
            };
            targets.into_iter().map(move |t| Skill::new(kind, t))
        };
        Kind::ALL
            .into_iter()
            .rev()
            .flat_map(of)
            .filter(|s| !(s.kind == Kind::FirstSound && s.target == "x"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_wait_for_all_their_sounds() {
        let needs = Skill::new(Kind::BlendWord, "man").needs();
        assert_eq!(needs.len(), 3);
        assert!(needs.iter().all(|s| s.kind == Kind::FindSound));
    }

    #[test]
    fn letters_come_before_anything_else() {
        let open: Vec<_> = Skill::all().filter(|s| s.needs().is_empty()).collect();
        assert_eq!(open.len(), 26);
        assert!(open.iter().all(|s| s.kind == Kind::FindLetter));
        assert_eq!(open[0].target, "m");
    }
}
