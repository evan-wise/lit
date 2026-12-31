//! Plays whole weeks with pretend children, to check that the path moves at a
//! sensible speed and never gets stuck.

use lit_core::{
    progress::{Listener, Progress},
    schedule::Outcome,
    sittings::{Availability, Clock, LONGEST_SITTING, SESSIONS_PER_DAY, SHORTEST_SITTING},
    skill::{Kind, Skill},
    stories::STORIES,
};

struct Report {
    progress: Progress,
    first_word_day: Option<i64>,
    /// The day each story opened.
    story_days: [Option<i64>; STORIES.len()],
    back_to_back: usize,
}

/// `accuracy` is the chance of a right first answer, whatever the question.
fn play(days: i64, accuracy: f32, listener: Listener) -> Report {
    let mut rng = fastrand::Rng::with_seed(7);
    let mut progress = Progress::default();
    progress.listener = listener;
    let mut first_word_day = None;
    let mut story_days = [None; STORIES.len()];
    let mut back_to_back = 0;
    let mut last: Option<Skill> = None;
    for day in 0..days {
        let mut clock = Clock {
            unix_secs: day * 86_400 + 8 * 3_600,
            offset_mins: 0,
        };
        loop {
            match progress.availability(clock) {
                Availability::DoneForToday => break,
                Availability::Resting { mins_left } => clock.unix_secs += mins_left * 60,
                Availability::Ready { .. } => {
                    let skill = progress.next_skill(clock);
                    back_to_back += usize::from(last.as_ref() == Some(&skill));
                    if skill.kind == Kind::ReadWord {
                        first_word_day.get_or_insert(day + 1);
                    }
                    let outcome = match rng.f32() {
                        r if r < accuracy => Outcome::Unaided,
                        r if r < f32::midpoint(accuracy, 1.0) => Outcome::Helped,
                        _ => Outcome::Missed,
                    };
                    progress.record(&skill, outcome, clock);
                    clock.unix_secs += 15;
                    last = Some(skill);
                }
            }
        }
        for (opened, story) in story_days.iter_mut().zip(&STORIES) {
            if progress.can_read(story) {
                opened.get_or_insert(day + 1);
            }
        }
    }
    Report {
        progress,
        first_word_day,
        story_days,
        back_to_back,
    }
}

#[test]
fn the_daily_limit_holds() {
    let report = play(40, 0.8, Listener::GrownUp);
    let per_day = |day: i64| {
        let history = report.progress.history().iter();
        history.filter(|a| a.unix_secs / 86_400 == day).count()
    };
    let least = usize::from(SHORTEST_SITTING * SESSIONS_PER_DAY);
    let most = usize::from(LONGEST_SITTING * SESSIONS_PER_DAY);
    assert_eq!(per_day(0), least, "short to begin with");
    assert_eq!(per_day(39), most, "long once every kind has been met");
    for day in 1..40 {
        assert!(per_day(day) >= per_day(day - 1), "never shorter: day {day}");
    }
}

#[test]
fn a_grown_up_can_keep_sittings_short() {
    let mut progress = play(40, 0.8, Listener::GrownUp).progress;
    let clock = Clock {
        unix_secs: 41 * 86_400,
        offset_mins: 0,
    };
    assert_eq!(progress.sitting_length(clock), LONGEST_SITTING);
    progress.short_sittings = true;
    assert_eq!(progress.sitting_length(clock), SHORTEST_SITTING);
    progress.erase();
    assert!(progress.short_sittings, "a setting, not something learned");
}

#[test]
fn children_reach_words_before_finishing_the_alphabet() {
    for (accuracy, latest) in [(1.0, 14), (0.85, 21), (0.7, 45)] {
        let r = play(60, accuracy, Listener::GrownUp);
        let day = r.first_word_day.expect("never reached a word");
        println!("accuracy {accuracy}: first word on day {day}");
        assert!(day <= latest, "accuracy {accuracy}: day {day}");
    }
}

#[test]
fn a_child_alone_is_never_asked_to_speak() {
    let r = play(30, 0.8, Listener::Nobody);
    assert!(r.first_word_day.is_some());
    assert!(!r.progress.history().iter().any(|a| a.skill.kind.spoken()));
}

#[test]
fn questions_never_repeat_back_to_back() {
    for accuracy in [1.0, 0.8, 0.5] {
        assert_eq!(play(30, accuracy, Listener::GrownUp).back_to_back, 0);
    }
}

#[test]
fn progress_survives_saving() {
    let before = play(5, 0.8, Listener::GrownUp).progress;
    let saved = serde_json::to_string(&before).unwrap();
    let after: Progress = serde_json::from_str(&saved).unwrap();
    assert_eq!(before, after);
}

/// Wiz could once listen, and a save from then must still load.
#[test]
fn progress_from_when_wiz_listened_still_loads() {
    let before = play(5, 0.8, Listener::GrownUp).progress;
    let saved = serde_json::to_string(&before)
        .unwrap()
        .replace(r#""listener":"GrownUp""#, r#""listener":"Wiz""#)
        .replacen(r#""Helped""#, r#""Tried""#, 2);
    assert!(saved.contains("Wiz") && saved.contains("Tried"));
    let after: Progress = serde_json::from_str(&saved).unwrap();
    assert_eq!(before, after);
}

#[test]
fn only_the_latest_answers_are_kept() {
    let progress = play(100, 0.8, Listener::GrownUp).progress;
    assert!(progress.answers() > 3000);
    assert_eq!(progress.history().len(), 2000);
    let last_day = progress.history().last().unwrap().unix_secs / 86_400;
    assert_eq!(last_day, 99);
}

#[test]
fn every_kind_of_exercise_appears_in_the_first_two_weeks() {
    for accuracy in [1.0, 0.8] {
        let history = play(14, accuracy, Listener::GrownUp)
            .progress
            .history()
            .to_vec();
        for kind in Kind::ALL {
            let first = history.iter().find(|a| a.skill.kind == kind);
            let day = first.map(|a| a.unix_secs / 86_400 + 1);
            println!("accuracy {accuracy}: {kind:?} from day {day:?}");
            assert!(day.is_some(), "{kind:?}");
        }
    }
}

#[test]
fn stories_open_one_by_one_after_words() {
    for accuracy in [0.95, 0.85, 0.7] {
        let r = play(150, accuracy, Listener::GrownUp);
        println!(
            "{accuracy}: word {:?}, stories {:?}",
            r.first_word_day, r.story_days
        );
        let word = r.first_word_day.unwrap();
        let mut days: Vec<_> = r.story_days.iter().map(|day| day.unwrap()).collect();
        assert!(days.iter().all(|day| *day >= word), "{accuracy}: {days:?}");
        // The first is there soon after the first words, and the rest are spread out.
        assert!(days[0] <= word + 5, "{accuracy}: {days:?} after {word}");
        days.sort_unstable();
        days.dedup();
        assert!(days.len() >= 8, "{accuracy}: {days:?}");
    }
}

#[test]
fn a_story_uses_up_a_sitting() {
    let mut progress = Progress::default();
    let mut clock = Clock {
        unix_secs: 9 * 3_600,
        offset_mins: 0,
    };
    for _ in 0..SESSIONS_PER_DAY {
        assert_eq!(
            progress.availability(clock),
            Availability::Ready { done: 0 }
        );
        progress.record(&progress.next_skill(clock), Outcome::Unaided, clock);
        progress.finish_story(clock);
        assert!(!matches!(
            progress.availability(clock),
            Availability::Ready { .. }
        ));
        clock.unix_secs += 2 * 3_600;
    }
    assert_eq!(progress.availability(clock), Availability::DoneForToday);
    // A grown-up may still allow one more.
    progress.skip_break();
    assert_eq!(
        progress.availability(clock),
        Availability::Ready { done: 0 }
    );
}
