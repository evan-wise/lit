//! Turns a skill into a question with sensible wrong answers.

use fastrand::Rng;

use crate::{
    letters::{LETTERS, confusable},
    progress::Progress,
    schedule::Card,
    skill::{Kind, Skill},
    words::WORDS,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exercise {
    pub skill: Skill,
    /// Letters or words to pick from, in display order. Empty when the child
    /// draws or speaks instead. For spelling, these are the letter tiles.
    pub choices: Vec<String>,
    /// Show and name the letter before asking about it.
    pub introduce: bool,
    /// Draw over the letter, rather than from memory. Until a letter has been
    /// drawn well a couple of times, and again if a miss
    /// shows that it has not settled.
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
            Kind::FindLetter | Kind::FindSound | Kind::FirstSound => {
                letter_choices(&skill, others, rng)
            }
            Kind::BlendWord | Kind::ReadWord => word_choices(&skill.target, others, rng),
            Kind::SpellWord => tiles(&skill.target, rng),
            Kind::NameLetter | Kind::DrawLetter | Kind::SaySound | Kind::SayWord => Vec::new(),
        };
        rng.shuffle(&mut choices);
        Self {
            introduce: skill.kind == Kind::FindLetter && card.is_none(),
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
    let by_sound = skill.kind != Kind::FindLetter;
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
    std::iter::once(target)
        .chain(others.into_iter().take(CHOICES - 1))
        .map(String::from)
        .collect()
}

fn word_choices(target: &str, like: Others, rng: &mut Rng) -> Vec<String> {
    let shared = |w: &str| {
        w.bytes()
            .zip(target.bytes())
            .filter(|(a, b)| a == b)
            .count()
    };
    let mut others: Vec<&str> = WORDS
        .iter()
        .map(|w| w.text)
        .filter(|w| *w != target)
        .collect();
    rng.shuffle(&mut others);
    // Early on, the first letter alone gives it away. Later, near misses such as
    // "cat" and "hat" mean the whole word has to be read.
    others.sort_by_key(|w| match like {
        Others::Distinct => shared(w),
        Others::Alike => 3 - shared(w),
    });
    std::iter::once(target)
        .chain(others.into_iter().take(CHOICES - 1))
        .map(str::to_owned)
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
    word.chars()
        .chain(spare.into_iter().take(SPARE_TILES))
        .map(String::from)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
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
                    for c in e.skill.target.chars() {
                        assert!(e.choices.contains(&c.to_string()));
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
    fn letters_are_traced_until_drawn_well() {
        let mut progress = Progress::default();
        let skill = Skill::new(Kind::DrawLetter, "m");
        let clock = crate::progress::Clock {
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
}
