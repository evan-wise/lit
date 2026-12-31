//! The exercises. Each one ends by calling `onanswer` exactly once.

mod choose;
mod draw;
mod speak;
mod spell;

use dioxus::prelude::*;
use lit_core::{
    exercise::Exercise,
    family::Family,
    letters,
    schedule::Outcome,
    skill::{Kind, Skill},
    voice::{self, Line, Prompt},
};

use crate::{
    art::{HomeButton, Icon, Mood, Picture, Scraps, Sign, movement},
    hand::Splash,
    letter_shape::LetterShape,
    people::{Person, Pose},
    platform::{Sound, play, quiet, say, wait},
    strip::Strip,
};

/// The word that pictures this letter, team of letters or word.
fn pictured(target: &str) -> &str {
    letters::pictured_by(target).unwrap_or(target)
}

/// The picture that goes with a skill. Little words, such as "the", have none.
fn picture_of(skill: &Skill) -> Option<String> {
    (skill.kind != Kind::FindWord).then(|| pictured(&skill.target).to_owned())
}

/// How long to leave a child to think before asking again.
const LOST_MS: u32 = 14_000;

#[component]
pub fn Play(
    exercise: Exercise,
    /// Answers ever given, for a little variety.
    turn: u32,
    /// Answers given in this sitting. Wiz unfolds a little further with each.
    done: u8,
    calm: bool,
    family: Family,
    onanswer: EventHandler<(Exercise, Outcome)>,
    onhome: EventHandler<()>,
) -> Element {
    let mut introducing = use_signal(|| exercise.introduce);
    let mut result = use_signal(|| None::<Outcome>);
    let mut mood = use_signal(|| Mood::Happy);
    let skill = exercise.skill.clone();

    let ask = use_callback({
        let skill = skill.clone();
        move |()| {
            if result().is_some() {
                say(voice::answer(&skill));
            } else if introducing() {
                say(voice::introduction(&skill));
            } else {
                say(voice::prompt(&skill));
            }
        }
    });
    use_hook(|| ask(()));
    // A child who has drifted off, or missed it, hears it again. Twice at most, and
    // not when a grown-up has asked for calm.
    use_future(move || async move {
        for _ in 0..2 {
            quiet(LOST_MS).await;
            if calm || result.peek().is_some() {
                break;
            }
            mood.set(Mood::Leaning);
            ask(());
            wait(2_500).await;
            if *mood.peek() == Mood::Leaning {
                mood.set(Mood::Happy);
            }
        }
    });

    let finish = use_callback({
        let skill = skill.clone();
        move |outcome: Outcome| {
            let opening = match outcome {
                Outcome::Unaided => Prompt::Great,
                Outcome::Helped => Prompt::Yes,
                Outcome::Missed => Prompt::Look,
            };
            say([opening.into()].into_iter().chain(voice::answer(&skill)));
            let cheer = matches!(outcome, Outcome::Unaided | Outcome::Helped);
            mood.set(if cheer { Mood::Joy } else { Mood::Happy });
            result.set(Some(outcome));
        }
    });
    let choices = exercise.choices.clone();
    let stage = if let Some(outcome) = result() {
        rsx! {
            Answer { skill, outcome, turn, family, onnext: move |()| onanswer((exercise.clone(), outcome)) }
        }
    } else if introducing() {
        rsx! {
            Introduce {
                skill,
                onready: move |()| {
                    introducing.set(false);
                    ask(());
                },
            }
        }
    } else {
        match skill.kind {
            Kind::FindLetter
            | Kind::FindWord
            | Kind::FindSound
            | Kind::FirstSound
            | Kind::FindCapital
            | Kind::MatchCapital
            | Kind::BlendWord
            | Kind::ReadWord => rsx! {
                choose::Choose { skill, choices, ondone: finish }
            },
            Kind::NameLetter | Kind::SaySound | Kind::SayWord => rsx! {
                speak::Speak { skill, ondone: finish }
            },
            Kind::DrawLetter => rsx! {
                draw::Draw { skill, trace: exercise.trace, ondone: finish }
            },
            Kind::SpellWord => rsx! {
                spell::Spell { skill, tiles: choices, ondone: finish }
            },
        }
    };
    rsx! {
        div { class: "child desk",
            Strip { folds: 2 + done, mood: mood(), onhear: ask,
                HomeButton { class: "small", onpress: onhome }
            }
            div { class: "main", {stage} }
        }
    }
}

/// Shows something new, with its picture if it has one, before any question.
#[component]
fn Introduce(skill: Skill, onready: EventHandler<()>) -> Element {
    let capital = skill.kind == Kind::FindCapital;
    let picture = picture_of(&skill).filter(|_| !capital);
    rsx! {
        div { class: "blocks",
            button {
                class: "block p0",
                "data-poke": "",
                aria_label: "Hear {skill.target}",
                onclick: {
                    let skill = skill.clone();
                    move |_| {
                        play(Sound::Hop);
                        say(voice::answer(&skill));
                    }
                },
                LetterShape { text: skill.on_block(&skill.target), bold: true }
            }
            if capital {
                button {
                    class: "block p1",
                    "data-poke": "",
                    aria_label: "Hear little {skill.target}",
                    onclick: {
                        let skill = skill.clone();
                        move |_| {
                            play(Sound::Hop);
                            say(voice::answer(&skill));
                        }
                    },
                    LetterShape { text: skill.target.clone(), bold: true }
                }
            }
            if let Some(word) = picture {
                button {
                    class: "block white",
                    "data-poke": "",
                    aria_label: "{word}",
                    onclick: {
                        let word = word.clone();
                        move |_| {
                            play(Sound::Hop);
                            say([Line::Word(word.clone())]);
                        }
                    },
                    Picture { word: word.clone(), alive: true }
                }
            }
        }
        Onward { onpress: onready }
    }
}

#[component]
pub fn Onward(onpress: EventHandler<()>) -> Element {
    rsx! {
        div { class: "bar",
            button { class: "block p2", aria_label: "Next", onclick: move |_| {
                play(Sound::Tap);
                onpress(());
            }, Icon { sign: Sign::Go } }
        }
    }
}

/// What goes on around an answer found without help. They take turns, so that none
/// is a prize for anything. The picture and what it means stay the main thing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Party {
    /// The people the child lives with jump up to see.
    Family,
    /// The picture lands in a splash of paint.
    Paint,
    /// Scraps of paper come down.
    Paper,
}

impl Party {
    /// Questions go round in threes too (`Progress::next_skill`), new ones among them.
    /// Shifting by one each round keeps any party from belonging to one sort.
    fn at(turn: u32) -> Self {
        match (turn + turn / 3) % 3 {
            0 => Self::Family,
            1 => Self::Paint,
            _ => Self::Paper,
        }
    }

    fn class(self) -> &'static str {
        match self {
            Self::Family => "family",
            Self::Paint => "paint",
            Self::Paper => "",
        }
    }
}

/// Everyone from the street, looking over the bar.
#[component]
fn Crowd(family: Family) -> Element {
    let children = family.children().iter().map(|c| (c.look, true));
    let grown_ups = family.grown_ups().iter().map(|g| (g.look, false));
    rsx! {
        div { class: "crowd",
            for (i , (look , child)) in children.chain(grown_ups).enumerate() {
                button {
                    class: "fan",
                    style: "--i: {i}",
                    "data-wiggle": "crowd",
                    "data-poke": "hop",
                    aria_label: "Hooray",
                    onclick: move |_| play(Sound::Hop),
                    Person { look, child, pose: Pose::Peeking }
                }
            }
        }
    }
}

/// The answer, filling the screen. A party if the child found it, calm if not. The
/// word and the picture can be pressed as often as the child likes: each says itself
/// and does its trick again.
#[component]
fn Answer(
    skill: Skill,
    outcome: Outcome,
    turn: u32,
    family: Family,
    onnext: EventHandler<()>,
) -> Element {
    let mut heard = use_signal(|| 0_u32);
    let mut seen = use_signal(|| 0_u32);
    let party = (outcome == Outcome::Unaided).then(|| Party::at(turn));
    let around = party.map_or("", Party::class);
    let picture = picture_of(&skill);
    let word = pictured(&skill.target).to_owned();
    let cheer = matches!(outcome, Outcome::Unaided | Outcome::Helped);
    // White letters need a colour behind them, and paint lands on white paper.
    let bold = cheer && party != Some(Party::Paint);
    let tone = if cheer { "cheer" } else { "" };
    let trick = format!("trick{}", turn % 4);
    let moves = movement(&word).map_or(trick, str::to_owned);
    rsx! {
        div { class: "answer {tone} {around}",
            button {
                class: "half",
                "data-poke": "",
                aria_label: "Hear {skill.target}",
                onclick: {
                    let skill = skill.clone();
                    move |_| {
                        heard += 1;
                        play(Sound::Hop);
                        say(voice::answer(&skill));
                    }
                },
                // A new key does it afresh.
                for n in [heard()] {
                    LetterShape { key: "{n}", text: skill.in_full(), bold }
                }
            }
            if let Some(picture) = picture {
                button {
                    class: "half",
                    "data-poke": "",
                    aria_label: "{word}",
                    onclick: move |_| {
                        seen += 1;
                        play(Sound::Hop);
                        say([Line::Word(word.clone())]);
                    },
                    if party == Some(Party::Paint) {
                        Splash { seed: 3, class: "p0 under" }
                    }
                    for n in [seen()] {
                        Picture { key: "{n}", word: picture.clone(), class: moves.clone(), alive: true }
                    }
                }
            }
            match party {
                Some(Party::Family) => rsx! {
                    Crowd { family }
                },
                Some(Party::Paint) => rsx! {
                    for i in 0..4_u8 {
                        Splash { seed: i + 4, class: "p{(i + 1) % 4} corner{i}" }
                    }
                },
                Some(Party::Paper) => rsx! {
                    Scraps {}
                },
                None => rsx! {},
            }
        }
        Onward { onpress: onnext }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sort_of_question_gets_every_party() {
        for sort in 0..3 {
            let seen: Vec<Party> = (0..3).map(|round| Party::at(round * 3 + sort)).collect();
            for party in [Party::Family, Party::Paint, Party::Paper] {
                assert!(seen.contains(&party), "{party:?} never comes for {sort}");
            }
        }
        // Not the same one twice within a round either.
        assert_ne!(Party::at(0), Party::at(1));
        assert_ne!(Party::at(1), Party::at(2));
    }
}
