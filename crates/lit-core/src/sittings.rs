//! How long the child plays: short sittings, breaks between them, and an end to the
//! day.

use serde::{Deserialize, Serialize};

/// Exercises in a first sitting, around three minutes for a small child.
pub const SHORTEST_SITTING: u8 = 10;
/// And in the longest, around five.
pub const LONGEST_SITTING: u8 = 16;
/// Kinds of exercise a child meets before sittings begin to grow.
const KINDS_BEFORE_GROWING: usize = 5;

/// How many exercises make a sitting for a child who has met this many kinds. One
/// more for each new kind: variety holds attention for longer, and there is more to
/// go over.
pub fn sitting_length(kinds_met: usize) -> u8 {
    let more = kinds_met.saturating_sub(KINDS_BEFORE_GROWING);
    let longest = LONGEST_SITTING - SHORTEST_SITTING;
    SHORTEST_SITTING + u8::try_from(more).unwrap_or(longest).min(longest)
}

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

/// The time on the street: one part of the day for each sitting, then night.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeOfDay {
    Morning,
    Noon,
    Evening,
    Night,
}

/// How much of today is used up.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Today {
    day: i32,
    sessions: u8,
    done: u8,
    rest_until: i64,
    /// Exercises in the sitting that is under way. Settled as it begins, so that it
    /// never moves away from a child who is nearly there. Zero between sittings, and
    /// in what older versions saved.
    #[serde(default)]
    length: u8,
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

    /// How many exercises the sitting under way has, or `next` if none is.
    pub fn length(&self, clock: Clock, next: u8) -> u8 {
        if self.day == clock.day() && self.length > 0 {
            self.length
        } else {
            next
        }
    }

    /// Counts an answer. `length` is for a sitting that begins with it. Returns
    /// whether that finished the sitting.
    pub fn answered(&mut self, clock: Clock, length: u8) -> bool {
        self.begin(clock.day());
        if self.length == 0 {
            self.length = length;
        }
        self.done += 1;
        let finished = self.done >= self.length;
        if finished {
            self.end_sitting(clock);
        }
        finished
    }

    /// What time it is where Wiz lives. His day goes by with the child's sittings, not
    /// with the clock on the wall.
    pub fn time_of_day(&self, clock: Clock) -> TimeOfDay {
        match self.sessions {
            _ if self.day != clock.day() => TimeOfDay::Morning,
            0 => TimeOfDay::Morning,
            1 => TimeOfDay::Noon,
            SESSIONS_PER_DAY.. => TimeOfDay::Night,
            _ => TimeOfDay::Evening,
        }
    }

    pub fn end_sitting(&mut self, clock: Clock) {
        self.begin(clock.day());
        self.done = 0;
        self.length = 0;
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

    #[test]
    fn a_day_on_the_street_is_three_sittings_long() {
        let mut t = Today::default();
        let mut seen = vec![t.time_of_day(NOW)];
        for _ in 0..SESSIONS_PER_DAY {
            t.end_sitting(NOW);
            seen.push(t.time_of_day(NOW));
        }
        use TimeOfDay::*;
        assert_eq!(seen, [Morning, Noon, Evening, Night]);
        let tomorrow = Clock {
            unix_secs: NOW.unix_secs + DAY,
            ..NOW
        };
        assert_eq!(t.time_of_day(tomorrow), Morning);
        t.skip_break();
        assert_ne!(t.time_of_day(NOW), Night, "there is a sitting to go");
    }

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
        for n in 1..=SHORTEST_SITTING {
            let over = p.answered(clock, SHORTEST_SITTING);
            assert_eq!(over, n == SHORTEST_SITTING, "answer {n}");
        }
    }

    #[test]
    fn sittings_grow_with_what_there_is_to_do() {
        assert_eq!([0, 1, 5].map(sitting_length), [10; 3]);
        assert_eq!([6, 8, 11].map(sitting_length), [11, 13, 16]);
        assert_eq!(sitting_length(400), LONGEST_SITTING);
    }

    #[test]
    fn a_sitting_keeps_the_length_it_began_with() {
        let mut p = Today::default();
        assert_eq!(p.length(NOW, 12), 12);
        for n in 1..=12 {
            // By now the child has met more, which is for next time.
            let length = if n == 1 { 12 } else { 16 };
            assert_eq!(p.answered(NOW, length), n == 12, "answer {n}");
        }
        assert_eq!(p.length(NOW, 16), 16);
        p.answered(NOW, 16);
        assert_eq!(p.length(after(DAY), 11), 11, "yesterday's is over");
    }

    #[test]
    fn half_a_sitting_saved_before_they_grew_can_be_finished() {
        let old = r#"{"day":10,"sessions":1,"done":9,"rest_until":0}"#;
        let mut p: Today = serde_json::from_str(old).unwrap();
        assert_eq!(p.availability(NOW), Availability::Ready { done: 9 });
        assert!(p.answered(NOW, SHORTEST_SITTING));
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
        p.answered(NOW, SHORTEST_SITTING);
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
        p.answered(NOW, SHORTEST_SITTING);
        assert_eq!(p.availability(after(DAY)), READY);
        p.answered(after(DAY), SHORTEST_SITTING);
        let done = Availability::Ready { done: 1 };
        assert_eq!(p.availability(after(DAY)), done);
    }
}
