//! What each child has of their own, and the names it is saved under.

use std::collections::HashMap;

use lit_core::{
    family::{Child, Family},
    palette::Palette,
    progress::Progress,
};

pub const FAMILY_KEY: &str = "lit-family";

/// One child's own things, kept together with whose they are, so that they can
/// never be saved as another's.
#[derive(Debug, Clone, PartialEq)]
pub struct Player {
    pub child: u32,
    pub progress: Progress,
    /// The favourite colour, once one has been chosen.
    pub colour: Option<String>,
}

impl Player {
    fn new(child: u32) -> Self {
        Self {
            child,
            progress: Progress::default(),
            colour: None,
        }
    }

    pub fn progress_key(child: u32) -> String {
        key("lit-progress", child)
    }

    pub fn colour_key(child: u32) -> String {
        key("lit-colour", child)
    }
}

/// The first child's names have no number, as they are from when there was only
/// one child.
fn key(name: &str, child: u32) -> String {
    match child {
        0 => name.to_owned(),
        _ => format!("{name}-{child}"),
    }
}

/// Everyone who plays, and whose turn it is.
#[derive(Debug, Clone, PartialEq)]
pub struct Players {
    /// Missing until a grown-up has set the app up.
    family: Option<Family>,
    /// Whose turn it is. There is always somebody, even before there is a family.
    playing: Player,
    /// Everyone else's things wait here, and only change on their turn.
    waiting: Vec<Player>,
}

impl Players {
    /// Everyone, from everything saved.
    pub fn read(saved: &HashMap<String, String>) -> Self {
        let family: Option<Family> = saved
            .get(FAMILY_KEY)
            .and_then(|text| serde_json::from_str(text).ok())
            .filter(Family::complete);
        let player = |child| Player {
            child,
            progress: saved
                .get(&Player::progress_key(child))
                .and_then(|text| serde_json::from_str(text).ok())
                .unwrap_or_default(),
            colour: saved
                .get(&Player::colour_key(child))
                .filter(|c| Palette::new(c).is_some())
                .cloned(),
        };
        let named = |child: &Child| {
            let mut player = player(child.id);
            player.progress.name.clone_from(&child.name);
            player
        };
        let turn = family.as_ref().map_or(0, |f| f.child().id);
        let children = family.iter().flat_map(Family::children);
        Self {
            playing: family
                .as_ref()
                .map_or_else(|| player(turn), |f| named(f.child())),
            waiting: children.filter(|c| c.id != turn).map(named).collect(),
            family,
        }
    }

    pub fn family(&self) -> Option<&Family> {
        self.family.as_ref()
    }

    pub fn playing(&self) -> &Player {
        &self.playing
    }

    pub fn playing_mut(&mut self) -> &mut Player {
        &mut self.playing
    }

    /// Somebody else who already has a colour, and so can start at once.
    pub fn someone_ready(&self) -> Option<u32> {
        let ready = self.waiting.iter().find(|p| p.colour.is_some());
        ready.map(|p| p.child)
    }

    /// Makes it a child's turn. Returns whether anything changed.
    pub fn play_as(&mut self, child: u32) -> bool {
        let Some(next) = self.waiting.iter_mut().find(|p| p.child == child) else {
            return false;
        };
        std::mem::swap(&mut self.playing, next);
        if let Some(f) = &mut self.family {
            f.play_as(child);
        }
        true
    }

    /// Takes on the family as a grown-up has just set it up. Somebody new in it
    /// starts with nothing learned. Returns whether it is the first ever family.
    pub fn set_up(&mut self, family: Family) -> bool {
        let child = family.child();
        if child.id != self.playing.child {
            let new = Player::new(child.id);
            self.waiting.push(std::mem::replace(&mut self.playing, new));
        }
        self.playing.progress.initial = child.initial();
        self.playing.progress.name.clone_from(&child.name);
        self.family.replace(family).is_none()
    }

    /// Forgets a child. The last one stays. Returns whether anybody went.
    pub fn remove(&mut self, child: u32) -> bool {
        let Some(f) = &mut self.family else {
            return false;
        };
        let before = f.children().len();
        f.remove_child(child);
        if f.children().len() == before {
            return false;
        }
        let turn = f.child().id;
        self.play_as(turn);
        self.waiting.retain(|p| p.child != child);
        true
    }
}

#[cfg(test)]
mod tests {
    use lit_core::{
        schedule::Outcome,
        sittings::{Availability, Clock},
    };

    use super::*;

    const NOW: Clock = Clock {
        unix_secs: 1_000_000,
        offset_mins: 0,
    };

    fn practised(answers: usize) -> Progress {
        let mut p = Progress::default();
        for i in 0..answers {
            let outcome = [Outcome::Helped, Outcome::Unaided][i.min(1)];
            p.record(&p.next_skill(NOW), outcome, NOW);
        }
        p
    }

    fn text(value: &impl serde::Serialize) -> String {
        serde_json::to_string(value).unwrap()
    }

    #[test]
    fn nothing_saved_is_one_new_player() {
        let players = Players::read(&HashMap::new());
        assert_eq!(players.family(), None);
        assert_eq!(players.playing(), &Player::new(0));
        assert_eq!(players.waiting, []);
    }

    #[test]
    fn what_was_saved_for_one_child_is_the_first_childs() {
        let look =
            r#"{"skin":4,"hair":"Afro","hair_colour":3,"clothes":1,"glasses":true,"beard":false}"#;
        let family = format!(
            r#"{{"name":"Ada","child":{look},"grown_ups":[{{"role":"Dad","look":{look}}}],"pin":"2580"}}"#
        );
        let progress = practised(7);
        let saved = HashMap::from([
            ("lit-family".to_owned(), family),
            // From when Wiz could listen.
            (
                "lit-progress".to_owned(),
                text(&progress)
                    .replace(r#""listener":"GrownUp""#, r#""listener":"Wiz""#)
                    .replacen("Helped", "Tried", 1),
            ),
            ("lit-colour".to_owned(), "#2a6bff".to_owned()),
        ]);
        let players = Players::read(&saved);
        assert_eq!(players.family().unwrap().child().name, "Ada");
        let mut progress = progress;
        "Ada".clone_into(&mut progress.name);
        assert_eq!(
            players.playing(),
            &Player {
                child: 0,
                progress,
                colour: Some("#2a6bff".to_owned())
            }
        );
        assert_eq!(players.waiting, []);
        assert_eq!(
            players.playing().progress.availability(NOW),
            Availability::Ready { done: 7 }
        );
    }

    /// Ada, Bo and Cy, with it being Cy's turn. Ada has given 3 answers and Bo 5.
    fn three() -> Players {
        let mut family = Family::default();
        family.child_mut().set_name("Ada");
        "1234".clone_into(&mut family.pin);
        for name in ["Bo", "Cy"] {
            family.add_child();
            family.child_mut().set_name(name);
        }
        Players::read(&HashMap::from([
            (FAMILY_KEY.to_owned(), text(&family)),
            (Player::progress_key(0), text(&practised(3))),
            (Player::progress_key(1), text(&practised(5))),
            (Player::colour_key(1), "#ff7ab8".to_owned()),
            (Player::colour_key(2), "not a colour".to_owned()),
        ]))
    }

    /// Whose turn it is, and how many answers each child has given, in order. It
    /// must be the turn of the same child in the family.
    fn seen(players: &Players) -> (u32, Vec<(u32, u32)>) {
        let turn = players.playing().child;
        assert_eq!(players.family().unwrap().child().id, turn);
        let all = players.waiting.iter().chain([&players.playing]);
        let mut all: Vec<_> = all.map(|p| (p.child, p.progress.answers())).collect();
        all.sort_unstable();
        let ids: Vec<u32> = all.iter().map(|p| p.0).collect();
        let family = players.family().unwrap().children().iter();
        assert_eq!(ids, family.map(|c| c.id).collect::<Vec<_>>());
        (turn, all)
    }

    #[test]
    fn each_child_gets_their_own() {
        let mut players = three();
        assert_eq!(seen(&players), (2, vec![(0, 3), (1, 5), (2, 0)]));
        assert_eq!(players.playing().colour, None, "not a colour");
        assert_eq!(players.someone_ready(), Some(1));
        assert!(players.play_as(1));
        assert_eq!(seen(&players), (1, vec![(0, 3), (1, 5), (2, 0)]));
        assert_eq!(players.playing().colour.as_deref(), Some("#ff7ab8"));
        assert_eq!(players.someone_ready(), None);
    }

    #[test]
    fn a_turn_changes_only_for_somebody_who_is_waiting() {
        let mut players = three();
        for child in [2, 9] {
            assert!(!players.play_as(child));
            assert_eq!(players, three());
        }
    }

    #[test]
    fn a_new_brother_or_sister_starts_from_nothing() {
        let mut players = three();
        let mut family = players.family().unwrap().clone();
        family.add_child();
        family.child_mut().set_name("Di");
        assert!(!players.set_up(family), "not the first time");
        assert_eq!(seen(&players), (3, vec![(0, 3), (1, 5), (2, 0), (3, 0)]));
        assert_eq!(players.playing().progress.initial, Some('d'));
    }

    #[test]
    fn a_new_name_keeps_what_was_learned() {
        let mut players = three();
        players.play_as(1);
        let mut family = players.family().unwrap().clone();
        family.child_mut().set_name("Zed");
        players.set_up(family);
        assert_eq!(seen(&players), (1, vec![(0, 3), (1, 5), (2, 0)]));
        assert_eq!(players.playing().progress.initial, Some('z'));
        assert_eq!(players.playing().progress.name, "Zed");
    }

    #[test]
    fn the_first_family_is_noticed() {
        let mut players = Players::read(&HashMap::new());
        let mut family = Family::default();
        family.child_mut().set_name("Ada");
        assert!(players.set_up(family.clone()));
        assert!(!players.set_up(family));
    }

    #[test]
    fn somebody_else_takes_over_from_a_child_who_leaves() {
        let mut players = three();
        assert!(players.remove(2));
        let (_, left) = seen(&players);
        assert_eq!(left, [(0, 3), (1, 5)]);
        // Someone whose turn it is not can leave too.
        let mut players = three();
        assert!(players.remove(0));
        assert_eq!(seen(&players), (2, vec![(1, 5), (2, 0)]));
        // But not the last.
        assert!(players.remove(1) && !players.remove(2) && !players.remove(9));
        assert_eq!(seen(&players), (2, vec![(2, 0)]));
    }
}
