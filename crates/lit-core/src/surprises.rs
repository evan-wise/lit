//! What turns up as a child learns: new places, and things for Wiz to wear.
//!
//! None of it is promised, counted or shown before it is there, so that it stays a
//! nice surprise and never becomes what learning is for
//! (`docs/research/early-reading.md`). Nothing found is ever taken away again.

use serde::{Deserialize, Serialize};

/// Where home is. The next opens once everything in the windows of this one is known.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Place {
    /// Small letters in the windows.
    #[default]
    Street,
    /// Capitals.
    Seaside,
    /// Pictures of words.
    Woods,
}

impl Place {
    pub const ALL: [Self; 3] = [Self::Street, Self::Seaside, Self::Woods];

    /// The place with this number, or the last there is.
    pub(crate) fn numbered(n: u8) -> Self {
        let last = Self::ALL.len() - 1;
        Self::ALL[usize::from(n).min(last)]
    }

    pub(crate) fn number(self) -> u8 {
        self as u8
    }

    pub(crate) fn next(self) -> Option<Self> {
        Self::ALL.get(self as usize + 1).copied()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hat {
    Party,
    Bobble,
    Bow,
    Top,
    Crown,
    Flower,
    Pirate,
    Chef,
    Wizard,
}

/// The frames Wiz sees through. He is never without.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Glasses {
    /// His own.
    #[default]
    Round,
    Star,
    Heart,
    Square,
    Flower,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Garment {
    Hat(Hat),
    Glasses(Glasses),
}

/// In the order they are found. Saved by position, so only ever add to the end.
pub const WARDROBE: [Garment; 13] = [
    Garment::Hat(Hat::Party),
    Garment::Glasses(Glasses::Star),
    Garment::Hat(Hat::Bobble),
    Garment::Hat(Hat::Bow),
    Garment::Glasses(Glasses::Heart),
    Garment::Hat(Hat::Top),
    Garment::Hat(Hat::Pirate),
    Garment::Glasses(Glasses::Square),
    Garment::Hat(Hat::Flower),
    Garment::Hat(Hat::Chef),
    Garment::Glasses(Glasses::Flower),
    Garment::Hat(Hat::Crown),
    Garment::Hat(Hat::Wizard),
];

/// How many things a child does reliably before the next garment turns up, when there
/// are this many already. Close together at first, then further apart.
pub(crate) fn settled_for(found: u8) -> usize {
    let n = usize::from(found);
    4 + n * 6 + n * n / 2
}

/// What Wiz has on, by position in `WARDROBE`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Outfit {
    #[serde(default)]
    hat: Option<u8>,
    #[serde(default)]
    glasses: Option<u8>,
}

impl Outfit {
    fn garment(at: Option<u8>) -> Option<Garment> {
        WARDROBE.get(usize::from(at?)).copied()
    }

    pub fn hat(self) -> Option<Hat> {
        match Self::garment(self.hat) {
            Some(Garment::Hat(hat)) => Some(hat),
            _ => None,
        }
    }

    pub fn glasses(self) -> Glasses {
        match Self::garment(self.glasses) {
            Some(Garment::Glasses(glasses)) => glasses,
            _ => Glasses::Round,
        }
    }

    pub fn wears(self, garment: Garment) -> bool {
        match garment {
            Garment::Hat(hat) => self.hat() == Some(hat),
            Garment::Glasses(glasses) => self.glasses() == glasses,
        }
    }

    /// Puts this on, or takes it off if he has it on. Takes the place of another hat, or
    /// of other glasses.
    #[must_use]
    pub fn change(mut self, garment: Garment) -> Self {
        let at = WARDROBE.iter().position(|g| *g == garment);
        let at = at.and_then(|i| u8::try_from(i).ok());
        let at = at.filter(|_| !self.wears(garment));
        match garment {
            Garment::Hat(_) => self.hat = at,
            Garment::Glasses(_) => self.glasses = at,
        }
        self
    }
}

/// Something that has just turned up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Surprise {
    Place(Place),
    Garment(Garment),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_garment_can_be_put_on_and_taken_off() {
        for g in WARDROBE {
            let on = Outfit::default().change(g);
            assert!(on.wears(g), "{g:?}");
            assert_eq!(on.change(g), Outfit::default(), "{g:?}");
        }
    }

    #[test]
    fn a_hat_goes_with_glasses_but_not_with_another_hat() {
        let party = Garment::Hat(Hat::Party);
        let crown = Garment::Hat(Hat::Crown);
        let stars = Garment::Glasses(Glasses::Star);
        let o = Outfit::default().change(party).change(stars).change(crown);
        assert_eq!((o.hat(), o.glasses()), (Some(Hat::Crown), Glasses::Star));
        assert!(!o.wears(party));
    }

    #[test]
    fn what_was_saved_by_another_version_is_never_nonsense() {
        let o: Outfit = serde_json::from_str(r#"{"hat":1,"glasses":200}"#).unwrap();
        assert_eq!((o.hat(), o.glasses()), (None, Glasses::Round));
        assert_eq!(
            serde_json::from_str::<Outfit>("{}").unwrap(),
            Outfit::default()
        );
        assert_eq!(Place::numbered(99), Place::Woods);
        for p in Place::ALL {
            assert_eq!(Place::numbered(p.number()), p);
        }
    }

    #[test]
    fn garments_come_further_and_further_apart() {
        let gaps: Vec<usize> = (0..WARDROBE.len() as u8)
            .map(|n| settled_for(n + 1) - settled_for(n))
            .collect();
        assert!(gaps.is_sorted(), "{gaps:?}");
    }
}
