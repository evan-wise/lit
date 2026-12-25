//! How people are drawn. Any choice is open to anyone.

use serde::{Deserialize, Serialize};

use crate::palette::FAVOURITES;

/// Skin tones, light to dark. Saved by position, so only ever add to the end.
pub const SKINS: [&str; 8] = [
    "#ffe1cc", "#fdcfa3", "#efb27c", "#d6915a", "#b97043", "#965234", "#7a3f2a", "#63332a",
];
/// Hair colours. Saved by position, so only ever add to the end.
pub const HAIR_COLOURS: [(&str, &str); 10] = [
    ("Black", "#2f2758"),
    ("Dark brown", "#5c3322"),
    ("Brown", "#8f5229"),
    ("Red", "#c8451b"),
    ("Ginger", "#ff8a2b"),
    ("Blonde", "#ffd04a"),
    ("Gray", "#b9c0dc"),
    ("White", "#ffffff"),
    ("Pink", "#ff7ab8"),
    ("Blue", "#2a6bff"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Hair {
    None,
    Cropped,
    Parted,
    Spiky,
    Curly,
    Afro,
    Bob,
    Long,
    Wavy,
    Bunches,
    Bun,
    Locs,
    Headscarf,
    Turban,
}

impl Hair {
    pub const ALL: [(Hair, &str); 14] = [
        (Self::None, "No hair"),
        (Self::Cropped, "Short hair"),
        (Self::Parted, "Parted hair"),
        (Self::Spiky, "Spiky hair"),
        (Self::Curly, "Curly hair"),
        (Self::Afro, "Afro"),
        (Self::Bob, "Bob"),
        (Self::Long, "Long straight hair"),
        (Self::Wavy, "Long wavy hair"),
        (Self::Bunches, "Bunches"),
        (Self::Bun, "Bun"),
        (Self::Locs, "Locs"),
        (Self::Headscarf, "Headscarf"),
        (Self::Turban, "Turban"),
    ];

    /// Made of cloth, or not there, so it has no hair colour.
    pub fn colourless(self) -> bool {
        matches!(self, Self::None | Self::Headscarf | Self::Turban)
    }
}

/// How one person is drawn. Any choice is open to anyone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Look {
    skin: u8,
    pub hair: Hair,
    hair_colour: u8,
    clothes: u8,
    pub glasses: bool,
    pub beard: bool,
}

/// A position in one of the lists, back to the first if the saved one is gone.
fn index(i: u8, len: usize) -> usize {
    Some(usize::from(i)).filter(|i| *i < len).unwrap_or(0)
}

impl Look {
    pub const fn new(hair: Hair, hair_colour: u8, clothes: u8) -> Self {
        Self {
            skin: 2,
            hair,
            hair_colour,
            clothes,
            glasses: false,
            beard: false,
        }
    }

    pub const fn child() -> Self {
        Self::new(Hair::Cropped, 1, 2)
    }

    /// The same person trying on a hairstyle, with nothing else in the way.
    pub fn wearing(self, hair: Hair) -> Self {
        Self {
            hair,
            glasses: false,
            beard: false,
            ..self
        }
    }

    pub fn with_glasses(self) -> Self {
        Self {
            glasses: true,
            ..self
        }
    }

    pub fn with_beard(self) -> Self {
        Self {
            beard: true,
            ..self
        }
    }

    pub fn skin(&self) -> usize {
        index(self.skin, SKINS.len())
    }

    pub fn hair_colour(&self) -> usize {
        index(self.hair_colour, HAIR_COLOURS.len())
    }

    /// Clothes come in the same colours as a child's favourite.
    pub fn clothes(&self) -> usize {
        index(self.clothes, FAVOURITES.len())
    }

    pub fn set_skin(&mut self, i: usize) {
        self.skin = u8::try_from(i).unwrap_or_default();
    }

    pub fn set_hair_colour(&mut self, i: usize) {
        self.hair_colour = u8::try_from(i).unwrap_or_default();
    }

    pub fn set_clothes(&mut self, i: usize) {
        self.clothes = u8::try_from(i).unwrap_or_default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_look_keeps_what_was_picked() {
        let mut look = Look::child();
        look.set_skin(5);
        look.set_hair_colour(4);
        look.set_clothes(6);
        assert_eq!((look.skin(), look.hair_colour(), look.clothes()), (5, 4, 6));
        // The last of each list is still one of them.
        look.set_skin(SKINS.len() - 1);
        look.set_hair_colour(HAIR_COLOURS.len() - 1);
        assert_eq!(look.skin(), SKINS.len() - 1);
        assert_eq!(look.hair_colour(), HAIR_COLOURS.len() - 1);
        look.set_skin(SKINS.len());
        assert_eq!(look.skin(), 0);
        look.set_skin(10_000);
        assert_eq!(look.skin(), 0);
    }

    #[test]
    fn trying_something_on_shows_it_and_nothing_in_front() {
        let dressed = Look::child().with_glasses().with_beard();
        assert!(dressed.glasses && dressed.beard);
        let trying = dressed.wearing(Hair::Afro);
        assert_eq!(trying.hair, Hair::Afro);
        assert!(!trying.glasses && !trying.beard);
        assert_eq!(trying.clothes(), dressed.clothes());
    }

    #[test]
    fn cloth_and_bare_heads_have_no_hair_colour() {
        let plain: Vec<Hair> = Hair::ALL
            .into_iter()
            .map(|(hair, _)| hair)
            .filter(|h| h.colourless())
            .collect();
        assert_eq!(plain, [Hair::None, Hair::Headscarf, Hair::Turban]);
    }

    #[test]
    fn a_look_from_a_newer_version_still_draws() {
        let look = Look {
            skin: 200,
            hair_colour: 200,
            clothes: 200,
            ..Look::child()
        };
        assert_eq!((look.skin(), look.hair_colour(), look.clothes()), (0, 0, 0));
    }
}
