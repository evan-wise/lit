//! A whole colour scheme grown from a child's favourite colour.
//!
//! Colours are compared in OKLCH, where equal steps look equal: `l` is
//! lightness, `c` is strength and `h` is the hue in degrees.

/// Offered to the child, in display order.
pub const FAVOURITES: [(&str, &str); 8] = [
    ("red", "#f5333f"),
    ("orange", "#ff7d1f"),
    ("yellow", "#ffd21f"),
    ("green", "#17b26a"),
    ("turquoise", "#16c5c0"),
    ("blue", "#2a6bff"),
    ("purple", "#8247f5"),
    ("pink", "#ff7ab8"),
];
/// What can stand next to the favourite.
const COMPANIONS: [&str; 6] = [
    "#f5333f", "#2a6bff", "#17b26a", "#ff7d1f", "#8247f5", "#2cc4f2",
];
const YELLOW_SKY: &str = "#ffd21f";
const BLUE_SKY: &str = "#2cc4f2";

/// A colour and the darker one used for its sides and backs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Paint {
    pub front: String,
    pub back: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Palette {
    pub sky: &'static str,
    /// Behind a celebration: neither the sky nor common in pictures.
    pub stage: &'static str,
    /// The favourite first, then three that stand well apart from it.
    pub paints: [Paint; 4],
    /// The favourite, pale: for a turned-down corner.
    pub pale: String,
}

impl Palette {
    /// `favourite` is a `#rrggbb` colour. Returns `None` for anything else.
    pub fn new(favourite: &str) -> Option<Self> {
        let given = Lch::parse(favourite)?;
        // Keep clear of the dark outlines at one end and white paper at the other.
        let fav = Lch {
            l: given.l.clamp(0.5, 0.9),
            ..given
        };
        let (sky, stage) = if fav.hue_gap(Lch::parse(YELLOW_SKY)?) < 45.0 {
            (BLUE_SKY, "#b9a2ff")
        } else {
            (YELLOW_SKY, BLUE_SKY)
        };
        let mut chosen = [fav; 4];
        let mut pool: Vec<Lch> = COMPANIONS
            .iter()
            .filter(|c| **c != sky)
            .filter_map(|c| Lch::parse(c))
            .collect();
        for n in 1..chosen.len() {
            let apart = |c: &Lch| {
                chosen[..n]
                    .iter()
                    .map(|o| c.hue_gap(*o))
                    .fold(360.0, f32::min)
            };
            let best = (0..pool.len()).max_by(|&a, &b| apart(&pool[a]).total_cmp(&apart(&pool[b])));
            chosen[n] = pool.swap_remove(best?);
        }
        let paints = chosen.map(|c| Paint {
            front: c.hex(),
            back: c.shade().hex(),
        });
        Some(Self {
            sky,
            stage,
            paints,
            pale: Lch {
                l: 0.93,
                c: fav.c.min(0.09),
                ..fav
            }
            .hex(),
        })
    }
}

#[derive(Debug, Clone, Copy)]
struct Lch {
    l: f32,
    c: f32,
    h: f32,
}

impl Lch {
    fn parse(hex: &str) -> Option<Self> {
        let digits = hex.strip_prefix('#').filter(|d| d.len() == 6)?;
        let n = u32::from_str_radix(digits, 16).ok()?;
        let [_, r, g, b] = n.to_be_bytes().map(|v| {
            let v = f32::from(v) / 255.0;
            if v <= 0.040_45 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        });
        let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
        let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
        let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
        let a = 1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s;
        let q = 0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s;
        Some(Self {
            l: 0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
            c: a.hypot(q),
            h: q.atan2(a).to_degrees(),
        })
    }

    /// Degrees between two hues. Greys have none, so they clash with nothing.
    fn hue_gap(self, other: Self) -> f32 {
        if self.c.min(other.c) < 0.04 {
            return 180.0;
        }
        let gap = (self.h - other.h).rem_euclid(360.0);
        gap.min(360.0 - gap)
    }

    fn shade(self) -> Self {
        Self {
            l: self.l * 0.66,
            c: self.c * 0.85,
            h: self.h,
        }
    }

    /// Weakens the colour until a screen can show it.
    fn hex(self) -> String {
        // No colour on a screen is stronger than 100 of these steps.
        let weaker = (0..100_u8).map(|n| (self.c - 0.004 * f32::from(n)).max(0.0));
        let [r, g, b] = weaker
            .map(|c| Self { c, ..self }.linear())
            .find(|rgb| rgb.iter().all(|v| (-0.001..=1.001).contains(v)))
            .unwrap_or_else(|| Self { c: 0.0, ..self }.linear())
            .map(|v| {
                let v = v.clamp(0.0, 1.0);
                let v = if v <= 0.003_130_8 {
                    v * 12.92
                } else {
                    1.055 * v.powf(1.0 / 2.4) - 0.055
                };
                (v * 255.0).round() as u8
            });
        format!("#{r:02x}{g:02x}{b:02x}")
    }

    fn linear(self) -> [f32; 3] {
        let (q, a) = self.h.to_radians().sin_cos();
        let (a, q) = (a * self.c, q * self.c);
        let l = (self.l + 0.396_337_78 * a + 0.215_803_76 * q).powi(3);
        let m = (self.l - 0.105_561_346 * a - 0.063_854_17 * q).powi(3);
        let s = (self.l - 0.089_484_18 * a - 1.291_485_5 * q).powi(3);
        [
            4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s,
            -1.268_438 * l + 2.609_757_4 * m - 0.341_319_38 * s,
            -0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all_kinds() -> impl Iterator<Item = String> {
        let odd = ["#000000", "#ffffff", "#808080", "#6b3f1d", "#001040"];
        FAVOURITES
            .iter()
            .map(|(_, hex)| *hex)
            .chain(odd)
            .map(str::to_owned)
    }

    #[test]
    fn a_bright_favourite_is_kept_as_it_is() {
        for (name, hex) in FAVOURITES {
            let front = Palette::new(hex).unwrap().paints[0].front.clone();
            let close = front.bytes().zip(hex.bytes()).filter(|(a, b)| a == b);
            assert!(close.count() >= 5, "{name}: {hex} became {front}");
        }
    }

    #[test]
    fn paints_are_easy_to_tell_apart() {
        for fav in all_kinds() {
            let p = Palette::new(&fav).unwrap();
            let seen: Vec<Lch> = p
                .paints
                .iter()
                .map(|c| Lch::parse(&c.front).unwrap())
                .collect();
            // The first three are used for answers side by side.
            for (i, a) in seen[..3].iter().enumerate() {
                for b in &seen[i + 1..3] {
                    assert!(a.hue_gap(*b) > 50.0, "{fav}: {:?}", p.paints);
                }
            }
            let sky = Lch::parse(p.sky).unwrap();
            assert!(seen[0].hue_gap(sky) > 25.0, "{fav} is lost against the sky");
        }
    }

    #[test]
    fn backs_are_clearly_darker() {
        for fav in all_kinds() {
            for c in Palette::new(&fav).unwrap().paints {
                let (front, back) = (Lch::parse(&c.front).unwrap(), Lch::parse(&c.back).unwrap());
                assert!(front.l - back.l > 0.12, "{fav}: {c:?}");
            }
        }
    }

    #[test]
    fn nonsense_is_refused() {
        for bad in ["", "red", "#fff", "#gggggg", "#ééé"] {
            assert_eq!(Palette::new(bad), None, "{bad}");
        }
    }

    #[test]
    fn colours_survive_the_trip_there_and_back() {
        for (name, hex) in FAVOURITES {
            let back = Lch::parse(hex).unwrap().hex();
            for i in [1, 3, 5] {
                let part = |s: &str| i32::from_str_radix(&s[i..i + 2], 16).unwrap();
                assert!((part(hex) - part(&back)).abs() <= 2, "{name}: {back}");
            }
        }
    }

    /// Figures for these are published with the OKLCH colour space.
    #[test]
    fn colours_are_measured_as_others_measure_them() {
        for (hex, l, c, h) in [
            ("#ff0000", 0.628, 0.258, 29.2),
            ("#00ff00", 0.866, 0.295, 142.5),
            ("#0000ff", 0.452, 0.313, 264.1),
            ("#ffffff", 1.0, 0.0, 0.0),
            ("#0a0a0a", 0.145, 0.0, 0.0),
        ] {
            let got = Lch::parse(hex).unwrap();
            assert!((got.l - l).abs() < 0.002, "{hex}: {got:?}");
            assert!((got.c - c).abs() < 0.002, "{hex}: {got:?}");
            let turned = (got.h - h).rem_euclid(360.0);
            assert!(
                c == 0.0 || !(0.5..359.5).contains(&turned),
                "{hex}: {got:?}"
            );
        }
    }

    #[test]
    fn hues_are_compared_the_short_way_round() {
        let hue = |h| Lch { l: 0.7, c: 0.2, h };
        for (a, b, gap) in [
            (10.0, 350.0, 20.0),
            (-170.0, 170.0, 20.0),
            (0.0, 180.0, 180.0),
            (30.0, 100.0, 70.0),
        ] {
            assert!((hue(a).hue_gap(hue(b)) - gap).abs() < 0.01, "{a} and {b}");
            assert!((hue(b).hue_gap(hue(a)) - gap).abs() < 0.01, "{b} and {a}");
        }
    }

    /// The very colours children see, so that a slip in the sums is noticed.
    #[test]
    fn blue_makes_these_colours() {
        let p = Palette::new("#2a6bff").unwrap();
        let seen: Vec<_> = p
            .paints
            .iter()
            .map(|c| (c.front.as_str(), c.back.as_str()))
            .collect();
        assert_eq!(
            (p.sky, p.stage, p.pale.as_str()),
            ("#ffd21f", "#2cc4f2", "#dde8fd")
        );
        assert_eq!(
            seen,
            [
                ("#2a6bff", "#0030a8"),
                ("#ff7d1f", "#954300"),
                ("#17b26a", "#026539"),
                ("#2cc4f2", "#016f8d"),
            ]
        );
    }
}
