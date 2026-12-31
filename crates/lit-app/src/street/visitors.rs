//! Who drops by on the street. They come and go by chance, each in a spot where they do
//! not get in the way, and say their name when pressed.

use dioxus::prelude::*;
use lit_core::surprises::Place;

use super::houses::Neighbour;
use crate::platform::wait;

/// Where a visitor can be. Each plan of the street has all of these.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spot {
    /// Looking over a roof, counted among those that Wiz is not on.
    Roof(u8),
    /// In front of the houses.
    Front,
}

const SPOTS: [Spot; 3] = [Spot::Roof(0), Spot::Front, Spot::Roof(1)];

#[derive(Debug, Clone, PartialEq)]
pub struct Visit {
    /// Tells visits apart, so that each arrives afresh.
    pub n: u32,
    pub word: &'static str,
    pub spot: Spot,
    leaving: bool,
}

/// How long a visitor stays, and how long until the next comes, in milliseconds.
const STAY: std::ops::Range<u32> = 11_000..19_000;
const AWAY: std::ops::Range<u32> = 2_000..6_000;
/// For the last one to be gone from sight (`.leaving` in `street.css`).
const LEAVE: u32 = 600;

/// Who lives near each place. The first is always about. On the street, the others come
/// once their first letter is known, as if they had heard their name.
fn locals(place: Place, night: bool) -> &'static [&'static str] {
    match (place, night) {
        (_, true) => &["bat", "moth", "cat"],
        (Place::Street, _) => &[
            "cat", "ant", "pig", "dog", "goat", "hen", "bug", "rabbit", "rat", "chick", "tiger",
        ],
        (Place::Seaside, _) => &["duck", "octopus", "fish", "cat", "dog", "hen", "bug"],
        (Place::Woods, _) => &[
            "fox", "bear", "rabbit", "moth", "goat", "bug", "lion", "zebra", "chick", "rat",
        ],
    }
}

/// Everyone about at the moment. In calm nobody comes or goes, and at night they sleep.
pub fn use_visits(
    place: Memo<Place>,
    knows: Memo<Vec<char>>,
    night: ReadSignal<bool>,
    still: ReadSignal<bool>,
    seed: u64,
) -> Signal<Vec<Visit>> {
    let mut visits = use_signal(Vec::<Visit>::new);
    let mut rng = use_signal(|| fastrand::Rng::with_seed(seed));
    // Somebody new for this spot.
    let mut arrive = move |spot: Spot, n: u32| {
        let all = locals(place(), night());
        let here: Vec<&str> = visits.peek().iter().map(|v| v.word).collect();
        let known = |w: &&&str| {
            place() != Place::Street
                || night()
                || w.chars().next().is_some_and(|c| knows.read().contains(&c))
        };
        let others = all.iter().skip(1).filter(known);
        let could: Vec<&'static str> = all
            .iter()
            .take(1)
            .chain(others)
            .copied()
            .filter(|w| !here.contains(w))
            .collect();
        if could.is_empty() {
            return;
        }
        let word = could[rng.write().usize(..could.len())];
        visits.write().push(Visit {
            n,
            word,
            spot,
            leaving: false,
        });
    };
    // Afresh in each place, starting with whoever is always there.
    use_effect(move || {
        let first = locals(place(), night())[0];
        visits.set(vec![Visit {
            n: 0,
            word: first,
            spot: Spot::Roof(0),
            leaving: false,
        }]);
    });
    use_future(move || async move {
        let mut n = 0;
        loop {
            let (stay, away) = {
                let mut rng = rng.write();
                (rng.u32(STAY), rng.u32(AWAY))
            };
            wait(if n == 0 { 1_500 } else { away }).await;
            if still() {
                continue;
            }
            n += 1;
            // Whoever has been there longest makes room for the next.
            let taken = |spot| visits.peek().iter().any(|v| v.spot == spot);
            match SPOTS.into_iter().find(|s| !taken(*s)) {
                Some(spot) => arrive(spot, n),
                None => {
                    wait(stay).await;
                    let Some(gone) = visits.write().first_mut().map(|v| {
                        v.leaving = true;
                        v.n
                    }) else {
                        continue;
                    };
                    wait(LEAVE).await;
                    visits.write().retain(|v| v.n != gone);
                }
            }
        }
    });
    visits
}

#[component]
pub fn Visitor(visit: Visit, size: f32, open: bool) -> Element {
    rsx! {
        g { class: if visit.leaving { "visitor leaving" } else { "visitor" },
            Neighbour { word: visit.word, size, poke: "hop", open: open && !visit.leaving }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everyone_who_visits_has_a_picture_and_a_name() {
        let drawn = include_str!("../../assets/pictures.svg");
        for place in Place::ALL {
            for night in [false, true] {
                for word in locals(place, night) {
                    assert!(drawn.contains(&format!("\"pic-{word}\"")), "{word}");
                }
                assert!(locals(place, night).len() >= SPOTS.len());
            }
        }
    }
}
