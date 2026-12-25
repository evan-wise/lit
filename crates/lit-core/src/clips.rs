//! Every voice clip: its name, its words and how to say them. The one list of
//! clips: the recorder in the app, the offline copy and the placeholder generator
//! (`scripts/voice`) all read it.

use std::collections::BTreeSet;

use crate::{
    letters::{LETTERS, TEAMS, is_team, pictured_by},
    stories::{self, STORIES, Story, TAUGHT_WHOLE},
    voice::{Line, Prompt},
    words::{self, LITTLE_WORDS},
};

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Clip {
    /// The `Line` it is for, as text. Also names its file.
    pub name: String,
    pub group: &'static str,
    pub text: String,
    /// How to say it.
    pub hint: String,
}

fn clip(
    group: &'static str,
    line: impl Into<Line>,
    text: impl Into<String>,
    hint: impl Into<String>,
) -> Clip {
    Clip {
        name: line.into().to_string(),
        group,
        text: text.into(),
        hint: hint.into(),
    }
}

/// Every clip, in the order that is easiest to record: whole sentences to warm up,
/// and the letter sounds, which take the most care, last.
pub fn clips() -> Vec<Clip> {
    let taught: BTreeSet<&str> = words::sounded_out()
        .chain(LITTLE_WORDS)
        .chain(LETTERS.iter().map(|l| l.keyword))
        .collect();
    let in_stories: BTreeSet<String> = STORIES.iter().flat_map(stories::words).collect();
    let in_stories = || in_stories.iter().map(String::as_str);
    let only_whole = in_stories().filter(|w| !taught.contains(w));
    let only_stretched = in_stories()
        .filter(|w| !TAUGHT_WHOLE.contains(w) && !words::sounded_out().any(|t| t == *w));
    let alphabet = || ('a'..='z').map(String::from);
    let teams = TEAMS.iter().map(|t| t.text.to_owned());

    let all = Prompt::ALL.iter().map(|&p| instruction(p));
    all.chain(taught.iter().map(|w| whole("Words", w)))
        .chain(words::sounded_out().map(|w| stretched("Stretched words", w)))
        .chain(STORIES.iter().flat_map(told))
        .chain(only_whole.map(|w| whole("Story words", w)))
        .chain(only_stretched.map(|w| stretched("Stretched story words", w)))
        .chain(alphabet().map(|c| {
            let text = c.to_uppercase();
            let hint = "The letter's name, as in the alphabet song.";
            clip("Letter names", Line::Name(c), text, hint)
        }))
        .chain(alphabet().chain(teams).map(|t| {
            let hint = sound_hint(&t);
            clip("Letter sounds", Line::Sound(t.clone()), t, hint)
        }))
        .collect()
}

fn instruction(prompt: Prompt) -> Clip {
    let text = prompt.text();
    let hint = if text.ends_with(['.', '!', '?']) {
        "Warm and unhurried."
    } else {
        "A letter or word follows this, so keep your voice up at the end."
    };
    clip("Instructions", prompt, text, hint)
}

fn whole(group: &'static str, word: &str) -> Clip {
    let hint = match word {
        "a" => "As in “a cat”, not the letter's name.",
        "the" => "As in “the cat”.",
        _ => "Clear and natural, a little slow.",
    };
    clip(group, Line::Word(word.to_owned()), word, hint)
}

fn stretched(group: &'static str, word: &str) -> Clip {
    let parts = words::sounds(word).join(" - ");
    let hint = format!("Say “{word}” in slow motion. Run the sounds together if you can.");
    clip(group, Line::Slow(word.to_owned()), parts, hint)
}

/// The title and pages of a story.
fn told(story: &'static Story) -> impl Iterator<Item = Clip> {
    let title = Line::Title(story.id);
    let pages = story.pages.iter().zip(1..).map(|(text, n)| {
        let hint = "Read it to a child: slow and full of fun.";
        clip("Stories", Line::Page(story.id, n), *text, hint)
    });
    std::iter::once(clip(
        "Stories",
        title,
        story.title,
        "The name of the story.",
    ))
    .chain(pages)
}

/// How to say the sound of a letter or team without turning it into a syllable.
fn sound_hint(target: &str) -> String {
    let how = match target {
        "b" => "Very short. Let go before it turns into “buh”.",
        "d" => "Very short. Let go before it turns into “duh”.",
        "g" => "Very short. Let go before it turns into “guh”.",
        "j" => "Very short. Let go before it turns into “juh”.",
        "c" | "k" | "ck" => "Very short. No “uh” after it.",
        "h" => "Just breath, no voice.",
        "m" => "Lips closed. Hold it for about a second.",
        "p" => "Just a puff of air. No “uh” after it.",
        "q" => "“kw”, short.",
        "r" => "“rrr”, not “er” or “ruh”. Hold it for about a second.",
        "t" => "Just a tap of air. No “uh” after it.",
        "w" => "Round lips, short. Not “wuh”.",
        "x" => "“ks”, short.",
        "y" => "Short. Not “yuh”.",
        "sh" => "Quiet, as if hushing a baby. Hold it for about a second.",
        "ch" => "Very short, like a sneeze. No “uh” after it.",
        "th" => "Quiet, tongue between the teeth. Hold it for about a second.",
        _ => "Hold it for about a second.",
    };
    let place = match target {
        "x" => "The sound, as at the end of",
        team if is_team(team) => "The one sound they make together, as in",
        _ => "The sound, as in",
    };
    let keyword = pictured_by(target).unwrap_or_default();
    format!("{place} {keyword}. {how}")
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
    use crate::{skill::Skill, voice};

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
            for clip in voice::saying(&word) {
                assert!(names.contains(&clip.to_string()), "{clip}");
            }
        }
    }

    #[test]
    fn every_exercise_has_its_clips() {
        let names: BTreeSet<String> = clips().into_iter().map(|c| c.name).collect();
        for skill in Skill::all() {
            let mut said = voice::prompt(&skill);
            said.extend(voice::answer(&skill));
            if skill.is_first_meeting() {
                said.extend(voice::introduction(&skill));
            }
            for clip in said {
                assert!(names.contains(&clip.to_string()), "{clip} for {skill:?}");
            }
        }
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
            sound_hint("x"),
            "The sound, as at the end of fox. “ks”, short."
        );
        assert_eq!(
            sound_hint("b"),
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
        assert!(hint("sound_m").contains("Lips closed"));
        for (team, how) in [
            ("sh", "hushing"),
            ("ch", "sneeze"),
            ("th", "tongue"),
            ("ck", "Very short"),
        ] {
            let hint = hint(&format!("sound_{team}"));
            assert!(
                hint.contains(how) && hint.contains(pictured_by(team).unwrap()),
                "{team}: {hint}"
            );
        }
        for team in TEAMS {
            let hint = hint(&format!("sound_{}", team.text));
            assert!(
                hint.starts_with("The one sound they make together"),
                "{hint}"
            );
        }
        assert!(hint("word_a").contains("a cat") && hint("word_the").contains("the cat"));
        assert!(hint("say_find").contains("follows") && !hint("say_hello").contains("follows"));
    }
}
