//! Who uses the app: the child, the grown-ups, how they are drawn, and the PIN.
//!
//! All of it stays on the device.

use serde::{Deserialize, Serialize};

pub const PIN_LENGTH: usize = 4;
pub const MAX_NAME: usize = 20;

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
    const fn new(hair: Hair, hair_colour: u8, clothes: u8, beard: bool) -> Self {
        Self {
            skin: 2,
            hair,
            hair_colour,
            clothes,
            glasses: false,
            beard,
        }
    }

    pub const fn child() -> Self {
        Self::new(Hair::Cropped, 1, 2, false)
    }

    /// The same person trying something on.
    pub fn wearing(self, hair: Hair, glasses: bool, beard: bool) -> Self {
        Self {
            hair,
            glasses,
            beard,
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
        index(self.clothes, crate::palette::FAVOURITES.len())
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

/// Only decides where a grown-up's picture starts from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Role {
    Mom,
    Dad,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GrownUp {
    pub role: Role,
    pub look: Look,
}

impl GrownUp {
    /// `second` keeps two moms or two dads from starting out as twins.
    fn new(role: Role, second: bool) -> Self {
        let look = match (role, second) {
            (Role::Mom, false) => Look::new(Hair::Long, 2, 0, false),
            (Role::Mom, true) => Look::new(Hair::Bob, 0, 6, false),
            (Role::Dad, false) => Look::new(Hair::Parted, 1, 5, true),
            (Role::Dad, true) => Look::new(Hair::Curly, 0, 3, false),
        };
        Self { role, look }
    }
}

/// The households offered at the start.
pub const HOUSEHOLDS: [(&str, &[Role]); 5] = [
    ("Mom and Dad", &[Role::Mom, Role::Dad]),
    ("Two moms", &[Role::Mom, Role::Mom]),
    ("Two dads", &[Role::Dad, Role::Dad]),
    ("Mom", &[Role::Mom]),
    ("Dad", &[Role::Dad]),
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Family {
    pub name: String,
    pub child: Look,
    /// One or two.
    grown_ups: Vec<GrownUp>,
    /// Keeps small children out of the settings. It protects nothing secret, so
    /// it is stored as it is, and a sum can reset it.
    pub pin: String,
}

impl Default for Family {
    fn default() -> Self {
        Self {
            name: String::new(),
            child: Look::child(),
            grown_ups: household(&[Role::Mom, Role::Dad]),
            pin: String::new(),
        }
    }
}

/// The people a household starts out as.
pub fn household(roles: &[Role]) -> Vec<GrownUp> {
    let seen = |i: usize| roles[..i].contains(&roles[i]);
    (0..roles.len())
        .map(|i| GrownUp::new(roles[i], seen(i)))
        .collect()
}

impl Family {
    pub fn grown_ups(&self) -> &[GrownUp] {
        &self.grown_ups
    }

    pub fn look_mut(&mut self, grown_up: usize) -> Option<&mut Look> {
        self.grown_ups.get_mut(grown_up).map(|g| &mut g.look)
    }

    pub fn is_household(&self, roles: &[Role]) -> bool {
        self.grown_ups
            .iter()
            .map(|g| g.role)
            .eq(roles.iter().copied())
    }

    /// Changes who is at home. Anyone who stays keeps the look they were given.
    pub fn set_household(&mut self, roles: &[Role]) {
        let mut before = std::mem::take(&mut self.grown_ups);
        self.grown_ups = household(roles);
        for person in &mut self.grown_ups {
            if let Some(i) = before.iter().position(|b| b.role == person.role) {
                *person = before.remove(i);
            }
        }
    }

    /// Tidies a typed name: no stray spaces, and not too long to show.
    pub fn set_name(&mut self, typed: &str) {
        let name = typed.split_whitespace().collect::<Vec<_>>().join(" ");
        self.name = name.chars().take(MAX_NAME).collect();
    }

    /// The first letter of the name, if it is one that Lit teaches.
    pub fn initial(&self) -> Option<char> {
        let first = self.name.chars().next()?.to_ascii_lowercase();
        first.is_ascii_lowercase().then_some(first)
    }

    /// Whether a saved family has everything the app relies on.
    pub fn complete(&self) -> bool {
        !self.name.is_empty() && valid_pin(&self.pin) && (1..=2).contains(&self.grown_ups.len())
    }
}

pub fn valid_pin(pin: &str) -> bool {
    pin.len() == PIN_LENGTH && pin.bytes().all(|b| b.is_ascii_digit())
}

/// A sum for a grown-up who forgot the PIN. Returns the two numbers to multiply:
/// easy enough on paper, far out of reach for a child learning to read.
pub fn forgotten_pin_sum(rng: &mut fastrand::Rng) -> (u16, u16) {
    (rng.u16(12..=19), rng.u16(6..=9))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changing_the_household_keeps_whoever_stays() {
        let mut f = Family::default();
        f.look_mut(1).unwrap().set_skin(6);
        let dad = f.grown_ups()[1];
        f.set_household(&[Role::Dad, Role::Dad]);
        assert_eq!(f.grown_ups()[0], dad);
        assert_ne!(f.grown_ups()[1], dad);
        f.set_household(&[Role::Mom]);
        assert_eq!(f.grown_ups().len(), 1);
        assert!(f.is_household(&[Role::Mom]));
    }

    #[test]
    fn nobody_starts_out_as_twins() {
        for (name, roles) in HOUSEHOLDS {
            let people = household(roles);
            assert!(
                people.len() == 1 || people[0].look != people[1].look,
                "{name}"
            );
        }
    }

    #[test]
    fn names_are_tidied_and_give_an_initial() {
        let mut f = Family::default();
        assert_eq!(f.initial(), None);
        f.set_name("  Mary  Ann ");
        assert_eq!((f.name.as_str(), f.initial()), ("Mary Ann", Some('m')));
        f.set_name("Émile");
        assert_eq!(f.initial(), None);
        f.set_name(&"é".repeat(50));
        assert_eq!(f.name.chars().count(), MAX_NAME);
        f.set_name("   ");
        assert!(f.name.is_empty());
    }

    #[test]
    fn a_family_is_complete_only_with_a_name_and_a_pin() {
        let mut f = Family::default();
        f.set_name("Sam");
        for bad in ["", "123", "12345", "12a4", "١٢"] {
            f.pin = bad.to_owned();
            assert!(!f.complete(), "{bad}");
        }
        f.pin = "0042".to_owned();
        assert!(f.complete());
        f.set_household(&[]);
        assert!(!f.complete());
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
