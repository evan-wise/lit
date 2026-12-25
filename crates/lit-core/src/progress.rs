//! One child's progress: what to practise next, and when to stop for the day.

use serde::{Deserialize, Serialize};

use crate::{
    schedule::{Card, Now, Outcome},
    skill::{Kind, Skill, Stage},
    stories::{self, Story},
};

/// Exercises in one sitting, around three minutes for a small child.
pub const SESSION_LENGTH: u8 = 10;
/// Sittings in a day. Together with the break this is the daily screen limit.
pub const SESSIONS_PER_DAY: u8 = 3;
/// Several short sittings only help if they are genuinely apart.
pub const BREAK_SECS: i64 = 60 * 60;

/// Words a child must read reliably before stories open.
const WORDS_BEFORE_STORIES: usize = 3;

/// Words a child must read reliably before the ones learned by sight, and before
/// teams of letters. Learning by sight too soon invites guessing.
const WORDS_BEFORE_LITTLE_WORDS: usize = 3;
const WORDS_BEFORE_TEAMS: usize = 8;

/// How many past answers to keep. Devices give all children together a few
/// megabytes, and each answer takes about a hundred bytes.
const ANSWERS_KEPT: usize = 2000;

/// New things on the go at once. Four leaves three others between repeats.
const MAX_UNSETTLED: usize = 4;
const SAVE_VERSION: u32 = 1;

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

/// One answer, kept on the device so the scheduler can be evaluated later.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Attempt {
    pub skill: Skill,
    pub outcome: Outcome,
    pub unix_secs: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Today {
    day: i32,
    sessions: u8,
    done: u8,
    rest_until: i64,
}

/// Who judges when the answer is spoken.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Listener {
    /// A grown-up is there. Wiz used to be able to listen instead, and may still
    /// be in saved progress.
    #[default]
    #[serde(alias = "Wiz")]
    GrownUp,
    /// Nobody, so spoken questions are left out.
    Nobody,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Progress {
    version: u32,
    #[serde(default)]
    pub listener: Listener,
    /// A grown-up has opened every story early.
    #[serde(default)]
    pub all_stories: bool,
    /// Fewer things move, and nothing but the voice makes a sound.
    #[serde(default)]
    pub calm: bool,
    /// The child's first initial, taught first because it matters most to them.
    pub initial: Option<char>,
    cards: Vec<(Skill, Card)>,
    history: Vec<Attempt>,
    trial: u32,
    today: Today,
}

impl Default for Progress {
    fn default() -> Self {
        Self {
            version: SAVE_VERSION,
            listener: Listener::default(),
            all_stories: false,
            calm: false,
            initial: None,
            cards: Vec::new(),
            history: Vec::new(),
            trial: 0,
            today: Today::default(),
        }
    }
}

impl Progress {
    pub fn card(&self, skill: &Skill) -> Option<&Card> {
        self.cards.iter().find(|(s, _)| s == skill).map(|(_, c)| c)
    }

    /// The latest answers.
    pub fn history(&self) -> &[Attempt] {
        &self.history
    }

    /// How many questions have ever been answered.
    pub fn answers(&self) -> u32 {
        self.trial
    }

    /// The child has found this letter reliably within a sitting.
    pub fn knows(&self, letter: char) -> bool {
        self.card(&Skill::new(Kind::FindLetter, letter))
            .is_some_and(|c| !c.unsettled())
    }

    /// How many words the child reads reliably within a sitting.
    fn words_read(&self) -> usize {
        self.cards
            .iter()
            .filter(|(s, c)| s.kind == Kind::ReadWord && !c.unsettled())
            .count()
    }

    /// Whether the child has read enough to begin this stage.
    fn ready_for(&self, stage: Stage) -> bool {
        match stage {
            Stage::LittleWords => self.words_read() >= WORDS_BEFORE_LITTLE_WORDS,
            Stage::Teams => self.words_read() >= WORDS_BEFORE_TEAMS,
            _ => true,
        }
    }

    /// The child knows every sound in this story and has begun to read words.
    pub fn can_read(&self, story: &Story) -> bool {
        let settled = |s: &Skill| self.card(s).is_some_and(|c| !c.unsettled());
        self.all_stories
            || self.words_read() >= WORDS_BEFORE_STORIES
                && stories::sounds(story)
                    .into_iter()
                    .all(|c| settled(&Skill::new(Kind::FindSound, c)))
    }

    /// Skills in a stage that are mastered, and how many there are in all.
    pub fn mastered(&self, stage: Stage) -> (usize, usize) {
        let all: Vec<_> = Skill::all().filter(|s| s.stage() == stage).collect();
        let done = all
            .iter()
            .filter(|s| self.card(s).is_some_and(Card::mastered))
            .count();
        (done, all.len())
    }

    pub fn availability(&self, clock: Clock) -> Availability {
        if self.today.day != clock.day() {
            return Availability::Ready { done: 0 };
        }
        let left = self.today.rest_until - clock.unix_secs;
        if self.today.sessions >= SESSIONS_PER_DAY {
            Availability::DoneForToday
        } else if left > 0 {
            Availability::Resting {
                mins_left: (left + 59) / 60,
            }
        } else {
            Availability::Ready {
                done: self.today.done,
            }
        }
    }

    /// For the grown-ups' corner: start the next sitting now, even if the day's
    /// sittings are used up.
    pub fn skip_break(&mut self) {
        self.today.rest_until = 0;
        self.today.sessions = self.today.sessions.min(SESSIONS_PER_DAY - 1);
    }

    /// Forgets everything learned, but not the settings.
    pub fn erase(&mut self) {
        *self = Self {
            listener: self.listener,
            all_stories: self.all_stories,
            calm: self.calm,
            initial: self.initial,
            ..Self::default()
        };
    }

    /// For the grown-ups' corner: treat every stage before `stage` as known.
    pub fn start_at(&mut self, stage: Stage, clock: Clock) {
        let known = Card {
            level: 3,
            last_trial: self.trial,
            last_day: clock.day(),
        };
        for skill in Skill::all().filter(|s| s.stage() < stage) {
            if self.card(&skill).is_none() {
                self.cards.push((skill, known));
            }
        }
    }

    /// Records an answer. Returns whether that finished the sitting.
    pub fn record(&mut self, skill: &Skill, outcome: Outcome, clock: Clock) -> bool {
        let now = self.now(clock);
        match self.cards.iter_mut().find(|(s, _)| s == skill) {
            Some((_, card)) => card.record(outcome, now),
            None => self.cards.push((skill.clone(), Card::first(outcome, now))),
        }
        self.history.push(Attempt {
            skill: skill.clone(),
            outcome,
            unix_secs: clock.unix_secs,
        });
        let too_many = self.history.len().saturating_sub(ANSWERS_KEPT);
        self.history.drain(..too_many);
        self.trial += 1;

        self.begin_day(now.day);
        self.today.done += 1;
        let finished = self.today.done >= SESSION_LENGTH;
        if finished {
            self.end_sitting(clock);
        }
        finished
    }

    /// Reading a story to the end takes the place of the rest of a sitting, so
    /// that stories count towards the daily limit too.
    pub fn finish_story(&mut self, clock: Clock) {
        self.begin_day(clock.day());
        self.end_sitting(clock);
    }

    fn begin_day(&mut self, day: i32) {
        if self.today.day != day {
            self.today = Today {
                day,
                ..Today::default()
            };
        }
    }

    fn end_sitting(&mut self, clock: Clock) {
        self.today.done = 0;
        self.today.sessions += 1;
        self.today.rest_until = clock.unix_secs + BREAK_SECS;
    }

    /// What to practise next.
    ///
    /// Exercises take turns between things being learned, reviews that are due,
    /// and something new, so that none of the three can crowd out the others.
    pub fn next_skill(&self, clock: Clock) -> Skill {
        let now = self.now(clock);
        let last = self.history.last().map(|a| &a.skill);
        let mut pools = [
            self.most_rested(now, |c| c.unsettled() && c.is_due(now), last),
            self.most_rested(now, |c| !c.unsettled() && c.is_due(now), last),
            self.new_skill(),
        ];
        pools.rotate_left(self.trial as usize % 3);
        pools
            .into_iter()
            .flatten()
            .next()
            .or_else(|| self.most_rested(now, |_| true, last))
            .or_else(|| self.most_rested(now, |_| true, None))
            .unwrap_or_else(|| Skill::new(Kind::FindLetter, "m"))
    }

    fn now(&self, clock: Clock) -> Now {
        Now {
            trial: self.trial,
            day: clock.day(),
        }
    }

    fn allowed(&self, skill: &Skill) -> bool {
        self.listener != Listener::Nobody || !skill.kind.spoken()
    }

    /// The matching skill that has waited longest, avoiding the same letter or
    /// word twice in a row.
    fn most_rested(
        &self,
        now: Now,
        wanted: impl Fn(&Card) -> bool,
        last: Option<&Skill>,
    ) -> Option<Skill> {
        self.cards
            .iter()
            .filter(|(s, c)| wanted(c) && self.allowed(s))
            .filter(|(s, _)| last.is_none_or(|l| l.target != s.target))
            .max_by_key(|(_, c)| c.trials_since(now))
            .map(|(s, _)| s.clone())
    }

    fn new_skill(&self) -> Option<Skill> {
        let settled = |s: &Skill| self.card(s).is_some_and(|c| !c.unsettled());
        let learning = self
            .cards
            .iter()
            .filter(|(s, c)| c.unsettled() && self.allowed(s))
            .count();
        if learning >= MAX_UNSETTLED {
            return None;
        }
        let stages = Stage::ALL.map(|stage| (stage, self.ready_for(stage)));
        let open = |s: &Skill| {
            self.allowed(s)
                && self.card(s).is_none()
                && stages.contains(&(s.stage(), true))
                && s.needs().iter().all(settled)
        };
        let initial = self
            .initial
            .map(|c| Skill::new(Kind::FindLetter, c))
            .filter(open);
        // Open the kind of exercise seen least so far, so that a child who knows a
        // few letters soon hears, says, draws and reads them. Ties go to the kind
        // furthest along the path.
        let seen = |kind: Kind| self.cards.iter().filter(|(s, _)| s.kind == kind).count();
        initial.or_else(|| Skill::all().filter(open).min_by_key(|s| seen(s.kind)))
    }
}
