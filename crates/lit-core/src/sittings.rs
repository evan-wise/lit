//! How long the child plays: short sittings, breaks between them, and an end to the
//! day.

use serde::{Deserialize, Serialize};

/// Exercises in one sitting, around three minutes for a small child.
pub const SESSION_LENGTH: u8 = 10;
/// Sittings in a day. Together with the break this is the daily screen limit.
pub const SESSIONS_PER_DAY: u8 = 3;
/// Several short sittings only help if they are genuinely apart.
pub const BREAK_SECS: i64 = 60 * 60;

/// The time, supplied by the platform so that sessions can be replayed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Clock {
    pub unix_secs: i64,
    /// Minutes to add to UTC to get the family's local time.
    pub offset_mins: i32,
}

impl Clock {
    pub fn day(self) -> i32 {
        let local = self.unix_secs + i64::from(self.offset_mins) * 60;
        i32::try_from(local.div_euclid(86_400)).unwrap_or_default()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Availability {
    /// `done` exercises of the current sitting are finished.
    Ready {
        done: u8,
    },
    Resting {
        mins_left: i64,
    },
    DoneForToday,
}

/// How much of today is used up.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Today {
    day: i32,
    sessions: u8,
    done: u8,
    rest_until: i64,
}

impl Today {
    pub fn availability(&self, clock: Clock) -> Availability {
        if self.day != clock.day() {
            return Availability::Ready { done: 0 };
        }
        let left = self.rest_until - clock.unix_secs;
        if self.sessions >= SESSIONS_PER_DAY {
            Availability::DoneForToday
        } else if left > 0 {
            Availability::Resting {
                mins_left: (left + 59) / 60,
            }
        } else {
            Availability::Ready { done: self.done }
        }
    }

    /// For the grown-ups' corner: start the next sitting now, even if the day's
    /// sittings are used up.
    pub fn skip_break(&mut self) {
        self.rest_until = 0;
        self.sessions = self.sessions.min(SESSIONS_PER_DAY - 1);
    }

    /// Counts an answer. Returns whether that finished the sitting.
    pub fn answered(&mut self, clock: Clock) -> bool {
        self.begin(clock.day());
        self.done += 1;
        let finished = self.done >= SESSION_LENGTH;
        if finished {
            self.end_sitting(clock);
        }
        finished
    }

    pub fn end_sitting(&mut self, clock: Clock) {
        self.begin(clock.day());
        self.done = 0;
        self.sessions += 1;
        self.rest_until = clock.unix_secs + BREAK_SECS;
    }

    fn begin(&mut self, day: i32) {
        if self.day != day {
            *self = Self {
                day,
                ..Self::default()
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: i64 = 86_400;
    /// Nine in the morning of the tenth day.
    const NOW: Clock = Clock {
        unix_secs: 10 * DAY + 9 * 3_600,
        offset_mins: 0,
    };
    const READY: Availability = Availability::Ready { done: 0 };

    fn after(secs: i64) -> Clock {
        Clock {
            unix_secs: NOW.unix_secs + secs,
            ..NOW
        }
    }

    fn sitting(p: &mut Today, clock: Clock) {
        for n in 1..=SESSION_LENGTH {
            assert_eq!(p.answered(clock), n == SESSION_LENGTH, "answer {n}");
        }
    }

    #[test]
    fn days_turn_at_midnight_where_the_family_lives() {
        let day = |unix_secs, offset_mins| {
            Clock {
                unix_secs,
                offset_mins,
            }
            .day()
        };
        assert_eq!((day(DAY - 1, 0), day(DAY, 0)), (0, 1));
        assert_eq!(day(DAY - 3_600, 60), 1, "already tomorrow in the east");
        assert_eq!(day(DAY, -60), 0, "still yesterday in the west");
        assert_eq!(day(-1, 0), -1);
    }

    #[test]
    fn a_sitting_is_followed_by_a_break_that_counts_down() {
        let mut p = Today::default();
        assert_eq!(p.availability(NOW), READY);
        p.answered(NOW);
        assert_eq!(p.availability(NOW), Availability::Ready { done: 1 });
        p = Today::default();
        sitting(&mut p, NOW);
        for (secs, mins_left) in [(0, 60), (1, 60), (60, 59), (BREAK_SECS - 1, 1)] {
            let resting = Availability::Resting { mins_left };
            assert_eq!(p.availability(after(secs)), resting, "{secs} seconds in");
        }
        assert_eq!(p.availability(after(BREAK_SECS)), READY);
    }

    #[test]
    fn the_day_ends_after_three_sittings_and_starts_again_tomorrow() {
        let mut p = Today::default();
        for n in 0..SESSIONS_PER_DAY {
            assert_ne!(p.availability(NOW), Availability::DoneForToday, "{n}");
            sitting(&mut p, NOW);
        }
        let evening = after(12 * 3_600);
        assert_eq!(p.availability(evening), Availability::DoneForToday);
        assert_eq!(p.availability(after(DAY)), READY);
        // Tomorrow is a full day again.
        sitting(&mut p, after(DAY));
        assert!(matches!(
            p.availability(after(DAY)),
            Availability::Resting { .. }
        ));
    }

    #[test]
    fn a_grown_up_allows_one_sitting_at_a_time() {
        let mut p = Today::default();
        sitting(&mut p, NOW);
        p.skip_break();
        assert_eq!(p.availability(NOW), READY);
        for _ in 0..4 {
            sitting(&mut p, NOW);
            p.skip_break();
        }
        assert_eq!(p.availability(NOW), READY);
        sitting(&mut p, NOW);
        assert_eq!(p.availability(NOW), Availability::DoneForToday);
    }

    #[test]
    fn half_a_sitting_left_from_yesterday_is_forgotten() {
        let mut p = Today::default();
        p.answered(NOW);
        assert_eq!(p.availability(after(DAY)), READY);
        p.answered(after(DAY));
        let done = Availability::Ready { done: 1 };
        assert_eq!(p.availability(after(DAY)), done);
    }
}
