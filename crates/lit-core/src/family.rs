//! Who uses the app: the children, the grown-ups, how they are drawn, and the PIN.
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
    const fn new(hair: Hair, hair_colour: u8, clothes: u8) -> Self {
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
            (Role::Mom, false) => Look::new(Hair::Long, 2, 0),
            (Role::Mom, true) => Look::new(Hair::Bob, 0, 6),
            (Role::Dad, false) => Look::new(Hair::Parted, 1, 5).with_beard(),
            (Role::Dad, true) => Look::new(Hair::Curly, 0, 3),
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

/// As many as fit on the street.
pub const MAX_CHILDREN: usize = 5;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Child {
    /// Tells whose progress is whose, whatever the child is called. Never used
    /// again once a child is removed. The first child is 0.
    pub id: u32,
    pub name: String,
    pub look: Look,
}

impl Child {
    fn new(id: u32) -> Self {
        // So that brothers and sisters do not start out as twins.
        let (hair, clothes) = [
            (Hair::Cropped, 2),
            (Hair::Bob, 0),
            (Hair::Curly, 5),
            (Hair::Bunches, 3),
            (Hair::Spiky, 1),
        ][id as usize % MAX_CHILDREN];
        Self {
            id,
            name: String::new(),
            look: Look {
                hair,
                clothes,
                ..Look::child()
            },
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
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "SavedFamily")]
pub struct Family {
    /// Never empty. Oldest member of Lit first, whatever their age.
    children: Vec<Child>,
    /// The child whose turn it is.
    playing: u32,
    next_child: u32,
    /// One or two.
    grown_ups: Vec<GrownUp>,
    /// Keeps small children out of the settings. It protects nothing secret, so
    /// it is stored as it is, and a sum can reset it.
    pub pin: String,
}

/// What may be on the device: a family from now, or from when Lit knew only one
/// child, called `name` and drawn as `child`.
#[derive(Deserialize)]
struct SavedFamily {
    #[serde(default)]
    children: Vec<Child>,
    #[serde(default)]
    playing: u32,
    #[serde(default)]
    next_child: u32,
    name: Option<String>,
    child: Option<Look>,
    grown_ups: Vec<GrownUp>,
    pin: String,
}

impl TryFrom<SavedFamily> for Family {
    type Error = &'static str;

    fn try_from(saved: SavedFamily) -> Result<Self, Self::Error> {
        let mut children = saved.children;
        if children.is_empty() {
            let (name, look) = saved
                .name
                .zip(saved.child)
                .ok_or("a family needs a child")?;
            children.push(Child { id: 0, name, look });
        }
        let playing = children
            .iter()
            .find(|c| c.id == saved.playing)
            .unwrap_or(&children[0])
            .id;
        let after = children.iter().map(|c| c.id + 1).max().unwrap_or_default();
        Ok(Self {
            children,
            playing,
            next_child: saved.next_child.max(after),
            grown_ups: saved.grown_ups,
            pin: saved.pin,
        })
    }
}

impl Default for Family {
    fn default() -> Self {
        Self {
            children: vec![Child::new(0)],
            playing: 0,
            next_child: 1,
            grown_ups: household(&[Role::Mom, Role::Dad]),
            pin: String::new(),
        }
    }
}

/// Whether these are the people of this household.
pub fn lives_in(people: &[GrownUp], roles: &[Role]) -> bool {
    people.iter().map(|g| g.role).eq(roles.iter().copied())
}

/// The people a household starts out as.
pub fn household(roles: &[Role]) -> Vec<GrownUp> {
    let seen = |i: usize| roles[..i].contains(&roles[i]);
    (0..roles.len())
        .map(|i| GrownUp::new(roles[i], seen(i)))
        .collect()
}

impl Family {
    pub fn children(&self) -> &[Child] {
        &self.children
    }

    fn position(&self, id: u32) -> Option<usize> {
        self.children.iter().position(|c| c.id == id)
    }

    /// The child whose turn it is.
    pub fn child(&self) -> &Child {
        &self.children[self.position(self.playing).unwrap_or_default()]
    }

    pub fn child_mut(&mut self) -> &mut Child {
        let at = self.position(self.playing).unwrap_or_default();
        &mut self.children[at]
    }

    /// Makes it this child's turn. Does nothing if there is no such child.
    pub fn play_as(&mut self, id: u32) {
        if self.position(id).is_some() {
            self.playing = id;
        }
    }

    pub fn has_room(&self) -> bool {
        self.children.len() < MAX_CHILDREN
    }

    /// Adds a brother or sister, still to be named, and makes it their turn.
    pub fn add_child(&mut self) {
        let child = Child::new(self.next_child);
        self.next_child += 1;
        self.playing = child.id;
        self.children.push(child);
    }

    /// Removes a child, but never the last one. If it was their turn, it is then
    /// the first child's.
    pub fn remove_child(&mut self, id: u32) {
        if self.children.len() > 1 {
            self.children.retain(|c| c.id != id);
            if self.playing == id {
                self.playing = self.children[0].id;
            }
        }
    }

    pub fn grown_ups(&self) -> &[GrownUp] {
        &self.grown_ups
    }

    pub fn look_mut(&mut self, grown_up: usize) -> Option<&mut Look> {
        self.grown_ups.get_mut(grown_up).map(|g| &mut g.look)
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

    /// Whether a saved family has everything the app relies on.
    pub fn complete(&self) -> bool {
        self.children.iter().all(|c| !c.name.is_empty())
            && valid_pin(&self.pin)
            && (1..=2).contains(&self.grown_ups.len())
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
        assert!(lives_in(f.grown_ups(), &[Role::Mom]));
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
        let mut f = Child::new(0);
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
        f.child_mut().set_name("Sam");
        for bad in ["", "123", "12345", "12a4", "١٢"] {
            f.pin = bad.to_owned();
            assert!(!f.complete(), "{bad}");
        }
        f.pin = "0042".to_owned();
        assert!(f.complete());
        f.set_household(&[]);
        assert!(!f.complete());
    }

    const OLD: &str = r#"{"name":"Ada","child":{"skin":4,"hair":"Bunches","hair_colour":3,
        "clothes":1,"glasses":true,"beard":false},"grown_ups":[{"role":"Mom","look":{"skin":2,
        "hair":"Long","hair_colour":2,"clothes":0,"glasses":false,"beard":false}}],"pin":"2580"}"#;

    #[test]
    fn a_family_saved_with_one_child_still_loads() {
        let f: Family = serde_json::from_str(OLD).unwrap();
        assert!(f.complete());
        assert_eq!((f.children().len(), f.child().id), (1, 0));
        assert_eq!((f.child().name.as_str(), f.pin.as_str()), ("Ada", "2580"));
        let look = f.child().look;
        assert_eq!(
            (look.skin(), look.hair, look.glasses),
            (4, Hair::Bunches, true)
        );
        assert_eq!(f.grown_ups().len(), 1);
        let again: Family = serde_json::from_str(&serde_json::to_string(&f).unwrap()).unwrap();
        assert_eq!(f, again);
    }

    #[test]
    fn a_family_without_a_child_does_not_load() {
        let none = r#"{"children":[],"grown_ups":[],"pin":"1234"}"#;
        assert!(serde_json::from_str::<Family>(none).is_err());
    }

    #[test]
    fn children_are_added_and_take_turns() {
        let mut f: Family = serde_json::from_str(OLD).unwrap();
        f.add_child();
        assert!(!f.complete(), "still to be named");
        f.child_mut().set_name("Bo");
        assert!(f.complete());
        assert_eq!((f.child().id, f.child().name.as_str()), (1, "Bo"));
        f.play_as(0);
        assert_eq!(f.child().name, "Ada");
        f.play_as(9);
        assert_eq!(f.child().name, "Ada", "there is no such child");
        for _ in 2..MAX_CHILDREN {
            assert!(f.has_room());
            f.add_child();
        }
        assert_eq!(f.children().len(), MAX_CHILDREN);
        assert!(!f.has_room());
    }

    #[test]
    fn a_removed_childs_number_is_never_used_again() {
        let mut f = Family::default();
        f.remove_child(0);
        assert_eq!(f.children().len(), 1, "never the last one");
        f.add_child();
        f.remove_child(1);
        assert_eq!(f.child().id, 0);
        f.add_child();
        assert_eq!(f.child().id, 2);
        f.remove_child(0);
        assert_eq!(f.child().id, 2);
        let f: Family = serde_json::from_str(&serde_json::to_string(&f).unwrap()).unwrap();
        let mut g = f.clone();
        g.add_child();
        assert_eq!(g.child().id, 3);
    }

    #[test]
    fn brothers_and_sisters_do_not_start_out_as_twins() {
        let looks: Vec<_> = (0..5).map(|id| Child::new(id).look).collect();
        assert!((1..5).all(|i| !looks[..i].contains(&looks[i])));
        assert_eq!(looks[0], Look::child());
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
    fn a_household_is_its_people_in_order() {
        for (name, roles) in HOUSEHOLDS {
            for (other, others) in HOUSEHOLDS {
                let same = lives_in(&household(roles), others);
                assert_eq!(same, name == other, "{name} and {other}");
            }
        }
    }

    #[test]
    fn whose_turn_it_was_is_remembered() {
        let mut f = Family::default();
        f.child_mut().set_name("Ada");
        f.add_child();
        f.add_child();
        f.play_as(1);
        let saved = serde_json::to_string(&f).unwrap();
        let again: Family = serde_json::from_str(&saved).unwrap();
        assert_eq!(again.child().id, 1);
        // Somebody who is no longer there gives way to the first.
        let gone = saved.replace(r#""playing":1"#, r#""playing":7"#);
        let again: Family = serde_json::from_str(&gone).unwrap();
        assert_eq!(again.child().id, 0);
    }

    #[test]
    fn removing_someone_else_leaves_the_turn_alone() {
        let mut f = Family::default();
        f.add_child();
        f.add_child();
        f.remove_child(1);
        assert_eq!(f.child().id, 2);
        assert_eq!(f.children().len(), 2);
    }

    #[test]
    fn a_household_of_three_is_not_complete() {
        let mut f = Family::default();
        f.child_mut().set_name("Sam");
        f.pin = "1234".to_owned();
        f.set_household(&[Role::Mom, Role::Dad, Role::Dad]);
        assert!(!f.complete());
    }

    #[test]
    fn the_sum_for_a_forgotten_pin_is_beyond_a_small_child() {
        let mut rng = fastrand::Rng::with_seed(1);
        for _ in 0..200 {
            let (a, b) = forgotten_pin_sum(&mut rng);
            assert!((12..=19).contains(&a) && (6..=9).contains(&b), "{a} x {b}");
        }
    }
}
