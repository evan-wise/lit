//! What the app says out loud. The clips themselves are listed in `clips.rs`.

use std::fmt;

use crate::{
    letters::pictured_by,
    skill::{Kind, Skill},
    stories::{plain, read_whole},
};

/// One thing to say. As text, it is the name of its clip.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Line {
    Prompt(Prompt),
    /// A letter's name, as in the alphabet song.
    Name(String),
    /// The sound of a letter or a team of letters.
    Sound(String),
    /// A whole word.
    Word(String),
    /// A word in slow motion.
    Slow(String),
    /// The title of the story with this id.
    Title(&'static str),
    /// A page of a story, counted from 1.
    Page(&'static str, usize),
}

impl fmt::Display for Line {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Prompt(p) => write!(f, "say_{}", p.name()),
            Self::Name(letter) => write!(f, "name_{letter}"),
            Self::Sound(target) => write!(f, "sound_{target}"),
            Self::Word(word) => write!(f, "word_{word}"),
            Self::Slow(word) => write!(f, "slow_{word}"),
            Self::Title(story) => write!(f, "title_{story}"),
            Self::Page(story, n) => write!(f, "page_{story}_{n}"),
        }
    }
}

impl From<Prompt> for Line {
    fn from(prompt: Prompt) -> Self {
        Self::Prompt(prompt)
    }
}

macro_rules! prompts {
    ($($prompt:ident $name:literal $text:literal,)*) => {
        /// The things that are always said in the same words.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Prompt { $($prompt),* }

        impl Prompt {
            pub const ALL: &[Prompt] = &[$(Self::$prompt),*];

            pub fn text(self) -> &'static str {
                match self { $(Self::$prompt => $text),* }
            }

            /// Names its clip, after `say_`.
            fn name(self) -> &'static str {
                match self { $(Self::$prompt => $name),* }
            }
        }
    };
}

// Those without a full stop run straight into another line: "Find", and then "m".
prompts! {
    Hello "hello" "Hello! I'm Wiz.",
    Colour "colour" "Which color do you like best?",
    Find "find" "Find",
    FindSound "find_sound" "Which letter says",
    Draw "draw" "Can you draw",
    NameIt "name_it" "What is this letter called?",
    SaySound "say_sound" "What sound does this make?",
    StartsWith "starts_with" "Which one starts with",
    Blend "blend" "Listen, and find the picture.",
    Read "read" "Read the word. Which picture is it?",
    ReadAloud "read_aloud" "Can you read this word out loud?",
    Spell "spell" "Can you build the word",
    ThisIs "this_is" "This is",
    ItSays "it_says" "It says",
    FindTeam "find_team" "Which letters say",
    TeamSays "team_says" "Together, these letters say",
    FindWord "find_word" "Find the word",
    WordIs "word_is" "This is the word",
    FindBig "find_big" "Find big",
    BigIs "big_is" "This is big",
    LittleIs "little_is" "And this is little",
    Match "match" "Which little letter goes with this big one?",
    Yes "yes" "Yes!",
    Great "great" "You did it!",
    TryAgain "try_again" "Try again.",
    Look "look" "Look, it's this one.",
    Story "story" "Can you read this one? Press a word if you need help.",
    TheEnd "the_end" "The end! You read a whole story!",
    Found "found" "Ooh! Look what I found!",
    NewPlace "new_place" "Wow! Look, a new place! Let's go!",
    Wear "wear" "What shall I wear?",
    Paint "paint" "Let's paint a picture!",
    Rest "rest" "Time for a rest. See you soon!",
    Done "done" "All done for today. See you tomorrow!",
}

/// What to say when asking.
pub fn prompt(skill: &Skill) -> Vec<Line> {
    let t = || skill.target.clone();
    let (opening, about) = match skill.kind {
        Kind::FindLetter => (Prompt::Find, Some(Line::Name(t()))),
        Kind::NameLetter => (Prompt::NameIt, None),
        Kind::DrawLetter => (Prompt::Draw, Some(Line::Name(t()))),
        Kind::FindSound if skill.is_team() => (Prompt::FindTeam, Some(Line::Sound(t()))),
        Kind::FindSound => (Prompt::FindSound, Some(Line::Sound(t()))),
        Kind::SaySound => (Prompt::SaySound, None),
        Kind::FirstSound => (Prompt::StartsWith, Some(Line::Sound(t()))),
        Kind::FindCapital => (Prompt::FindBig, Some(Line::Name(t()))),
        Kind::MatchCapital => (Prompt::Match, None),
        Kind::FindWord => (Prompt::FindWord, Some(Line::Word(t()))),
        Kind::BlendWord => (Prompt::Blend, Some(Line::Slow(t()))),
        Kind::ReadWord => (Prompt::Read, None),
        Kind::SayWord => (Prompt::ReadAloud, None),
        Kind::SpellWord => (Prompt::Spell, Some(Line::Word(t()))),
    };
    std::iter::once(opening.into()).chain(about).collect()
}

/// What to say once the answer is known, right or wrong.
pub fn answer(skill: &Skill) -> Vec<Line> {
    let t = || skill.target.clone();
    match skill.kind {
        Kind::FindLetter
        | Kind::NameLetter
        | Kind::DrawLetter
        | Kind::FindCapital
        | Kind::MatchCapital => vec![Line::Name(t())],
        Kind::FindSound | Kind::SaySound => vec![Line::Sound(t())],
        Kind::FirstSound => sound_and_picture(&skill.target),
        Kind::FindWord => vec![Line::Word(t())],
        Kind::BlendWord | Kind::ReadWord | Kind::SayWord | Kind::SpellWord => {
            vec![Line::Slow(t()), Line::Word(t())]
        }
    }
}

/// What to say when showing a new letter, capital, team or little word, before any question.
pub fn introduction(skill: &Skill) -> Vec<Line> {
    let t = || skill.target.clone();
    let mut lines = if skill.kind == Kind::FindWord {
        return vec![Prompt::WordIs.into(), Line::Word(t())];
    } else if skill.kind == Kind::FindCapital {
        return vec![
            Prompt::BigIs.into(),
            Line::Name(t()),
            Prompt::LittleIs.into(),
            Line::Name(t()),
        ];
    } else if skill.is_team() {
        vec![Prompt::TeamSays.into()]
    } else {
        vec![
            Prompt::ThisIs.into(),
            Line::Name(t()),
            Prompt::ItSays.into(),
        ]
    };
    lines.extend(sound_and_picture(&skill.target));
    lines
}

/// The sound of a letter or team, and the word that pictures it.
fn sound_and_picture(target: &str) -> Vec<Line> {
    let word = pictured_by(target).map(|w| Line::Word(w.to_owned()));
    std::iter::once(Line::Sound(target.to_owned()))
        .chain(word)
        .collect()
}

/// How to say one word of a story: stretched and then whole, or just whole if it
/// cannot be sounded out.
pub fn saying(word: &str) -> Vec<Line> {
    let word = plain(word);
    let slow = (!read_whole(&word)).then(|| Line::Slow(word.clone()));
    slow.into_iter().chain([Line::Word(word)]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn said(lines: &[Line]) -> String {
        let names: Vec<String> = lines.iter().map(Line::to_string).collect();
        names.join(" ")
    }

    #[test]
    fn each_question_is_asked_and_answered_in_words() {
        for (kind, target, asked, answered) in [
            (Kind::FindLetter, "m", "say_find name_m", "name_m"),
            (Kind::NameLetter, "m", "say_name_it", "name_m"),
            (Kind::DrawLetter, "m", "say_draw name_m", "name_m"),
            (Kind::FindSound, "m", "say_find_sound sound_m", "sound_m"),
            (Kind::FindSound, "sh", "say_find_team sound_sh", "sound_sh"),
            (Kind::SaySound, "m", "say_say_sound", "sound_m"),
            (
                Kind::FirstSound,
                "m",
                "say_starts_with sound_m",
                "sound_m word_moon",
            ),
            (Kind::FindCapital, "m", "say_find_big name_m", "name_m"),
            (Kind::MatchCapital, "m", "say_match", "name_m"),
            (Kind::FindWord, "the", "say_find_word word_the", "word_the"),
            (
                Kind::BlendWord,
                "cat",
                "say_blend slow_cat",
                "slow_cat word_cat",
            ),
            (Kind::ReadWord, "cat", "say_read", "slow_cat word_cat"),
            (Kind::SayWord, "cat", "say_read_aloud", "slow_cat word_cat"),
            (
                Kind::SpellWord,
                "cat",
                "say_spell word_cat",
                "slow_cat word_cat",
            ),
        ] {
            let skill = Skill::new(kind, target);
            assert_eq!(said(&prompt(&skill)), asked, "{skill:?}");
            assert_eq!(said(&answer(&skill)), answered, "{skill:?}");
        }
    }

    #[test]
    fn questions_do_not_say_their_answer() {
        for skill in Skill::all() {
            let hidden = match skill.kind {
                Kind::NameLetter
                | Kind::SaySound
                | Kind::MatchCapital
                | Kind::ReadWord
                | Kind::SayWord => true,
                Kind::BlendWord => false,
                _ => continue,
            };
            let t = &skill.target;
            let asked = prompt(&skill);
            assert!(!asked.contains(&Line::Word(t.clone())), "{skill:?}");
            assert!(!hidden || asked.len() == 1, "{skill:?}: {asked:?}");
        }
    }

    #[test]
    fn new_things_are_introduced_by_name_sound_and_word() {
        for (kind, target, wanted) in [
            (
                Kind::FindLetter,
                "m",
                "say_this_is name_m say_it_says sound_m word_moon",
            ),
            (Kind::FindSound, "sh", "say_team_says sound_sh word_ship"),
            (
                Kind::FindCapital,
                "m",
                "say_big_is name_m say_little_is name_m",
            ),
            (Kind::FindWord, "the", "say_word_is word_the"),
        ] {
            assert_eq!(said(&introduction(&Skill::new(kind, target))), wanted);
        }
    }

    #[test]
    fn a_pressed_word_is_stretched_and_then_said() {
        assert_eq!(said(&saying("Mug.")), "slow_mug word_mug");
        assert_eq!(said(&saying("The")), "word_the", "not one to sound out");
    }
}
