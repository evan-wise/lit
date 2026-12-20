//! What each child has of their own, and the names it is saved under.

use std::collections::HashMap;

use lit_core::{family::Family, palette::Palette, progress::Progress};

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
    pub fn new(child: u32) -> Self {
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

/// The family, and one player for each child, from everything saved. There is
/// always a player, even before a family has been set up.
pub fn read(saved: &HashMap<String, String>) -> (Option<Family>, Vec<Player>) {
    let family: Option<Family> = saved
        .get(FAMILY_KEY)
        .and_then(|text| serde_json::from_str(text).ok())
        .filter(Family::complete);
    let children = match &family {
        Some(f) => f.children().iter().map(|c| c.id).collect(),
        None => vec![0],
    };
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
    (family, children.into_iter().map(player).collect())
}

#[cfg(test)]
mod tests {
    use lit_core::{
        progress::{Availability, Clock},
        schedule::Outcome,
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
        assert_eq!(read(&HashMap::new()), (None, vec![Player::new(0)]));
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
        let (family, players) = read(&saved);
        assert_eq!(family.unwrap().child().name, "Ada");
        assert_eq!(
            players,
            [Player {
                child: 0,
                progress,
                colour: Some("#2a6bff".to_owned())
            }]
        );
        assert_eq!(
            players[0].progress.availability(NOW),
            Availability::Ready { done: 7 }
        );
    }

    #[test]
    fn each_child_gets_their_own() {
        let mut family = Family::default();
        family.child_mut().set_name("Ada");
        "1234".clone_into(&mut family.pin);
        for name in ["Bo", "Cy"] {
            family.add_child();
            family.child_mut().set_name(name);
        }
        let saved = HashMap::from([
            (FAMILY_KEY.to_owned(), text(&family)),
            (Player::progress_key(0), text(&practised(3))),
            (Player::progress_key(1), text(&practised(5))),
            (Player::colour_key(1), "#ff7ab8".to_owned()),
            (Player::colour_key(2), "not a colour".to_owned()),
        ]);
        let (_, players) = read(&saved);
        let seen: Vec<_> = players
            .iter()
            .map(|p| (p.child, p.progress.history().len(), p.colour.is_some()))
            .collect();
        assert_eq!(seen, [(0, 3, false), (1, 5, true), (2, 0, false)]);
    }
}
