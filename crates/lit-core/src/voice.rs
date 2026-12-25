//! Everything the app says out loud, one clip at a time: its name, its words and
//! how to say them. The one list of clips: the recorder in the app, the offline
//! copy and the placeholder generator (`scripts/voice`) all read it.

use std::collections::BTreeSet;

use crate::{
    letters::{self, LETTERS, TEAMS, is_team},
    skill::{Kind, Skill},
    stories::{self, STORIES, TAUGHT_WHOLE},
    words::{self, LITTLE_WORDS, TEAM_WORDS, WORDS},
};

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Clip {
    /// Names its file, and is what `say` is given.
    pub name: String,
    pub group: &'static str,
    pub text: String,
    /// How to say it.
    pub hint: String,
}

/// The instructions. Each clip is called `say_` and the name here.
const PROMPTS: [(&str, &str); 26] = [
    ("hello", "Hello! I'm Wiz."),
    ("colour", "Which color do you like best?"),
    ("find", "Find"),
    ("find_sound", "Which letter says"),
    ("draw", "Can you draw"),
    ("name_it", "What is this letter called?"),
    ("say_sound", "What sound does this make?"),
    ("starts_with", "Which one starts with"),
    ("blend", "Listen, and find the picture."),
    ("read", "Read the word. Which picture is it?"),
    ("read_aloud", "Can you read this word out loud?"),
    ("spell", "Can you build the word"),
    ("this_is", "This is"),
    ("it_says", "It says"),
    ("find_team", "Which letters say"),
    ("team_says", "Together, these letters say"),
    ("find_word", "Find the word"),
    ("word_is", "This is the word"),
    ("yes", "Yes!"),
    ("great", "You did it!"),
    ("try_again", "Try again."),
    ("look", "Look, it's this one."),
    (
        "story",
        "Can you read this one? Press a word if you need help.",
    ),
    ("the_end", "The end! You read a whole story!"),
    ("rest", "Time for a rest. See you soon!"),
    ("done", "All done for today. See you tomorrow!"),
];

const HOLD: &str = "Hold it for about a second.";
const SHORT: &str = "Very short. No “uh” after it.";

/// How to say a letter's sound without turning it into a syllable.
fn sound_hint(ch: char) -> String {
    let how = match ch {
        'b' => "Very short. Let go before it turns into “buh”.",
        'd' => "Very short. Let go before it turns into “duh”.",
        'g' => "Very short. Let go before it turns into “guh”.",
        'j' => "Very short. Let go before it turns into “juh”.",
        'c' | 'k' => SHORT,
        'h' => "Just breath, no voice.",
        'm' => "Lips closed. Hold it for about a second.",
        'p' => "Just a puff of air. No “uh” after it.",
        'q' => "“kw”, short.",
        'r' => "“rrr”, not “er” or “ruh”. Hold it for about a second.",
        't' => "Just a tap of air. No “uh” after it.",
        'w' => "Round lips, short. Not “wuh”.",
        'x' => "“ks”, short.",
        'y' => "Short. Not “yuh”.",
        _ => HOLD,
    };
    let place = if ch == 'x' { "at the end of" } else { "in" };
    let keyword = letters::keyword(ch);
    format!("The sound, as {place} {keyword}. {how}")
}

fn team_hint(team: &str) -> String {
    let how = match team {
        "sh" => "Quiet, as if hushing a baby. Hold it for about a second.",
        "ch" => "Very short, like a sneeze. No “uh” after it.",
        "th" => "Quiet, tongue between the teeth. Hold it for about a second.",
        _ => SHORT,
    };
    let keyword = letters::pictured_by(team).unwrap_or_default();
    format!("The one sound they make together, as in {keyword}. {how}")
}

fn clip(
    group: &'static str,
    name: String,
    text: impl Into<String>,
    hint: impl Into<String>,
) -> Clip {
    Clip {
        name,
        group,
        text: text.into(),
        hint: hint.into(),
    }
}

fn whole(group: &'static str, word: &str) -> Clip {
    let hint = match word {
        "a" => "As in “a cat”, not the letter's name.",
        "the" => "As in “the cat”.",
        _ => "Clear and natural, a little slow.",
    };
    clip(group, format!("word_{word}"), word, hint)
}

fn stretched(group: &'static str, word: &str) -> Clip {
    let parts = words::sounds(word);
    clip(
        group,
        format!("slow_{word}"),
        parts.join(" - "),
        format!("Say “{word}” in slow motion. Run the sounds together if you can."),
    )
}

/// Every clip, in the order that is easiest to record: whole sentences to warm up,
/// and the letter sounds, which take the most care, last.
pub fn clips() -> Vec<Clip> {
    let prompts = PROMPTS.iter().map(|(name, text)| {
        // Some run straight into another clip, such as "Find" and then "m".
        let hint = if text.ends_with(['.', '!', '?']) {
            "Warm and unhurried."
        } else {
            "A letter or word follows this, so keep your voice up at the end."
        };
        clip("Instructions", format!("say_{name}"), *text, hint)
    });

    let taught: BTreeSet<&str> = WORDS
        .iter()
        .chain(&TEAM_WORDS)
        .map(|w| w.text)
        .chain(LITTLE_WORDS)
        .chain(LETTERS.iter().map(|l| l.keyword))
        .collect();
    let in_stories: BTreeSet<String> = STORIES.iter().flat_map(stories::words).collect();
    let only_whole = |w: &String| !taught.contains(w.as_str());
    let sounded_out = || WORDS.iter().chain(&TEAM_WORDS).map(|w| w.text);
    let only_stretched = |w: &&String| {
        !TAUGHT_WHOLE.contains(&w.as_str()) && !sounded_out().any(|t| t == w.as_str())
    };

    let tales = STORIES.iter().flat_map(|s| {
        let title = clip(
            "Stories",
            format!("title_{}", s.id),
            s.title,
            "The name of the story.",
        );
        let pages = s.pages.iter().zip(1..).map(|(text, n)| {
            let name = format!("page_{}_{n}", s.id);
            clip(
                "Stories",
                name,
                *text,
                "Read it to a child: slow and full of fun.",
            )
        });
        std::iter::once(title).chain(pages)
    });
    let alphabet = || 'a'..='z';

    prompts
        .chain(taught.iter().map(|w| whole("Words", w)))
        .chain(sounded_out().map(|w| stretched("Stretched words", w)))
        .chain(tales)
        .chain(
            in_stories
                .iter()
                .filter(|w| only_whole(w))
                .map(|w| whole("Story words", w)),
        )
        .chain(
            in_stories
                .iter()
                .filter(only_stretched)
                .map(|w| stretched("Stretched story words", w)),
        )
        .chain(alphabet().map(|c| {
            clip(
                "Letter names",
                format!("name_{c}"),
                c.to_ascii_uppercase(),
                "The letter's name, as in the alphabet song.",
            )
        }))
        .chain(alphabet().map(|c| clip("Letter sounds", format!("sound_{c}"), c, sound_hint(c))))
        .chain(TEAMS.iter().map(|t| {
            let name = format!("sound_{}", t.text);
            clip("Letter sounds", name, t.text, team_hint(t.text))
        }))
        .collect()
}

/// What to say when asking.
pub fn prompt(skill: &Skill) -> Vec<String> {
    let t = &skill.target;
    let clips: &[&str] = match skill.kind {
        Kind::FindLetter => &["say_find", &format!("name_{t}")],
        Kind::NameLetter => &["say_name_it"],
        Kind::DrawLetter => &["say_draw", &format!("name_{t}")],
        Kind::FindSound if is_team(t) => &["say_find_team", &format!("sound_{t}")],
        Kind::FindWord => &["say_find_word", &format!("word_{t}")],
        Kind::FindSound => &["say_find_sound", &format!("sound_{t}")],
        Kind::SaySound => &["say_say_sound"],
        Kind::FirstSound => &["say_starts_with", &format!("sound_{t}")],
        Kind::BlendWord => &["say_blend", &format!("slow_{t}")],
        Kind::ReadWord => &["say_read"],
        Kind::SayWord => &["say_read_aloud"],
        Kind::SpellWord => &["say_spell", &format!("word_{t}")],
    };
    clips.iter().map(|&c| c.to_owned()).collect()
}

/// What to say once the answer is known, right or wrong.
pub fn answer(skill: &Skill) -> Vec<String> {
    let t = &skill.target;
    match skill.kind {
        Kind::FindLetter | Kind::NameLetter | Kind::DrawLetter => vec![format!("name_{t}")],
        Kind::FindSound | Kind::SaySound => vec![format!("sound_{t}")],
        Kind::FirstSound => vec![
            format!("sound_{t}"),
            format!("word_{}", letters::keyword(skill.letter())),
        ],
        Kind::FindWord => vec![format!("word_{t}")],
        Kind::BlendWord | Kind::ReadWord | Kind::SayWord | Kind::SpellWord => {
            vec![format!("slow_{t}"), format!("word_{t}")]
        }
    }
}

/// What to say when showing a new letter, team or little word, before any question.
pub fn introduction(skill: &Skill) -> Vec<String> {
    let t = &skill.target;
    if skill.kind == Kind::FindWord {
        return vec!["say_word_is".to_owned(), format!("word_{t}")];
    }
    if let Some(keyword) = letters::pictured_by(t).filter(|_| is_team(t)) {
        return vec![
            "say_team_says".to_owned(),
            format!("sound_{t}"),
            format!("word_{keyword}"),
        ];
    }
    vec![
        "say_this_is".to_owned(),
        format!("name_{t}"),
        "say_it_says".to_owned(),
        format!("sound_{t}"),
        format!("word_{}", letters::keyword(skill.letter())),
    ]
}

/// Where to go after recording clip `at`: the next one still missing, going back
/// round to the start, or nowhere once all are done.
pub fn next_missing(clips: &[Clip], at: usize, done: impl Fn(&str) -> bool) -> Option<usize> {
    (at + 1..clips.len())
        .chain(0..clips.len())
        .find(|&i| !done(&clips[i].name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_is_a_built_in_clip_for_each_and_no_others() {
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../lit-app/assets/voice");
        let files: BTreeSet<String> = std::fs::read_dir(folder)
            .unwrap()
            .map(|f| f.unwrap().file_name().into_string().unwrap())
            .collect();
        let clips = clips();
        let wanted: BTreeSet<String> = clips.iter().map(|c| format!("{}.mp3", c.name)).collect();
        assert_eq!(wanted.len(), clips.len(), "a name is used twice");
        assert_eq!(wanted, files);
    }

    #[test]
    fn stories_can_say_every_word() {
        let names: BTreeSet<String> = clips().into_iter().map(|c| c.name).collect();
        for word in STORIES.iter().flat_map(stories::words) {
            for clip in stories::saying(&word) {
                assert!(names.contains(&clip), "{clip}");
            }
        }
    }

    #[test]
    fn every_exercise_has_its_clips() {
        let names: BTreeSet<String> = clips().into_iter().map(|c| c.name).collect();
        for skill in Skill::all() {
            let mut said = prompt(&skill);
            said.extend(answer(&skill));
            if skill.kind == Kind::FindLetter
                || skill.kind == Kind::FindWord
                || is_team(&skill.target)
            {
                said.extend(introduction(&skill));
            }
            for clip in said {
                assert!(names.contains(&clip), "{clip} for {skill:?}");
            }
        }
    }

    /// Clips that the screens ask for by name, such as "say_rest".
    #[test]
    fn the_app_only_says_prompts_there_are() {
        fn source(folder: &std::path::Path) -> String {
            std::fs::read_dir(folder)
                .unwrap()
                .map(|f| f.unwrap().path())
                .map(|p| match p.is_dir() {
                    true => source(&p),
                    false => std::fs::read_to_string(p).unwrap(),
                })
                .collect()
        }
        let app = source(concat!(env!("CARGO_MANIFEST_DIR"), "/../lit-app/src").as_ref());
        let mut said = 0;
        for part in app.split("\"say_").skip(1) {
            let name = part.split('"').next().unwrap();
            assert!(PROMPTS.iter().any(|(n, _)| *n == name), "say_{name}");
            said += 1;
        }
        assert!(said > 8, "the app no longer names its prompts this way");
    }

    #[test]
    fn groups_are_not_split_up() {
        let mut groups: Vec<_> = clips().iter().map(|c| c.group).collect();
        groups.dedup();
        assert_eq!(groups.len(), groups.iter().collect::<BTreeSet<_>>().len());
    }

    #[test]
    fn letter_sounds_come_with_advice() {
        assert_eq!(
            sound_hint('x'),
            "The sound, as at the end of fox. “ks”, short."
        );
        assert_eq!(
            sound_hint('b'),
            "The sound, as in bear. Very short. Let go before it turns into “buh”."
        );
    }

    #[test]
    fn recording_moves_on_to_what_is_missing() {
        let clips = &clips()[..4];
        let next = |at, done: &[usize]| {
            next_missing(clips, at, |name| {
                done.iter().any(|&i| clips[i].name == name)
            })
        };
        assert_eq!(next(0, &[0]), Some(1));
        assert_eq!(next(0, &[0, 1]), Some(2));
        assert_eq!(next(2, &[0]), Some(3));
        assert_eq!(next(3, &[1, 2, 3]), Some(0), "back round to the start");
        assert_eq!(next(3, &[0, 1, 2, 3]), None);
    }

    /// What is said for each kind of question, before and after it.
    #[test]
    fn each_question_is_asked_and_answered_in_words() {
        let said = |clips: Vec<String>| clips.join(" ");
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
            assert_eq!(said(prompt(&skill)), asked, "{skill:?}");
            assert_eq!(said(answer(&skill)), answered, "{skill:?}");
        }
    }

    /// A question must not give its own answer away.
    #[test]
    fn questions_do_not_say_their_answer() {
        for skill in Skill::all() {
            let hidden = match skill.kind {
                Kind::NameLetter | Kind::SaySound | Kind::ReadWord | Kind::SayWord => true,
                Kind::BlendWord => false,
                _ => continue,
            };
            let t = &skill.target;
            let asked = prompt(&skill);
            assert!(!asked.contains(&format!("word_{t}")), "{skill:?}");
            assert!(!hidden || asked.len() == 1, "{skill:?}: {asked:?}");
        }
    }

    #[test]
    fn new_things_are_introduced_by_name_sound_and_word() {
        for (kind, target, said) in [
            (
                Kind::FindLetter,
                "m",
                "say_this_is name_m say_it_says sound_m word_moon",
            ),
            (Kind::FindSound, "sh", "say_team_says sound_sh word_ship"),
            (Kind::FindWord, "the", "say_word_is word_the"),
        ] {
            assert_eq!(introduction(&Skill::new(kind, target)).join(" "), said);
        }
    }

    /// Letters whose sound cannot be held, or is easily said wrong, say so.
    #[test]
    fn short_sounds_are_not_to_be_held() {
        let clips = clips();
        let hint = |name: &str| &clips.iter().find(|c| c.name == name).unwrap().hint;
        for letter in "bcdghjkpqtwxy".chars() {
            let hint = hint(&format!("sound_{letter}"));
            assert!(!hint.contains("Hold it"), "{letter}: {hint}");
        }
        for letter in "aefilmnorsuvz".chars() {
            let hint = hint(&format!("sound_{letter}"));
            assert!(hint.contains("Hold it"), "{letter}: {hint}");
        }
        for (letter, trap) in [
            ('b', "buh"),
            ('d', "duh"),
            ('g', "guh"),
            ('j', "juh"),
            ('w', "wuh"),
            ('y', "yuh"),
            ('r', "ruh"),
        ] {
            let hint = hint(&format!("sound_{letter}"));
            assert!(hint.contains(trap), "{letter}: {hint}");
        }
        for (team, how) in [
            ("sh", "hushing"),
            ("ch", "sneeze"),
            ("th", "tongue"),
            ("ck", "Very short"),
        ] {
            let hint = hint(&format!("sound_{team}"));
            assert!(
                hint.contains(how) && hint.contains(letters::pictured_by(team).unwrap()),
                "{team}: {hint}"
            );
        }
        assert!(hint("word_a").contains("a cat") && hint("word_the").contains("the cat"));
        assert!(hint("say_find").contains("follows") && !hint("say_hello").contains("follows"));
    }
}
