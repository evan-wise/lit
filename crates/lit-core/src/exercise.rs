//! Turns a skill into a question with sensible wrong answers.

use fastrand::Rng;

use crate::{
    letters::{LETTERS, TEAMS, capitals_alike, confusable},
    progress::Progress,
    schedule::Card,
    skill::{Kind, Skill},
    words::{self, LITTLE_WORDS, has_team, look_alike},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exercise {
    pub skill: Skill,
    /// Letters or words to pick from, in display order. Empty when the child
    /// draws or speaks instead. For spelling, these are the letter tiles.
    pub choices: Vec<String>,
    /// Show and say the letter, capital, team or little word before asking about it.
    pub introduce: bool,
    /// Draw over the letter, rather than from memory. Until a letter has been drawn
    /// well a couple of times, and again if a miss shows that it has not settled.
    pub trace: bool,
}

const CHOICES: usize = 3;
const SPARE_TILES: usize = 2;

/// What the wrong answers are like.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Others {
    /// Easy to tell from the right one.
    Distinct,
    /// As close to the right one as there are.
    Alike,
}

impl Exercise {
    pub fn build(skill: Skill, progress: &Progress, rng: &mut Rng) -> Self {
        let card = progress.card(&skill);
        // Look-alikes are kept back until the child is sure of the basics.
        let others = if card.is_some_and(Card::mastered) {
            Others::Alike
        } else {
            Others::Distinct
        };
        let mut choices = match skill.kind {
            Kind::FindSound if skill.is_team() => team_choices(&skill.target, rng),
            Kind::FindWord => little_choices(&skill.target, others, rng),
            Kind::FindLetter
            | Kind::FindSound
            | Kind::FirstSound
            | Kind::FindCapital
            | Kind::MatchCapital => letter_choices(&skill, others, rng),
            Kind::BlendWord | Kind::ReadWord => word_choices(&skill.target, others, rng),
            Kind::SpellWord => tiles(&skill.target, rng),
            Kind::NameLetter | Kind::DrawLetter | Kind::SaySound | Kind::SayWord => Vec::new(),
        };
        rng.shuffle(&mut choices);
        Self {
            introduce: card.is_none() && skill.is_first_meeting(),
            trace: skill.kind == Kind::DrawLetter && card.is_none_or(Card::unsettled),
            skill,
            choices,
        }
    }
}

/// `c`, `k` and `q` begin with the same sound, so either would be right.
fn same_sound(a: char, b: char) -> bool {
    "ckq".contains(a) && "ckq".contains(b)
}

fn letter_choices(skill: &Skill, like: Others, rng: &mut Rng) -> Vec<String> {
    let target = skill.letter();
    let by_sound = matches!(skill.kind, Kind::FindSound | Kind::FirstSound);
    let confusable = if skill.kind == Kind::FindCapital {
        capitals_alike
    } else {
        confusable
    };
    let alike = like == Others::Alike;
    let mut others: Vec<char> = LETTERS
        .iter()
        .map(|l| l.ch)
        .filter(|&c| c != target && (alike || !confusable(c, target)))
        .filter(|&c| !by_sound || (c != 'x' && !same_sound(c, target)))
        .collect();
    rng.shuffle(&mut others);
    if alike {
        others.sort_by_key(|&c| !confusable(c, target));
    }
    offer(target, others)
}

/// The other teams. Single letters would give it away.
fn team_choices(target: &str, rng: &mut Rng) -> Vec<String> {
    let mut others: Vec<&str> = TEAMS.iter().map(|t| t.text).collect();
    others.retain(|t| *t != target);
    rng.shuffle(&mut others);
    offer(target, others)
}

fn little_choices(target: &str, like: Others, rng: &mut Rng) -> Vec<String> {
    let others = LITTLE_WORDS.into_iter().filter(|w| *w != target);
    offer(target, by_likeness(target, others.collect(), like, rng))
}

fn word_choices(target: &str, like: Others, rng: &mut Rng) -> Vec<String> {
    // Words with teams only turn up beside others once the child is learning them.
    let others = words::sounded_out()
        .filter(|w| has_team(target) || !has_team(w))
        .filter(|w| *w != target && !look_alike(w, target));
    offer(target, by_likeness(target, others.collect(), like, rng))
}

fn by_likeness<'a>(
    target: &str,
    mut others: Vec<&'a str>,
    like: Others,
    rng: &mut Rng,
) -> Vec<&'a str> {
    let shared = |w: &str| {
        w.bytes()
            .zip(target.bytes())
            .filter(|(a, b)| a == b)
            .count()
    };
    rng.shuffle(&mut others);
    // Early on, the first letter alone gives it away. Later, near misses such as
    // "cat" and "hat" mean the whole word has to be read.
    others.sort_by_key(|w| match like {
        Others::Distinct => shared(w),
        Others::Alike => target.len() - shared(w),
    });
    others
}

fn offer<T: ToString>(target: T, others: Vec<T>) -> Vec<String> {
    std::iter::once(target)
        .chain(others.into_iter().take(CHOICES - 1))
        .map(|c| c.to_string())
        .collect()
}

fn tiles(word: &str, rng: &mut Rng) -> Vec<String> {
    let mut spare: Vec<char> = LETTERS
        .iter()
        .map(|l| l.ch)
        .filter(|&c| {
            !word.contains(c) && !word.chars().any(|w| confusable(c, w) || same_sound(c, w))
        })
        .collect();
    rng.shuffle(&mut spare);
    let spare = spare.into_iter().take(SPARE_TILES).map(String::from);
    let word = words::sounds(word).into_iter().map(str::to_owned);
    word.chain(spare).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::letters::is_team;
    use crate::schedule::Outcome;

    fn build_all(seed: u64) -> impl Iterator<Item = Exercise> {
        let mut rng = Rng::with_seed(seed);
        let progress = Progress::default();
        Skill::all().map(move |s| Exercise::build(s, &progress, &mut rng))
    }

    #[test]
    fn the_answer_is_always_offered_exactly_once() {
        for e in (0..20).flat_map(build_all) {
            let mut unique = e.choices.clone();
            unique.sort_unstable();
            unique.dedup();
            match e.skill.kind {
                k if k.spoken() || k == Kind::DrawLetter => assert!(e.choices.is_empty()),
                Kind::SpellWord => {
                    assert_eq!(e.choices.len(), 5, "{e:?}");
                    for s in words::sounds(&e.skill.target) {
                        assert!(e.choices.contains(&s.to_owned()));
                    }
                }
                _ => {
                    assert_eq!(unique.len(), CHOICES, "{e:?}");
                    assert!(unique.contains(&e.skill.target));
                }
            }
        }
    }

    #[test]
    fn two_right_answers_are_never_offered() {
        let mut rng = Rng::with_seed(1);
        let c_sound = Skill::new(Kind::FindSound, "c");
        for like in [Others::Distinct, Others::Alike] {
            for _ in 0..200 {
                let c = letter_choices(&c_sound, like, &mut rng);
                assert!(!c.contains(&"k".into()) && !c.contains(&"q".into()));
            }
        }
    }

    #[test]
    fn pictures_that_look_alike_are_never_offered_together() {
        let mut rng = Rng::with_seed(1);
        for like in [Others::Distinct, Others::Alike] {
            for _ in 0..100 {
                assert!(!word_choices("cup", like, &mut rng).contains(&"jug".into()));
                let duck = word_choices("duck", like, &mut rng);
                assert!(!duck.contains(&"hen".into()) && !duck.contains(&"chick".into()));
            }
        }
    }

    #[test]
    fn a_team_is_one_tile_and_its_letters_are_not_spare() {
        let mut rng = Rng::with_seed(1);
        for _ in 0..100 {
            let t = tiles("duck", &mut rng);
            assert!(t.contains(&"ck".into()));
            assert!(!t.iter().any(|t| ["c", "k", "q"].contains(&t.as_str())));
        }
    }

    #[test]
    fn look_alikes_only_appear_once_mastered() {
        let b = Skill::new(Kind::FindLetter, "b");
        let mut rng = Rng::with_seed(1);
        for _ in 0..200 {
            let easy = letter_choices(&b, Others::Distinct, &mut rng);
            assert!(!easy.contains(&"d".into()));
        }
        let hard = letter_choices(&b, Others::Alike, &mut rng);
        assert!(hard.iter().all(|c| "bdpq".contains(c.as_str())), "{hard:?}");
        assert!(word_choices("cat", Others::Alike, &mut rng).contains(&"hat".into()));
    }

    #[test]
    fn capitals_are_offered_beside_others_that_look_like_them_only_later() {
        let mut rng = Rng::with_seed(1);
        let e = Skill::new(Kind::FindCapital, "e");
        for _ in 0..200 {
            let easy = letter_choices(&e, Others::Distinct, &mut rng);
            assert!(!easy.contains(&"f".into()));
        }
        assert!(letter_choices(&e, Others::Alike, &mut rng).contains(&"f".into()));
    }

    #[test]
    fn letters_are_traced_until_drawn_well() {
        let mut progress = Progress::default();
        let skill = Skill::new(Kind::DrawLetter, "m");
        let clock = crate::sittings::Clock {
            unix_secs: 0,
            offset_mins: 0,
        };
        let trace = |p: &Progress| Exercise::build(skill.clone(), p, &mut Rng::with_seed(0)).trace;
        assert!(trace(&progress));
        progress.record(&skill, Outcome::Unaided, clock);
        assert!(trace(&progress));
        progress.record(&skill, Outcome::Unaided, clock);
        assert!(!trace(&progress), "from memory once drawn well twice");
        progress.record(&skill, Outcome::Missed, clock);
        assert!(trace(&progress), "back to tracing after a miss");
    }

    #[test]
    fn letters_are_shown_before_they_are_asked_about() {
        let e = build_all(0)
            .find(|e| e.skill.kind == Kind::FindLetter)
            .unwrap();
        assert!(e.introduce);
    }

    /// New letters, capitals, teams and little words, but nothing else, and only once.
    #[test]
    fn only_what_is_new_and_has_no_question_yet_is_introduced() {
        let mut progress = Progress::default();
        for e in build_all(0) {
            let first = match e.skill.kind {
                Kind::FindLetter | Kind::FindCapital | Kind::FindWord => true,
                Kind::FindSound => is_team(&e.skill.target),
                _ => false,
            };
            assert_eq!(e.introduce, first, "{:?}", e.skill);
            assert_eq!(e.trace, e.skill.kind == Kind::DrawLetter);
        }
        let clock = crate::sittings::Clock {
            unix_secs: 0,
            offset_mins: 0,
        };
        for s in [
            Skill::new(Kind::FindLetter, "m"),
            Skill::new(Kind::FindSound, "sh"),
        ] {
            progress.record(&s, Outcome::Missed, clock);
            let e = Exercise::build(s, &progress, &mut Rng::with_seed(0));
            assert!(!e.introduce, "{:?} was met before", e.skill);
        }
    }

    #[test]
    fn teams_are_offered_beside_teams_and_letters_beside_letters() {
        for e in (0..5).flat_map(build_all) {
            if e.skill.kind == Kind::FindSound {
                let team = is_team(&e.skill.target);
                assert!(e.choices.iter().all(|c| is_team(c) == team), "{e:?}");
            }
        }
    }

    #[test]
    fn spare_tiles_never_sound_or_look_like_the_word() {
        let mut rng = Rng::with_seed(1);
        for word in ["cat", "bed", "man", "hen"] {
            for _ in 0..60 {
                let tiles = tiles(word, &mut rng);
                for spare in &tiles[word.len()..] {
                    let spare = spare.chars().next().unwrap();
                    for c in word.chars() {
                        assert!(!same_sound(spare, c), "{spare} for {word}");
                        assert!(!confusable(spare, c), "{spare} for {word}");
                    }
                }
            }
        }
    }

    #[test]
    fn little_words_start_out_unlike_each_other() {
        let mut rng = Rng::with_seed(1);
        for _ in 0..50 {
            let easy = little_choices("he", Others::Distinct, &mut rng);
            assert!(!easy.contains(&"has".into()), "{easy:?}");
            let hard = little_choices("he", Others::Alike, &mut rng);
            assert!(hard.contains(&"has".into()) || hard.contains(&"we".into()));
        }
    }
}
