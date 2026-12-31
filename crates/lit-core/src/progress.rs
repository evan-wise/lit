//! One child's progress: what to practise next, and when to stop for the day.

use serde::{Deserialize, Serialize};

use crate::{
    letters::LETTERS,
    schedule::{Card, Now, Outcome},
    sittings::{Availability, Clock, SHORTEST_SITTING, TimeOfDay, Today, sitting_length},
    skill::{Kind, Skill, Stage},
    stories::{self, Story},
    surprises::{Garment, Outfit, Place, Surprise, WARDROBE, settled_for},
    words,
};

/// Words a child must read reliably before stories open.
const WORDS_BEFORE_STORIES: usize = 3;

/// Words a child must read reliably before the ones learned by sight, and before
/// teams of letters. Learning by sight too soon invites guessing.
const WORDS_BEFORE_LITTLE_WORDS: usize = 3;
const WORDS_BEFORE_TEAMS: usize = 8;

/// Letters whose sound a child must know before any capitals, as nearly all text is
/// in small letters.
const SOUNDS_BEFORE_CAPITALS: usize = 6;

/// How many past answers to keep. Devices give all children together a few
/// megabytes, and each answer takes about a hundred bytes.
const ANSWERS_KEPT: usize = 2000;

/// New things on the go at once. Four leaves three others between repeats.
const MAX_UNSETTLED: usize = 4;
const SAVE_VERSION: u32 = 1;

/// One answer, kept on the device so the scheduler can be evaluated later.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Attempt {
    pub skill: Skill,
    pub outcome: Outcome,
    pub unix_secs: i64,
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
    /// A grown-up wants sittings to stay short, however much there is to do.
    #[serde(default)]
    pub short_sittings: bool,
    /// The child's first initial, taught first because it matters most to them.
    pub initial: Option<char>,
    /// The child's name, whose capitals are taught first. It is saved with the family.
    #[serde(skip)]
    pub name: String,
    cards: Vec<(Skill, Card)>,
    history: Vec<Attempt>,
    trial: u32,
    today: Today,
    /// The furthest place the child has come to, by number.
    #[serde(default)]
    place: u8,
    /// How many garments have been found, from the start of `WARDROBE`.
    #[serde(default)]
    found: u8,
    #[serde(default)]
    pub outfit: Outfit,
}

impl Default for Progress {
    fn default() -> Self {
        Self {
            version: SAVE_VERSION,
            listener: Listener::default(),
            all_stories: false,
            calm: false,
            short_sittings: false,
            initial: None,
            name: String::new(),
            cards: Vec::new(),
            history: Vec::new(),
            trial: 0,
            today: Today::default(),
            place: 0,
            found: 0,
            outfit: Outfit::default(),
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

    pub fn time_of_day(&self, clock: Clock) -> TimeOfDay {
        self.today.time_of_day(clock)
    }

    /// The furthest place the child has come to.
    pub fn place(&self) -> Place {
        Place::numbered(self.place)
    }

    /// Whether what this window shows is known.
    pub fn lights(&self, window: &Window) -> bool {
        self.settled(&window.skill)
    }

    /// Everything in the windows of this place is known.
    fn done_with(&self, place: Place) -> bool {
        Window::all(place).iter().all(|w| self.settled(&w.skill))
    }

    /// The garments found so far.
    pub fn wardrobe(&self) -> &'static [Garment] {
        &WARDROBE[..usize::from(self.found).min(WARDROBE.len())]
    }

    /// Something that has turned up since the last time, for the end of a sitting. One
    /// at a time, however much a child already knew.
    pub fn discover(&mut self) -> Option<Surprise> {
        if let Some(next) = self.place().next().filter(|_| self.done_with(self.place())) {
            self.place = next.number();
            return Some(Surprise::Place(next));
        }
        let garment = *WARDROBE.get(usize::from(self.found))?;
        let settled = self.cards.iter().filter(|(_, c)| !c.unsettled()).count();
        if settled < settled_for(self.found) {
            return None;
        }
        self.found += 1;
        Some(Surprise::Garment(garment))
    }

    /// How many of this kind the child does reliably within a sitting.
    fn count_settled(&self, kind: Kind) -> usize {
        let settled = |(s, c): &&(Skill, Card)| s.kind == kind && !c.unsettled();
        self.cards.iter().filter(settled).count()
    }

    /// How many words the child reads reliably within a sitting.
    fn words_read(&self) -> usize {
        self.count_settled(Kind::ReadWord)
    }

    /// Whether the child has read enough to begin this stage.
    fn ready_for(&self, stage: Stage) -> bool {
        match stage {
            Stage::Capitals => self.count_settled(Kind::FindSound) >= SOUNDS_BEFORE_CAPITALS,
            Stage::LittleWords => self.words_read() >= WORDS_BEFORE_LITTLE_WORDS,
            Stage::Teams => self.words_read() >= WORDS_BEFORE_TEAMS,
            _ => true,
        }
    }

    /// The child knows every sound in this story, and every word in it that has to be
    /// known by sight, and has begun to read words.
    pub fn can_read(&self, story: &Story) -> bool {
        self.all_stories
            || self.words_read() >= WORDS_BEFORE_STORIES
                && stories::sounds(story)
                    .into_iter()
                    .all(|c| self.settled(&Skill::new(Kind::FindSound, c)))
                && stories::by_sight(story)
                    .into_iter()
                    .all(|w| self.settled(&Skill::new(Kind::FindWord, w)))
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

    /// How many exercises there are in this sitting, or in the next.
    pub fn sitting_length(&self, clock: Clock) -> u8 {
        self.today.length(clock, self.next_length())
    }

    fn next_length(&self) -> u8 {
        if self.short_sittings {
            return SHORTEST_SITTING;
        }
        let met = |kind: &Kind| self.cards.iter().any(|(s, _)| s.kind == *kind);
        sitting_length(Kind::ALL.iter().filter(|k| met(k)).count())
    }

    pub fn availability(&self, clock: Clock) -> Availability {
        self.today.availability(clock)
    }

    /// For the grown-ups' corner: start the next sitting now, even if the day's
    /// sittings are used up.
    pub fn skip_break(&mut self) {
        self.today.skip_break();
    }

    /// Forgets everything learned, but not the settings.
    pub fn erase(&mut self) {
        *self = Self {
            listener: self.listener,
            all_stories: self.all_stories,
            calm: self.calm,
            short_sittings: self.short_sittings,
            initial: self.initial,
            name: std::mem::take(&mut self.name),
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
        // A grown-up chose this, so it is no surprise.
        while let Some(next) = self.place().next().filter(|_| self.done_with(self.place())) {
            self.place = next.number();
        }
    }

    /// Records an answer. Returns whether that finished the sitting.
    pub fn record(&mut self, skill: &Skill, outcome: Outcome, clock: Clock) -> bool {
        let now = self.now(clock);
        let length = self.next_length();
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

        self.today.answered(clock, length)
    }

    /// Reading a story to the end takes the place of the rest of a sitting, so
    /// that stories count towards the daily limit too.
    pub fn finish_story(&mut self, clock: Clock) {
        self.today.end_sitting(clock);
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
        let next = initial.or_else(|| Skill::all().filter(open).min_by_key(|s| seen(s.kind)))?;
        if next.kind != Kind::FindCapital {
            return Some(next);
        }
        let mut in_name = self.name.chars().flat_map(char::to_lowercase);
        let of_name = in_name.find_map(|c| {
            let capital = Skill::new(Kind::FindCapital, c);
            (LETTERS.iter().any(|l| l.ch == c) && open(&capital)).then_some(capital)
        });
        of_name.or(Some(next))
    }
}

/// A window of the books on the street. It lights up once this skill is settled.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Window {
    pub skill: Skill,
}

impl Window {
    /// The windows of a place, in the order they are taught. Every place has 26.
    pub fn all(place: Place) -> Vec<Self> {
        let letters = |kind| {
            let skill = move |l: &crate::letters::Letter| Skill::new(kind, l.ch);
            LETTERS.iter().map(skill).collect::<Vec<_>>()
        };
        let skills = match place {
            Place::Street => letters(Kind::FindLetter),
            Place::Seaside => letters(Kind::FindCapital),
            Place::Woods => words::WORDS
                .iter()
                .take(LETTERS.len())
                .map(|w| Skill::new(Kind::ReadWord, *w))
                .collect(),
        };
        skills.into_iter().map(|skill| Self { skill }).collect()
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
    fn a_new_place_opens_when_every_window_is_lit() {
        let mut p = Progress::default();
        for place in [Place::Street, Place::Seaside] {
            assert_eq!(p.place(), place);
            let windows = Window::all(place);
            assert_eq!(windows.len(), 26);
            let (last, rest) = windows.split_last().unwrap();
            for w in rest {
                settle(&mut p, &w.skill);
            }
            while let Some(s) = p.discover() {
                assert!(matches!(s, Surprise::Garment(_)), "{s:?}");
            }
            settle(&mut p, &last.skill);
            let next = place.next().unwrap();
            assert_eq!(p.discover(), Some(Surprise::Place(next)));
            assert_ne!(p.discover(), Some(Surprise::Place(next)), "only once");
        }
        p.record(&skill(Kind::FindLetter, "m"), Outcome::Missed, NOW);
        assert_eq!(p.place(), Place::Woods, "a slip never takes it away");
    }

    #[test]
    fn a_grown_up_who_skips_ahead_moves_on_without_a_party() {
        let mut p = Progress::default();
        p.start_at(Stage::Sounds, NOW);
        assert_eq!(p.place(), Place::Seaside);
        p.start_at(Stage::Teams, NOW);
        assert_eq!(p.place(), Place::Woods);
        // Clothes still turn up one at a time.
        assert_eq!(p.wardrobe(), []);
        assert_eq!(p.discover(), Some(Surprise::Garment(WARDROBE[0])));
        assert_eq!(p.wardrobe(), &WARDROBE[..1]);
    }

    #[test]
    fn stories_with_little_words_wait_for_them() {
        let story = stories::STORIES
            .iter()
            .find(|s| !stories::by_sight(s).is_empty())
            .unwrap();
        let mut p = reader(3);
        for sound in stories::sounds(story) {
            settle(&mut p, &skill(Kind::FindSound, &sound));
        }
        assert!(!p.can_read(story));
        for word in stories::by_sight(story) {
            settle(&mut p, &skill(Kind::FindWord, &word));
        }
        assert!(p.can_read(story));
    }

    #[test]
    fn a_story_needs_its_sounds_and_three_words() {
        let mug = stories::STORIES.iter().find(|s| s.id == "mug").unwrap();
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
    fn capitals_wait_for_six_sounds_and_begin_with_the_childs_name() {
        let next = |sounds: &[&str]| {
            let mut p = Progress::default();
            p.start_at(Stage::Sounds, NOW);
            p.name = "Zoë Sam".to_owned();
            for s in sounds {
                settle(&mut p, &skill(Kind::FindSound, s));
            }
            // Something of every other kind that could open now.
            for kind in [Kind::SaySound, Kind::FirstSound, Kind::BlendWord] {
                settle(&mut p, &skill(kind, "mat"));
            }
            p.new_skill().unwrap()
        };
        assert_ne!(next(&["m", "s", "a", "t", "i"]).kind, Kind::FindCapital);
        let six = next(&["m", "s", "a", "t", "i", "n"]);
        assert_eq!(six, skill(Kind::FindCapital, "s"), "z and o are not known");
    }

    #[test]
    fn a_name_is_not_saved_twice() {
        let mut p = Progress {
            name: "Zoë".to_owned(),
            ..Progress::default()
        };
        assert!(!serde_json::to_string(&p).unwrap().contains("Zoë"));
        p.erase();
        assert_eq!(p.name, "Zoë");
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
        assert_eq!((p.place(), p.outfit), (Place::Street, Outfit::default()));
        assert_eq!(p.wardrobe(), []);
    }

    /// What is well known and not due waits, however often its turn comes round.
    #[test]
    fn nothing_is_reviewed_before_it_is_due() {
        let mut p = Progress::default();
        p.start_at(Stage::Sounds, NOW);
        for turn in 0..3 {
            p.trial = turn;
            assert_eq!(p.card(&p.next_skill(NOW)), None, "turn {turn}");
        }
    }

    #[test]
    fn what_was_just_missed_waits_a_little() {
        let mut p = Progress::default();
        for letter in ["m", "s"] {
            p.record(&skill(Kind::FindLetter, letter), Outcome::Missed, NOW);
        }
        // The turn of things being learned, but too soon after the "m".
        p.trial = 3;
        assert_eq!(p.next_skill(NOW), skill(Kind::FindLetter, "a"));
        p.trial = 6;
        assert_eq!(p.next_skill(NOW), skill(Kind::FindLetter, "m"));
    }

    #[test]
    fn answers_and_stories_use_up_the_day() {
        let mut p = Progress::default();
        assert!(!p.record(&p.next_skill(NOW), Outcome::Unaided, NOW));
        assert_eq!(p.availability(NOW), Availability::Ready { done: 1 });
        p.finish_story(NOW);
        assert_ne!(p.availability(NOW), Availability::Ready { done: 1 });
        p.skip_break();
        assert_eq!(p.availability(NOW), Availability::Ready { done: 0 });
    }
}
