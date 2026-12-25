//! Letters drawn the way small children draw them: off to one side, big or
//! small, leaning, squashed, shaky, with parts that miss, overshoot or stay open.
//!
//! The wonkiness is made up and seeded, so results never change between runs. It
//! is not real handwriting: real drawings should replace it when there are some.
//! `cargo test -p lit-core --test wonky -- --nocapture` prints the figures.

use fastrand::Rng;
use lit_core::{
    drawing::Reading,
    strokes::{Point, Stroke, from_paths, strokes},
};

/// How wonky, in letter units: a small letter is 60 tall. Zero is perfect.
#[derive(Clone, Copy, Default)]
struct Hand {
    /// Where on the page, as a share of the letter's height.
    shift: f32,
    /// Bigger or smaller, up to this many doublings.
    size: f32,
    /// Squashed or stretched one way, up to this share.
    squash: f32,
    /// Sideways per unit of height.
    slant: f32,
    /// Degrees.
    turn: f32,
    /// Lines that wander instead of running true.
    wander: f32,
    /// Trembling from point to point.
    tremble: f32,
    /// Each stroke misses its place by this much.
    misplace: f32,
    /// Each stroke is bigger or smaller by this share.
    uneven: f32,
    /// Lines run on, or stop short, by this much.
    ends: f32,
    /// Rounds are left open by up to this share of the stroke.
    open: f32,
    /// Chance of lifting the finger part way, leaving a gap.
    lift: f32,
    /// Chance of running one stroke into the next.
    join: f32,
    /// Chance of drawing strokes in another order and direction.
    shuffle: f32,
    /// Chance of losing each point, as when a finger moves fast.
    skip: f32,
    /// Chance of a stray touch beside the letter.
    stray: f32,
}

const STEADY: Hand = Hand {
    shift: 1.0,
    size: 1.0,
    squash: 0.12,
    slant: 0.1,
    turn: 5.0,
    wander: 2.5,
    tremble: 0.7,
    misplace: 3.0,
    uneven: 0.07,
    ends: 5.0,
    open: 0.05,
    lift: 0.1,
    join: 0.3,
    shuffle: 0.3,
    skip: 0.4,
    stray: 0.0,
};
const WONKY: Hand = Hand {
    shift: 2.0,
    size: 1.5,
    squash: 0.25,
    slant: 0.2,
    turn: 10.0,
    wander: 5.0,
    tremble: 1.2,
    misplace: 6.0,
    uneven: 0.15,
    ends: 10.0,
    open: 0.1,
    lift: 0.2,
    join: 0.3,
    shuffle: 0.5,
    skip: 0.5,
    stray: 0.05,
};
const VERY_WONKY: Hand = Hand {
    shift: 2.0,
    size: 1.5,
    squash: 0.35,
    slant: 0.3,
    turn: 15.0,
    wander: 8.0,
    tremble: 1.5,
    misplace: 9.0,
    uneven: 0.22,
    ends: 15.0,
    open: 0.15,
    lift: 0.3,
    join: 0.3,
    shuffle: 0.5,
    skip: 0.5,
    stray: 0.1,
};

fn length(s: &[Point]) -> f32 {
    s.windows(2)
        .map(|w| (w[0].0 - w[1].0).hypot(w[0].1 - w[1].1))
        .sum()
}

/// A point every 2 units or so, as a finger would leave.
fn dense(s: &[Point]) -> Stroke {
    let mut out = vec![s[0]];
    for w in s.windows(2) {
        let n = (length(w) / 2.0).ceil().max(1.0) as u16;
        out.extend((1..=n).map(|i| {
            let t = f32::from(i) / f32::from(n);
            (
                w[0].0 + (w[1].0 - w[0].0) * t,
                w[0].1 + (w[1].1 - w[0].1) * t,
            )
        }));
    }
    out
}

fn draw(ch: char, hand: &Hand, seed: u64) -> Vec<Stroke> {
    let mut rng = Rng::with_seed(seed * 7919 + ch as u64);
    distort(strokes(ch), hand, &mut rng)
}

fn distort(shape: Vec<Stroke>, hand: &Hand, rng: &mut Rng) -> Vec<Stroke> {
    fn r(rng: &mut Rng, size: f32) -> f32 {
        (rng.f32() * 2.0 - 1.0) * size
    }
    let mut out: Vec<Stroke> = Vec::new();
    for s in shape {
        if length(&s) < 5.0 {
            let (dx, dy) = (r(rng, hand.misplace * 1.5), r(rng, hand.misplace * 1.5));
            out.push(s.iter().map(|p| (p.0 + dx, p.1 + dy)).collect());
            continue;
        }
        let mut s = dense(&s);
        // Stop short, stay open, or run on.
        let cut = (r(rng, hand.ends) / 2.0).max(0.0) as usize
            + if length(&s) > 120.0 {
                (rng.f32() * hand.open * s.len() as f32) as usize
            } else {
                0
            };
        s.truncate((s.len() - cut).max(6));
        let (a, b) = (s[s.len() - 5], s[s.len() - 1]);
        let more = r(rng, hand.ends).max(0.0) / length(&[a, b]).max(1.0);
        s.push((b.0 + (b.0 - a.0) * more, b.1 + (b.1 - a.1) * more));
        s = dense(&s);
        // Misplace and resize this stroke about its own middle.
        let mid = s[s.len() / 2];
        let k = 1.0 + r(rng, hand.uneven);
        let (dx, dy) = (r(rng, hand.misplace), r(rng, hand.misplace));
        // Two slow waves each way make the line wander.
        let waves: Vec<[f32; 3]> = (0..4)
            .map(|_| {
                [
                    r(rng, hand.wander) / 1.4,
                    0.02 + rng.f32() * 0.05,
                    rng.f32() * 6.3,
                ]
            })
            .collect();
        for (i, p) in s.iter_mut().enumerate() {
            let at = i as f32 * 2.0;
            let w = |n: usize| waves[n][0] * (at * waves[n][1] + waves[n][2]).sin();
            *p = (
                mid.0 + (p.0 - mid.0) * k + dx + w(0) + w(1) + r(rng, hand.tremble),
                mid.1 + (p.1 - mid.1) * k + dy + w(2) + w(3) + r(rng, hand.tremble),
            );
        }
        let near = out
            .last()
            .and_then(|o: &Stroke| o.last())
            .is_some_and(|e| length(&[*e, s[0]]) < 45.0);
        if near && length(out.last().unwrap()) > 5.0 && rng.f32() < hand.join {
            out.last_mut().unwrap().extend(s);
        } else if rng.f32() < hand.lift && s.len() > 20 {
            let at = s.len() / 4 + rng.usize(..s.len() / 2);
            let rest = s.split_off(at + 3);
            s.truncate(at);
            out.extend([s, rest]);
        } else {
            out.push(s);
        }
    }
    if rng.f32() < hand.shuffle {
        rng.shuffle(&mut out);
        for s in &mut out {
            if rng.bool() {
                s.reverse();
            }
        }
    }
    if rng.f32() < hand.stray {
        let (x, y) = (r(rng, 60.0) + 35.0, r(rng, 70.0) + 60.0);
        out.push(vec![(x, y), (x + 1.0, y + 1.0)]);
    }
    for s in &mut out {
        if s.len() > 8 {
            let last = s.len() - 1;
            let mut i = 0;
            s.retain(|_| {
                i += 1;
                i == 1 || i > last || rng.f32() >= hand.skip
            });
        }
    }
    // The whole letter: lean, turn, squash, resize and move.
    let slant = r(rng, hand.slant);
    let (sin, cos) = r(rng, hand.turn).to_radians().sin_cos();
    let squash = (1.0 + hand.squash).powf(r(rng, 1.0));
    let size = 2.0 * 2_f32.powf(r(rng, hand.size));
    let (dx, dy) = (r(rng, hand.shift) * 100.0, r(rng, hand.shift) * 100.0);
    for p in out.iter_mut().flatten() {
        let (x, y) = ((p.0 + (70.0 - p.1) * slant) * squash, p.1 / squash);
        *p = (
            (x * cos - y * sin) * size + dx,
            (x * sin + y * cos) * size + dy,
        );
    }
    out
}

const TRIES: u64 = 30;
const LETTERS: std::ops::RangeInclusive<char> = 'a'..='z';

fn passes(drawing: &[Stroke], want: char) -> bool {
    Reading::new(drawing).is_some_and(|r| r.passes_as(want))
}

/// Draws each letter many times. Gives the percentage that pass as each letter:
/// `table[drawn][wanted]`.
fn table(hand: &Hand) -> Vec<Vec<f32>> {
    let row = |drawn: char| {
        let readings: Vec<Reading> = (0..TRIES)
            .map(|s| Reading::new(&draw(drawn, hand, s)).expect("enough ink"))
            .collect();
        let share = |want| {
            let ok = readings.iter().filter(|r| r.passes_as(want)).count();
            ok as f32 * 100.0 / TRIES as f32
        };
        LETTERS.map(share).collect()
    };
    LETTERS.map(row).collect()
}

/// Percentage of right letters accepted, for each letter.
fn right(table: &[Vec<f32>]) -> Vec<f32> {
    (0..26).map(|i| table[i][i]).collect()
}

/// Wrong letters accepted, worst first: percentage, drawn, wanted.
fn wrong(table: &[Vec<f32>]) -> Vec<(f32, char, char)> {
    let mut all: Vec<_> = LETTERS
        .zip(table)
        .flat_map(|(drawn, row)| LETTERS.zip(row).map(move |(want, r)| (*r, drawn, want)))
        .filter(|(_, drawn, want)| drawn != want)
        .collect();
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    all
}

fn mean(of: impl ExactSizeIterator<Item = f32>) -> f32 {
    let n = of.len() as f32;
    of.sum::<f32>() / n
}

fn show(name: &str, table: &[Vec<f32>]) {
    let each = right(table);
    let each: String = LETTERS
        .zip(each)
        .map(|(c, r)| format!(" {c}{r:.0}"))
        .collect();
    let wrong = wrong(table);
    let pairs: Vec<String> = wrong
        .iter()
        .filter(|w| w.0 >= 5.0)
        .map(|(r, drawn, want)| format!("{drawn} as {want} {r:.0}"))
        .collect();
    println!(
        "{name}: {:.1}% accepted,{each}\n  {:.2}% of wrong letters accepted, {pairs:?}",
        mean(right(table).into_iter()),
        mean(wrong.iter().map(|w| w.0))
    );
}

/// Checks one hand: how many right letters must pass, over all and for each.
fn accepted(name: &str, hand: &Hand, all: f32, each: f32) {
    let table = table(hand);
    show(name, &table);
    let right = right(&table);
    assert!(right.iter().all(|r| *r >= each), "{name}: {right:?}");
    assert!(mean(right.into_iter()) >= all, "{name}");
    // However bad the hand, other letters are still told apart.
    let wrong = wrong(&table);
    assert!(mean(wrong.iter().map(|w| w.0)) < 1.0, "{name}");
    assert!(wrong[0].0 <= 40.0, "{name}: {:?}", wrong[0]);
}

// Apart, so that they run at the same time.
#[test]
fn steady_letters_are_accepted() {
    accepted("steady", &STEADY, 99.5, 95.0);
}

#[test]
fn wonky_letters_are_accepted() {
    accepted("wonky", &WONKY, 98.0, 90.0);
}

#[test]
fn very_wonky_letters_are_accepted() {
    accepted("very wonky", &VERY_WONKY, 88.0, 65.0);
}

/// One fault at a time, as bad as it gets.
#[test]
fn no_single_fault_spoils_a_letter() {
    let (z, w) = (Hand::default(), VERY_WONKY);
    for (name, hand) in [
        (
            "off to one side",
            Hand {
                shift: w.shift,
                ..z
            },
        ),
        ("big or small", Hand { size: w.size, ..z }),
        (
            "squashed",
            Hand {
                squash: w.squash,
                ..z
            },
        ),
        (
            "leaning",
            Hand {
                slant: w.slant,
                ..z
            },
        ),
        ("turned", Hand { turn: w.turn, ..z }),
        (
            "wandering",
            Hand {
                wander: w.wander,
                ..z
            },
        ),
        (
            "trembling",
            Hand {
                tremble: w.tremble,
                ..z
            },
        ),
        (
            "misplaced parts",
            Hand {
                misplace: w.misplace,
                ..z
            },
        ),
        (
            "uneven parts",
            Hand {
                uneven: w.uneven,
                ..z
            },
        ),
        ("short or long ends", Hand { ends: w.ends, ..z }),
        ("open rounds", Hand { open: w.open, ..z }),
        ("lifted finger", Hand { lift: 1.0, ..z }),
        ("joined up", Hand { join: 1.0, ..z }),
        ("another order", Hand { shuffle: 1.0, ..z }),
        ("fast finger", Hand { skip: w.skip, ..z }),
        ("stray touch", Hand { stray: 1.0, ..z }),
    ] {
        let tries = 8;
        let share = |c| {
            let ok = (0..tries)
                .filter(|&s| passes(&draw(c, &hand, s), c))
                .count();
            ok as f32 * 100.0 / tries as f32
        };
        let each: Vec<(char, f32)> = LETTERS.map(|c| (c, share(c))).collect();
        let all = mean(each.iter().map(|e| e.1));
        let low: Vec<_> = each.iter().filter(|e| e.1 < 100.0).collect();
        println!("{name}: {all:.1}% {low:?}");
        assert!(all >= 97.0, "{name}: {low:?}");
    }
}

/// Copying over the letter shown underneath: the right place and size, but shaky.
#[test]
fn tracing_is_accepted() {
    let tracing = Hand {
        wander: 8.0,
        tremble: 1.5,
        misplace: 6.0,
        ends: 15.0,
        open: 0.1,
        lift: 0.3,
        skip: 0.5,
        ..Hand::default()
    };
    let right = right(&table(&tracing));
    println!("tracing: {right:?}");
    assert!(mean(right.into_iter()) >= 99.0);
}

#[test]
fn other_ways_to_write_a_letter_are_accepted() {
    for (want, paths) in [
        ('t', "M24 10 L24 100 | M6 42 L44 42"),
        ('t', "M24 10 L24 100 | M2 60 L48 60"),
        (
            'y',
            "M8 40 L8 60 C8 84 50 84 50 60 | M50 40 L50 112 C50 142 20 142 10 130",
        ),
        ('y', "M6 40 L32 98 L60 40 | M32 98 L20 135"),
        ('u', "M10 40 L10 70 C10 108 56 108 56 70 L56 40"),
        ('w', "M4 40 C4 110 44 110 44 60 C44 110 84 110 84 40"),
        ('i', "M10 40 L10 100 | M10 20 A6 6 0 1 0 10.1 20"),
        ('j', "M26 40 L26 114 C26 134 12 138 2 130"),
        ('k', "M10 0 L10 100 | M50 40 L12 70 L54 100"),
        ('q', "M62 57 A30 30 0 1 0 62 83 | M65 40 L65 140 L80 125"),
        ('a', "M60 45 C20 25 0 60 10 85 C25 110 60 90 62 45 L62 100"),
        ('b', "M10 0 L10 100 C70 110 70 40 10 60"),
        ('d', "M60 0 L60 100 C0 110 0 40 60 60"),
        ('p', "M10 40 L10 140 | M10 45 C70 35 70 105 10 95"),
        ('n', "M10 40 L10 100 L10 50 C30 30 50 40 50 100"),
        ('s', "M52 46 L14 50 L50 80 L10 96"),
        ('l', "M10 0 L10 90 C10 100 20 100 26 96"),
    ] {
        assert!(passes(&from_paths(paths), want), "{want}: {paths}");
    }
}

/// Reversals are normal at this age. Only those that make another letter matter.
#[test]
fn b_d_p_and_q_are_told_apart() {
    let mirrored = |c, hand: &Hand, seed| -> Vec<Stroke> {
        let flip = |s: Stroke| s.into_iter().map(|(x, y)| (-x, y)).collect();
        draw(c, hand, seed).into_iter().map(flip).collect()
    };
    for (want, drawn) in [('b', 'd'), ('d', 'b'), ('p', 'q'), ('q', 'p')] {
        for seed in 0..TRIES {
            assert!(
                !passes(&draw(drawn, &WONKY, seed), want),
                "{drawn} as {want}"
            );
        }
    }
    let kept: String = LETTERS
        .filter(|c| passes(&mirrored(*c, &Hand::default(), 0), *c))
        .collect();
    println!("pass when mirrored: {kept}");
    assert_eq!(kept, "efgilmnostuvwxy");
}

/// The other hand rests on the screen and lifts off again, over and over.
#[test]
fn a_resting_hand_does_not_matter() {
    for c in LETTERS {
        let mut drawing = draw(c, &STEADY, 0);
        let (x, y) = drawing[0][0];
        drawing.extend((0..4_u8).map(|i| {
            let at = (x + 250.0 + f32::from(i), y + 300.0);
            vec![at, (at.0, at.1 + 1.0)]
        }));
        assert!(passes(&drawing, c), "{c}");
    }
}

#[test]
fn part_of_a_letter_is_not_enough() {
    let line = from_paths("M0 0 L0 60");
    let can_be_a_line: String = LETTERS.filter(|c| passes(&line, *c)).collect();
    assert_eq!(can_be_a_line, "l");
    let mut enough = String::new();
    for c in LETTERS.filter(|c| strokes(*c).len() > 1) {
        for part in strokes(c) {
            if passes(&[part], c) {
                enough.push(c);
            }
        }
    }
    // The hump of an `n`, the cup of a `u` and the hooks of `j` and `r` are nearly
    // the whole letter.
    assert_eq!(enough, "jnru");
}

#[test]
fn other_shapes_are_not_letters() {
    for (what, paths) in [
        ("triangle", "M30 0 L60 60 L0 60 L30 0"),
        ("level line", "M0 0 L60 0"),
        ("slash", "M0 60 L60 0"),
        ("zigzag", "M0 0 L10 60 L20 0 L30 60 L40 0 L50 60 L60 0"),
        ("wave", "M0 30 C10 0 20 0 30 30 C40 60 50 60 60 30"),
        ("equals sign", "M0 0 L60 0 | M0 30 L60 30"),
        ("corner", "M0 0 L0 60 L60 60"),
        ("A", "M0 100 L30 0 L60 100 | M14 60 L46 60"),
        ("H", "M0 0 L0 100 | M60 0 L60 100 | M0 50 L60 50"),
    ] {
        let like: String = LETTERS.filter(|c| passes(&from_paths(paths), *c)).collect();
        assert_eq!(like, "", "{what}");
    }
}

#[test]
fn scribbles_are_refused() {
    let dense: Stroke = (0..200_u8)
        .map(|i| f32::from(i) * 0.35)
        .map(|t| (50.0 + 45.0 * (t * 1.3).sin(), 50.0 + 45.0 * (t * 0.9).cos()))
        .collect();
    let like: String = LETTERS
        .filter(|c| passes(std::slice::from_ref(&dense), *c))
        .collect();
    assert_eq!(like, "");
    // A finger that wanders about now and then makes something like a letter.
    let scrawls = 100;
    let passed: usize = (0..scrawls)
        .filter_map(|seed| Reading::new(&[scrawl(seed)]))
        .map(|r| LETTERS.filter(|c| r.passes_as(*c)).count())
        .sum();
    let rate = passed as f32 * 100.0 / (26 * scrawls) as f32;
    println!("scrawls accepted: {rate:.1}%");
    assert!(rate < 3.0);
}

fn scrawl(seed: u64) -> Stroke {
    let mut rng = Rng::with_seed(seed);
    let wild = 0.1 + rng.f32() * 0.5;
    let (mut at, mut angle, mut turn) = ((50.0_f32, 50.0_f32), 0.0_f32, 0.0);
    (0..40 + rng.usize(..120))
        .map(|_| {
            turn = turn * 0.8 + (rng.f32() - 0.5) * wild;
            angle += turn;
            at.0 = (at.0 + angle.cos() * 5.0).clamp(0.0, 100.0);
            at.1 = (at.1 + angle.sin() * 5.0).clamp(0.0, 100.0);
            at
        })
        .collect()
}

#[test]
fn a_tap_is_not_a_letter() {
    assert!(Reading::new(&[vec![(5.0, 5.0)]]).is_none());
    assert!(Reading::new(&[]).is_none());
}

/// A `3` looks a lot like an `s`, but is not one. Other digits can come close to
/// a letter when wobbly (a `5` and an `s`), so a few may pass.
#[test]
fn digits_are_not_letters() {
    let mut passed = Vec::new();
    for digit in "23456789".chars() {
        for seed in 0..TRIES {
            let drawing = draw(digit, &WONKY, seed);
            passed.extend(LETTERS.filter(|c| passes(&drawing, *c)).map(|c| (digit, c)));
        }
    }
    println!("digits passed as letters: {passed:?}");
    assert!(passed.iter().all(|p| p.0 != '3'), "{passed:?}");
    assert!(passed.len() * 40 <= 8 * TRIES as usize, "{passed:?}");
}
