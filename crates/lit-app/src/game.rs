//! Everyone's progress as it changes on screen. Each change here is also saved.

use dioxus::prelude::*;
use lit_core::{
    exercise::Exercise,
    family::Family,
    letters::LETTERS,
    progress::Progress,
    schedule::Outcome,
    sittings::{Availability, Clock, TimeOfDay},
    stories::{STORIES, Story},
    surprises::{Garment, Glasses, Surprise},
};

use crate::{
    platform,
    players::{Player, Players},
};

/// A handle to pass around. Everything is about the child whose turn it is.
#[derive(Clone, Copy, PartialEq)]
pub struct Game {
    players: Signal<Players>,
    offset_mins: i32,
}

/// Starts from what was saved.
pub fn use_game(offset_mins: i32, start: Players) -> Game {
    let players = use_signal(|| start);
    Game {
        players,
        offset_mins,
    }
}

impl Game {
    pub fn clock(self) -> Clock {
        platform::clock(self.offset_mins)
    }

    pub fn is_set_up(self) -> bool {
        self.players.read().family().is_some()
    }

    pub fn family(self) -> Family {
        self.players.read().family().cloned().unwrap_or_default()
    }

    /// Looks at the child's own things.
    pub fn player<T>(self, look: impl FnOnce(&Player) -> T) -> T {
        look(self.players.read().playing())
    }

    pub fn progress<T>(self, look: impl FnOnce(&Progress) -> T) -> T {
        self.player(|p| look(&p.progress))
    }

    pub fn colour(self) -> Option<String> {
        self.player(|p| p.colour.clone())
    }

    pub fn availability(self) -> Availability {
        self.progress(|p| p.availability(self.clock()))
    }

    pub fn time_of_day(self) -> TimeOfDay {
        self.progress(|p| p.time_of_day(self.clock()))
    }

    /// The letters the child knows, in the order they are taught.
    pub fn known(self) -> Vec<char> {
        let letters = LETTERS.iter().map(|l| l.ch);
        self.progress(|p| letters.filter(|&c| p.knows(c)).collect())
    }

    /// The stories the child can read.
    pub fn stories(self) -> Vec<&'static Story> {
        self.progress(|p| STORIES.iter().filter(|s| p.can_read(s)).collect())
    }

    pub fn next_exercise(self) -> Exercise {
        let clock = self.clock();
        let mut rng = fastrand::Rng::with_seed(clock.unix_secs.unsigned_abs());
        self.progress(|p| Exercise::build(p.next_skill(clock), p, &mut rng))
    }

    /// Returns whether that finished the sitting.
    pub fn answer(self, exercise: &Exercise, outcome: Outcome) -> bool {
        self.change(|p| p.record(&exercise.skill, outcome, self.clock()))
    }

    /// Something that turned up in the sitting that has just ended. If it can be worn and
    /// Wiz has nothing like it on, he keeps it on.
    pub fn discover(self) -> Option<Surprise> {
        self.change(|p| {
            let found = p.discover();
            if let Some(Surprise::Garment(garment)) = found {
                let bare = match garment {
                    Garment::Hat(_) => p.outfit.hat().is_none(),
                    Garment::Glasses(_) => p.outfit.glasses() == Glasses::default(),
                };
                if bare {
                    p.outfit = p.outfit.change(garment);
                }
            }
            found
        })
    }

    pub fn change<T>(mut self, edit: impl FnOnce(&mut Progress) -> T) -> T {
        let result = edit(&mut self.players.write().playing_mut().progress);
        self.player(platform::save_progress);
        result
    }

    pub fn paint(mut self, hex: String) {
        self.players.write().playing_mut().colour = Some(hex);
        self.player(platform::save_colour);
    }

    /// Somebody else who can start at once.
    pub fn someone_ready(self) -> Option<u32> {
        self.players.read().someone_ready()
    }

    pub fn play_as(mut self, child: u32) {
        if self.players.write().play_as(child) {
            platform::save_family(&self.players.read());
        }
    }

    /// Returns whether this is the first ever family.
    pub fn set_up(mut self, family: Family) -> bool {
        let first = self.players.write().set_up(family);
        platform::save_child(&self.players.read());
        first
    }

    pub fn remove(mut self, child: u32) {
        if self.players.write().remove(child) {
            platform::forget_child(&self.players.read(), child);
        }
    }
}
