//! When to ask about a skill again: Leitner boxes with trial-based lags.
//!
//! Boxes 0 and 1 come back after a few other exercises. Boxes 2 and up come back
//! after days. See `docs/research/spaced-repetition.md`.

use serde::{Deserialize, Serialize};

/// How an exercise went.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Outcome {
    /// Right on the first try.
    Unaided,
    /// Right after one wrong try. Saved progress may also have `Tried`, from when
    /// Wiz could listen without being sure.
    #[serde(alias = "Tried")]
    Helped,
    /// Not right, so the answer was shown.
    Missed,
}

/// How one question is going. One slip is forgiven; a second ends it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tries {
    helped: bool,
}

impl Tries {
    /// The child was given a hint.
    pub fn help(&mut self) {
        self.helped = true;
    }

    /// Whether there has been a hint or a slip.
    pub fn helped(self) -> bool {
        self.helped
    }

    /// A wrong answer. Returns how the question went if that was the last try.
    pub fn slip(&mut self) -> Option<Outcome> {
        std::mem::replace(&mut self.helped, true).then_some(Outcome::Missed)
    }

    /// How the question went, now that the answer is right.
    pub fn right(self) -> Outcome {
        if self.helped {
            Outcome::Helped
        } else {
            Outcome::Unaided
        }
    }
}

/// A moment, counted both ways the scheduler needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Now {
    /// Exercises this child has ever finished.
    pub trial: u32,
    /// Days since some fixed date, in the family's own time zone.
    pub day: i32,
}

const TRIAL_LAGS: [u32; 2] = [3, 6];
const DAY_GAPS: [i32; 4] = [1, 3, 7, 14];
const TOP_BOX: u8 = 5;

/// What we remember about one skill.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Card {
    pub level: u8,
    pub last_trial: u32,
    pub last_day: i32,
}

impl Card {
    /// The card after a first ever attempt.
    pub fn first(outcome: Outcome, now: Now) -> Self {
        Self {
            level: u8::from(outcome == Outcome::Unaided),
            last_trial: now.trial,
            last_day: now.day,
        }
    }

    /// Still being learned, so it repeats within a session.
    pub fn unsettled(&self) -> bool {
        self.level < 2
    }

    /// Remembered on at least two different days.
    pub fn mastered(&self) -> bool {
        self.level >= 3
    }

    pub fn is_due(&self, now: Now) -> bool {
        let days = now.day - self.last_day;
        match TRIAL_LAGS.get(usize::from(self.level)) {
            Some(&lag) => days > 0 || self.trials_since(now) > lag,
            // A damaged save may hold a box that does not exist.
            None => days >= DAY_GAPS[usize::from(self.level.min(TOP_BOX)) - TRIAL_LAGS.len()],
        }
    }

    pub fn trials_since(&self, now: Now) -> u32 {
        now.trial.saturating_sub(self.last_trial)
    }

    pub fn record(&mut self, outcome: Outcome, now: Now) {
        self.level = match outcome {
            // A settled skill only moves up once enough days have passed.
            Outcome::Unaided if self.unsettled() || self.is_due(now) => {
                (self.level + 1).min(TOP_BOX)
            }
            Outcome::Unaided | Outcome::Helped => self.level,
            Outcome::Missed => self.level.saturating_sub(2),
        };
        self.last_trial = now.trial;
        self.last_day = now.day;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(trial: u32, day: i32) -> Now {
        Now { trial, day }
    }

    #[test]
    fn one_slip_is_forgiven() {
        let mut tries = Tries::default();
        assert_eq!(tries.right(), Outcome::Unaided);
        assert_eq!(tries.slip(), None);
        assert_eq!(tries.right(), Outcome::Helped);
        assert_eq!(tries.slip(), Some(Outcome::Missed));
        let mut tries = Tries::default();
        tries.help();
        assert_eq!(tries.right(), Outcome::Helped);
    }

    #[test]
    fn new_items_wait_for_three_others() {
        let c = Card::first(Outcome::Missed, at(10, 0));
        assert_eq!(c.level, 0);
        assert!(!c.is_due(at(13, 0)));
        assert!(c.is_due(at(14, 0)));
        assert!(c.is_due(at(11, 1)), "a new day makes it due");
    }

    #[test]
    fn mastery_needs_a_second_day() {
        let mut c = Card::first(Outcome::Unaided, at(0, 0));
        for trial in 1..50 {
            c.record(Outcome::Unaided, at(trial, 0));
        }
        assert_eq!(c.level, 2);
        c.record(Outcome::Unaided, at(50, 1));
        assert!(c.mastered());
    }

    #[test]
    fn early_practice_does_not_bring_the_due_date_forward_a_box() {
        let mut c = Card {
            level: 3,
            last_trial: 0,
            last_day: 0,
        };
        c.record(Outcome::Unaided, at(1, 1));
        assert_eq!(c.level, 3);
        c.record(Outcome::Unaided, at(2, 4));
        assert_eq!(c.level, 4);
    }

    #[test]
    fn a_damaged_card_still_comes_back() {
        let c = Card {
            level: 200,
            last_trial: 0,
            last_day: 0,
        };
        assert!(c.is_due(at(1, 14)));
    }

    #[test]
    fn a_slip_costs_two_boxes_and_help_costs_none() {
        let mut c = Card {
            level: 4,
            last_trial: 0,
            last_day: 0,
        };
        c.record(Outcome::Helped, at(1, 7));
        assert_eq!(c.level, 4);
        c.record(Outcome::Missed, at(2, 14));
        assert_eq!(c.level, 2);
    }

    #[test]
    fn help_is_remembered() {
        let mut tries = Tries::default();
        assert!(!tries.helped());
        tries.slip();
        assert!(tries.helped());
    }

    #[test]
    fn each_box_waits_longer_than_the_last() {
        for (level, gap) in [(2, 1), (3, 3), (4, 7), (5, 14)] {
            let c = Card {
                level,
                last_trial: 0,
                last_day: 5,
            };
            assert!(!c.is_due(at(900, 5 + gap - 1)), "box {level}");
            assert!(c.is_due(at(900, 5 + gap)), "box {level}");
            assert_eq!(c.mastered(), level > 2, "box {level}");
            assert!(!c.unsettled());
        }
        let first = Card::first(Outcome::Unaided, at(0, 0));
        assert!(!first.is_due(at(6, 0)) && first.is_due(at(7, 0)));
        assert_eq!(Card::first(Outcome::Helped, at(0, 0)).level, 0);
    }

    #[test]
    fn the_top_box_is_the_last() {
        let mut c = Card {
            level: 5,
            last_trial: 0,
            last_day: 0,
        };
        c.record(Outcome::Unaided, at(1, 14));
        assert_eq!(c.level, 5);
    }
}
