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

    /// The child does this reliably within a sitting.
    fn settled(&self, skill: &Skill) -> bool {
        self.card(skill).is_some_and(|c| !c.unsettled())
    }

    /// The child finds this letter reliably.
    pub fn knows(&self, letter: char) -> bool {
        self.settled(&Skill::new(Kind::FindLetter, letter))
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
        self.all_stories
            || self.words_read() >= WORDS_BEFORE_STORIES
                && stories::sounds(story)
                    .into_iter()
                    .all(|c| self.settled(&Skill::new(Kind::FindSound, c)))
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

    fn skill(kind: Kind, target: &str) -> Skill {
        Skill::new(kind, target)
    }

    /// Answers right first time until this is settled.
    fn settle(p: &mut Progress, s: &Skill) {
        for _ in 0..2 {
            p.record(s, Outcome::Unaided, NOW);
        }
        p.skip_break();
    }

    /// Someone who reads this many words and knows every sound.
    fn reader(words: usize) -> Progress {
        let mut p = Progress::default();
        p.start_at(Stage::Words, NOW);
        for w in ["cat", "dog", "sun", "hat", "bus", "pig", "bed", "fox"]
            .iter()
            .take(words)
        {
            settle(&mut p, &skill(Kind::ReadWord, w));
        }
        p
    }

    fn sitting(p: &mut Progress, clock: Clock) {
        for n in 1..=SESSION_LENGTH {
            let finished = p.record(&p.next_skill(clock), Outcome::Unaided, clock);
            assert_eq!(finished, n == SESSION_LENGTH, "answer {n}");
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
        assert_eq!(day(DAY - 1, 60), 1, "already tomorrow in the east");
        assert_eq!(day(DAY, -60), 0, "still yesterday in the west");
        assert_eq!(day(-1, 0), -1);
    }

    #[test]
    fn a_sitting_is_followed_by_a_break_that_counts_down() {
        let mut p = Progress::default();
        assert_eq!(p.availability(NOW), READY);
        p.record(&p.next_skill(NOW), Outcome::Missed, NOW);
        assert_eq!(p.availability(NOW), Availability::Ready { done: 1 });
        p = Progress::default();
        sitting(&mut p, NOW);
        for (secs, mins_left) in [(0, 60), (1, 60), (60, 59), (BREAK_SECS - 1, 1)] {
            let resting = Availability::Resting { mins_left };
            assert_eq!(p.availability(after(secs)), resting, "{secs} seconds in");
        }
        assert_eq!(p.availability(after(BREAK_SECS)), READY);
    }

    #[test]
    fn the_day_ends_after_three_sittings_and_starts_again_tomorrow() {
        let mut p = Progress::default();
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
        let mut p = Progress::default();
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
        let mut p = Progress::default();
        p.record(&p.next_skill(NOW), Outcome::Unaided, NOW);
        assert_eq!(p.availability(after(DAY)), READY);
        p.record(&p.next_skill(NOW), Outcome::Unaided, after(DAY));
        let done = Availability::Ready { done: 1 };
        assert_eq!(p.availability(after(DAY)), done);
    }

    #[test]
    fn a_letter_is_known_after_two_right_answers() {
        let mut p = Progress::default();
        let m = skill(Kind::FindLetter, "m");
        assert!(!p.knows('m'));
        p.record(&m, Outcome::Unaided, NOW);
        assert!(!p.knows('m'));
        p.record(&m, Outcome::Unaided, NOW);
        assert!(p.knows('m') && !p.knows('s'));
        p.record(&m, Outcome::Missed, NOW);
        assert!(!p.knows('m'), "until it slips");
    }

    #[test]
    fn a_story_needs_its_sounds_and_three_words() {
        let [mug, ..] = &stories::STORIES;
        assert!(!reader(2).can_read(mug));
        assert!(reader(3).can_read(mug));
        let mut p = reader(3);
        p.record(&skill(Kind::FindSound, "m"), Outcome::Missed, NOW);
        assert!(!p.can_read(mug), "a sound has slipped");
        p.all_stories = true;
        assert!(p.can_read(mug), "a grown-up decides");
    }

    #[test]
    fn stories_with_teams_wait_for_the_teams() {
        let ship = stories::STORIES.iter().find(|s| s.id == "ship").unwrap();
        let mut p = reader(3);
        assert!(!p.can_read(ship));
        settle(&mut p, &skill(Kind::FindSound, "sh"));
        assert!(p.can_read(ship));
    }

    #[test]
    fn little_words_and_teams_wait_for_reading() {
        for (words, little, teams) in [
            (0, false, false),
            (2, false, false),
            (3, true, false),
            (7, true, false),
            (8, true, true),
        ] {
            let p = reader(words);
            assert_eq!(p.ready_for(Stage::LittleWords), little, "{words} words");
            assert_eq!(p.ready_for(Stage::Teams), teams, "{words} words");
            assert!(p.ready_for(Stage::Words));
        }
        let next = |words| {
            let mut p = reader(words);
            for kind in [Kind::SpellWord, Kind::SayWord] {
                settle(&mut p, &skill(kind, "cat"));
            }
            p.new_skill().unwrap().kind
        };
        assert_ne!(next(2), Kind::FindWord);
        assert_eq!(next(3), Kind::FindWord, "nothing has been seen less");
    }

    #[test]
    fn starting_later_takes_the_earlier_stages_as_known() {
        let mut p = Progress::default();
        p.record(&skill(Kind::FindLetter, "m"), Outcome::Missed, NOW);
        p.start_at(Stage::Sounds, NOW);
        assert!(p.knows('s'));
        assert!(!p.knows('m'), "what has been answered is not touched");
        let (letters, all) = p.mastered(Stage::Letters);
        assert_eq!((letters, all), (77, 78));
        assert_eq!(p.mastered(Stage::Sounds).0, 0);
        assert_eq!(p.answers(), 1, "nothing was asked");
        let next = p.next_skill(NOW);
        assert_ne!(next.stage(), Stage::Letters);
    }

    #[test]
    fn erasing_forgets_what_was_learned_but_not_the_settings() {
        let mut p = reader(3);
        p.initial = Some('z');
        p.calm = true;
        p.all_stories = true;
        p.listener = Listener::Nobody;
        p.erase();
        let fresh = Progress {
            initial: Some('z'),
            calm: true,
            all_stories: true,
            listener: Listener::Nobody,
            ..Progress::default()
        };
        assert_eq!(p, fresh);
    }

    #[test]
    fn the_childs_own_initial_comes_first() {
        let mut p = Progress::default();
        assert_eq!(p.next_skill(NOW), skill(Kind::FindLetter, "m"));
        p.initial = Some('z');
        assert_eq!(p.next_skill(NOW), skill(Kind::FindLetter, "z"));
        p.record(&skill(Kind::FindLetter, "z"), Outcome::Unaided, NOW);
        assert_eq!(p.next_skill(NOW), skill(Kind::FindLetter, "m"));
    }

    #[test]
    fn only_four_new_things_are_on_the_go_at_once() {
        let mut p = Progress::default();
        for (n, letter) in ["m", "s", "a", "t"].iter().enumerate() {
            assert!(p.new_skill().is_some(), "{n} on the go");
            p.record(&skill(Kind::FindLetter, letter), Outcome::Missed, NOW);
        }
        assert_eq!(p.new_skill(), None);
        // What cannot be asked now does not hold up the rest.
        p.record(&skill(Kind::FindLetter, "m"), Outcome::Unaided, NOW);
        p.record(&skill(Kind::FindLetter, "m"), Outcome::Unaided, NOW);
        p.record(&skill(Kind::NameLetter, "m"), Outcome::Missed, NOW);
        assert_eq!(p.new_skill(), None);
        p.listener = Listener::Nobody;
        assert!(p.new_skill().is_some());
    }

    /// Learning, reviewing and new things take turns, whichever there is most of.
    #[test]
    fn learning_reviews_and_new_things_take_turns() {
        let mut p = Progress::default();
        p.start_at(Stage::Sounds, NOW);
        let later = after(30 * DAY);
        p.record(&skill(Kind::FindSound, "m"), Outcome::Missed, NOW);
        p.record(&skill(Kind::FindSound, "s"), Outcome::Missed, NOW);
        let kinds: Vec<&str> = (0..3)
            .map(|turn| {
                p.trial = 30 + turn;
                match p.card(&p.next_skill(later)) {
                    None => "new",
                    Some(c) if c.unsettled() => "learning",
                    Some(_) => "review",
                }
            })
            .collect();
        assert_eq!(kinds, ["learning", "review", "new"]);
    }

    #[test]
    fn with_nothing_due_the_most_rested_is_asked_again() {
        let mut p = Progress::default();
        for letter in ["m", "s", "a", "t"] {
            p.record(&skill(Kind::FindLetter, letter), Outcome::Missed, NOW);
        }
        // Four on the go, so nothing new, and too soon for all but the first.
        p.trial = 3;
        assert_eq!(p.next_skill(NOW), skill(Kind::FindLetter, "m"));
    }

    #[test]
    fn progress_from_before_a_setting_existed_still_loads() {
        let old = r#"{"version":1,"initial":"a","cards":[],"history":[],"trial":3,
            "today":{"day":0,"sessions":0,"done":0,"rest_until":0}}"#;
        let p: Progress = serde_json::from_str(old).unwrap();
        assert_eq!((p.answers(), p.initial), (3, Some('a')));
        assert!(!p.calm && !p.all_stories && p.listener == Listener::GrownUp);
    }
}
