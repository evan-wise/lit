//! The things a child can learn. One letter or word, in one direction.

use serde::{Deserialize, Serialize};

use crate::{
    letters::{LETTERS, TEAMS, is_team},
    words::{self, LITTLE_WORDS, has_team, sounds},
};

/// The stages of the path. Later stages open while earlier ones continue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Stage {
    Letters,
    Sounds,
    /// The big letters, each beside the small one it goes with.
    Capitals,
    Blending,
    Words,
    /// Common words known by sight.
    LittleWords,
    /// `sh`, `ch`, `th` and `ck`, and words with them in.
    Teams,
}

impl Stage {
    pub const ALL: [Stage; 7] = [
        Self::Letters,
        Self::Sounds,
        Self::Capitals,
        Self::Blending,
        Self::Words,
        Self::LittleWords,
        Self::Teams,
    ];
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
    /// Hear a letter's name, tap the big letter.
    FindCapital,
    /// See a big letter, tap the small one.
    MatchCapital,
    /// Hear a little word, tap it.
    FindWord,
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
    pub const ALL: [Kind; 13] = [
        Self::FindLetter,
        Self::NameLetter,
        Self::DrawLetter,
        Self::FindSound,
        Self::SaySound,
        Self::FirstSound,
        Self::FindCapital,
        Self::MatchCapital,
        Self::FindWord,
        Self::BlendWord,
        Self::ReadWord,
        Self::SayWord,
        Self::SpellWord,
    ];

    /// Answered out loud, so someone has to be listening.
    pub fn spoken(self) -> bool {
        matches!(self, Self::NameLetter | Self::SaySound | Self::SayWord)
    }

    /// Where this is first met. For one skill, ask `Skill::stage`.
    fn stage(self) -> Stage {
        match self {
            Self::FindLetter | Self::NameLetter | Self::DrawLetter => Stage::Letters,
            Self::FindSound | Self::SaySound | Self::FirstSound => Stage::Sounds,
            Self::FindCapital | Self::MatchCapital => Stage::Capitals,
            Self::FindWord => Stage::LittleWords,
            Self::BlendWord => Stage::Blending,
            Self::ReadWord | Self::SayWord | Self::SpellWord => Stage::Words,
        }
    }

    /// What must be settled, for the same letter or word, before this opens.
    fn follows(self) -> Option<Kind> {
        match self {
            Self::FindLetter | Self::FindWord | Self::BlendWord => None,
            Self::NameLetter | Self::DrawLetter | Self::FindSound => Some(Self::FindLetter),
            Self::SaySound | Self::FirstSound => Some(Self::FindSound),
            // Only once the small letter is well known, by name and by sound.
            Self::FindCapital => Some(Self::FindSound),
            Self::MatchCapital => Some(Self::FindCapital),
            Self::ReadWord => Some(Self::BlendWord),
            Self::SayWord | Self::SpellWord => Some(Self::ReadWord),
        }
    }
}

/// `target` is a letter (a small one, even for a capital), a team of letters or a whole word, depending on `kind`.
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

    /// About a team of letters itself, not a word with one in it.
    pub fn is_team(&self) -> bool {
        is_team(&self.target)
    }

    /// Whether this is how the child first meets a letter, a capital, a team or a little word,
    /// so that it has to be shown before it is asked about.
    pub fn is_first_meeting(&self) -> bool {
        match self.kind {
            Kind::FindLetter | Kind::FindCapital | Kind::FindWord => true,
            Kind::FindSound => self.is_team(),
            _ => false,
        }
    }

    /// The letter this is about. For a word, its first letter.
    pub fn letter(&self) -> char {
        self.target.chars().next().unwrap_or_default()
    }

    /// What stands for the target, or for another choice, on the blocks to pick from.
    pub fn on_block(&self, choice: &str) -> String {
        match self.kind {
            Kind::FindCapital => choice.to_uppercase(),
            _ => choice.to_owned(),
        }
    }

    /// The target as it is shown once it is known: a capital beside its small letter.
    pub fn in_full(&self) -> String {
        match self.kind {
            Kind::FindCapital | Kind::MatchCapital => {
                format!("{}{}", self.target.to_uppercase(), self.target)
            }
            _ => self.target.clone(),
        }
    }

    pub fn stage(&self) -> Stage {
        match self.kind.stage() {
            Stage::LittleWords => Stage::LittleWords,
            _ if has_team(&self.target) => Stage::Teams,
            stage => stage,
        }
    }

    /// Skills that must be settled before this one is taught.
    pub fn needs(&self) -> Vec<Skill> {
        let find_sound = |s: &str| Skill::new(Kind::FindSound, s);
        match self.kind {
            // A team has no name of its own, but its letters are known apart.
            Kind::FindSound if self.is_team() => {
                let letters = self.target.split("").filter(|c| !c.is_empty());
                letters.map(find_sound).collect()
            }
            Kind::BlendWord => sounds(&self.target).into_iter().map(find_sound).collect(),
            kind => {
                let before = kind.follows().into_iter();
                before.map(|k| Skill::new(k, &*self.target)).collect()
            }
        }
    }

    /// Every skill, with the furthest along first. Choosing new material in this
    /// order means known letters turn into words before more letters arrive.
    pub fn all() -> impl Iterator<Item = Skill> {
        let of = |kind: Kind| {
            let letters = LETTERS.iter().map(|l| l.ch.to_string());
            let targets: Vec<String> = match kind {
                Kind::FindWord => LITTLE_WORDS.map(str::to_owned).to_vec(),
                Kind::FindSound | Kind::SaySound => {
                    letters.chain(TEAMS.map(|t| t.text.to_owned())).collect()
                }
                _ if kind.stage() < Stage::Blending => letters.collect(),
                _ => words::sounded_out().map(str::to_owned).collect(),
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
    fn teams_come_after_their_letters_and_before_their_words() {
        let sh = Skill::new(Kind::FindSound, "sh");
        let letters = ["s", "h"].map(|c| Skill::new(Kind::FindSound, c));
        assert_eq!(sh.needs(), letters);
        let ship = Skill::new(Kind::BlendWord, "ship");
        assert!(ship.needs().contains(&sh));
        assert_eq!(ship.needs().len(), 3);
        assert_eq!((sh.stage(), ship.stage()), (Stage::Teams, Stage::Teams));
        // "the" has a team in it, but is not sounded out.
        assert_eq!(
            Skill::new(Kind::FindWord, "the").stage(),
            Stage::LittleWords
        );
    }

    #[test]
    fn words_wait_for_all_their_sounds() {
        let needs = Skill::new(Kind::BlendWord, "man").needs();
        assert_eq!(needs.len(), 3);
        assert!(needs.iter().all(|s| s.kind == Kind::FindSound));
    }

    /// Apart from the little words, which wait for reading (`Progress::ready_for`).
    #[test]
    fn letters_come_before_anything_else() {
        let open: Vec<_> = Skill::all()
            .filter(|s| s.needs().is_empty() && s.kind != Kind::FindWord)
            .collect();
        assert_eq!(open.len(), 26);
        assert!(open.iter().all(|s| s.kind == Kind::FindLetter));
        assert_eq!(open[0].target, "m");
    }

    #[test]
    fn every_kind_has_the_right_things_to_teach() {
        let count = |kind| Skill::all().filter(|s| s.kind == kind).count();
        for (kind, n) in [
            (Kind::FindLetter, 26),
            (Kind::NameLetter, 26),
            (Kind::DrawLetter, 26),
            (Kind::FindSound, 30),
            (Kind::SaySound, 30),
            (Kind::FirstSound, 25), // Nothing starts with the sound of `x`.
            (Kind::FindCapital, 26),
            (Kind::MatchCapital, 26),
            (Kind::FindWord, 12),
            (Kind::BlendWord, 46),
            (Kind::ReadWord, 46),
            (Kind::SayWord, 46),
            (Kind::SpellWord, 46),
        ] {
            assert_eq!(count(kind), n, "{kind:?}");
        }
    }

    #[test]
    fn a_capital_waits_for_its_small_letter_and_shows_both() {
        let find = Skill::new(Kind::FindCapital, "m");
        let matching = Skill::new(Kind::MatchCapital, "m");
        assert_eq!(find.needs(), [Skill::new(Kind::FindSound, "m")]);
        assert_eq!(matching.needs(), std::slice::from_ref(&find));
        assert_eq!((&*find.on_block("n"), &*matching.on_block("n")), ("N", "n"));
        assert_eq!((&*find.in_full(), &*matching.in_full()), ("Mm", "Mm"));
        assert_eq!(Skill::new(Kind::FindSound, "sh").in_full(), "sh");
    }

    /// Nothing can need something that is never taught, or that comes later.
    #[test]
    fn everything_can_be_reached() {
        let all: Vec<Skill> = Skill::all().collect();
        for s in &all {
            for need in s.needs() {
                assert!(all.contains(&need), "{s:?} needs {need:?}");
                assert!(need.stage() <= s.stage(), "{s:?} needs {need:?}");
            }
        }
    }
}
