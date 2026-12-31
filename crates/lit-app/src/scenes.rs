//! The picture on each page of a story, put together from drawn parts.

use dioxus::prelude::*;
use lit_core::surprises::Outfit;

use crate::art::{Mood, Wiz};

#[derive(Clone, Copy)]
enum Thing {
    /// From `props.svg`, standing on its spot.
    Prop(&'static str),
    /// From `pictures.svg`, centred on its spot.
    Pic(&'static str),
    /// A sitting body in this colour, with paws in the other.
    Body(&'static str, &'static str),
    /// Standing on his spot, with this many folds.
    Wiz(u8, Mood),
}
use Mood::{Asleep, Happy, Joy, Leaning};
use Thing::{Body, Pic, Prop, Wiz as Worm};

/// A thing, where it is, how large, and how far it leans in degrees.
type Placed = (Thing, i16, i16, f32, i16);

#[derive(Clone, Copy)]
enum Place {
    Indoors,
    Outdoors,
    Night,
    Sea,
}

/// Where the floor begins. Every scene is 800 by 500.
const FLOOR: i16 = 410;

const MUG: [(Place, &[Placed]); 6] = [
    (
        Place::Indoors,
        &[
            (Worm(3, Happy), 390, 330, 1.0, 0),
            (Prop("mug"), 390, 450, 1.1, 0),
        ],
    ),
    (
        Place::Indoors,
        &[
            (Worm(3, Leaning), 390, 330, 1.0, 0),
            (Prop("mug"), 390, 450, 1.1, 0),
            (Prop("steam"), 170, 250, 1.0, 0),
            (Prop("steam"), 650, 220, 1.0, 0),
        ],
    ),
    (
        Place::Indoors,
        &[
            (Prop("mug"), 200, 450, 0.8, 0),
            (Prop("steam"), 190, 270, 0.6, 0),
            (Prop("hop"), 380, 270, 1.0, 0),
            (Worm(4, Joy), 580, 350, 1.0, 14),
        ],
    ),
    (
        Place::Indoors,
        &[
            (Worm(2, Happy), 400, 455, 1.1, 0),
            (Pic("hat"), 415, 175, 1.65, -4),
        ],
    ),
    (
        Place::Indoors,
        &[
            (Pic("hat"), 400, 345, 1.6, 0),
            (Body("#ff7d1f", "#fff"), 400, 235, 0.9, 0),
            (Pic("cat"), 400, 115, 1.0, 0),
        ],
    ),
    (
        Place::Indoors,
        &[
            (Worm(4, Joy), 300, 450, 1.1, 0),
            (Pic("hat"), 320, 110, 1.2, -8),
            (Body("#ff7d1f", "#fff"), 620, 270, 0.8, 16),
            (Pic("cat"), 650, 160, 0.95, 16),
        ],
    ),
];

const BUS: [(Place, &[Placed]); 6] = [
    (
        Place::Outdoors,
        &[
            (Prop("hut"), 660, 420, 1.15, 0),
            (Prop("bus"), 290, 450, 0.95, 0),
        ],
    ),
    (
        Place::Outdoors,
        &[
            (Prop("bus"), 400, 460, 1.3, 0),
            (Pic("dog"), 120, 225, 0.5, 0),
            (Pic("pig"), 260, 225, 0.52, 0),
        ],
    ),
    (
        Place::Outdoors,
        &[
            (Prop("bus"), 400, 460, 1.3, 0),
            (Pic("dog"), 120, 225, 0.5, 0),
            (Pic("pig"), 260, 225, 0.52, 0),
            (Prop("hen"), 400, 262, 0.42, 0),
            (Worm(1, Happy), 536, 285, 0.5, 0),
        ],
    ),
    (
        Place::Indoors,
        &[
            (Prop("seat"), 400, 460, 1.3, 0),
            (Prop("hen"), 660, 380, 0.8, 8),
            (Body("#ff7ab8", "#ffb3d6"), 330, 440, 2.1, 0),
            (Pic("pig"), 330, 150, 1.5, 0),
        ],
    ),
    (
        Place::Outdoors,
        &[
            (Worm(4, Joy), 380, 235, 0.85, 0),
            (Prop("bus"), 400, 470, 0.95, 0),
            (Pic("dog"), 196, 298, 0.36, 0),
            (Pic("pig"), 298, 298, 0.38, 0),
            (Prop("hen"), 402, 325, 0.3, 0),
        ],
    ),
    (
        Place::Outdoors,
        &[
            (Pic("sun"), 640, 120, 1.15, 0),
            (Prop("hill"), 400, 412, 1.0, 0),
            (Worm(5, Joy), 280, 285, 0.8, -6),
            (Prop("bus"), 300, 480, 0.8, 0),
            (Pic("dog"), 128, 335, 0.3, 0),
            (Pic("pig"), 214, 335, 0.32, 0),
            (Prop("hen"), 302, 358, 0.26, 0),
        ],
    ),
];

const NAP: [(Place, &[Placed]); 6] = [
    (
        Place::Night,
        &[
            (Prop("window"), 620, 140, 0.9, 0),
            (Prop("bed-back"), 400, 450, 1.1, 0),
            (Worm(1, Happy), 220, 330, 0.9, -8),
            (Prop("bed-front"), 400, 450, 1.1, 0),
        ],
    ),
    (
        Place::Night,
        &[
            (Prop("bubble"), 520, 150, 1.25, 0),
            (Pic("bat"), 520, 125, 0.95, 0),
            (Prop("bed-back"), 400, 450, 1.1, 0),
            (Worm(2, Leaning), 220, 350, 0.9, 0),
            (Prop("bed-front"), 400, 450, 1.1, 0),
            (Prop("noise"), 90, 130, 0.9, 20),
        ],
    ),
    (
        Place::Night,
        &[
            (Prop("tap"), 640, 300, 1.2, 0),
            (Worm(3, Leaning), 370, 330, 1.1, 0),
            (Prop("tub"), 400, 460, 1.35, 0),
        ],
    ),
    (
        Place::Night,
        &[
            (Prop("door"), 480, 430, 1.15, 0),
            (Prop("eyes"), 480, 190, 1.2, 0),
            (Worm(2, Leaning), 180, 440, 0.9, 0),
        ],
    ),
    (
        Place::Night,
        &[
            (Prop("door"), 480, 430, 1.15, 0),
            (Prop("puddle"), 400, 452, 1.2, 0),
            (Body("#fff", "#8a4b2a"), 400, 450, 1.3, 0),
            (Pic("dog"), 400, 230, 1.4, 0),
            (Prop("drops"), 400, 320, 1.3, 0),
        ],
    ),
    (
        Place::Night,
        &[
            (Prop("window"), 640, 130, 0.8, 0),
            (Prop("bed-back"), 400, 450, 1.1, 0),
            (Worm(1, Asleep), 190, 350, 0.8, -14),
            (Prop("dog-asleep"), 370, 262, 0.9, 10),
            (Prop("bed-front"), 400, 450, 1.1, 0),
        ],
    ),
];

const RUG: [(Place, &[Placed]); 6] = [
    (
        Place::Indoors,
        &[
            (Prop("rug"), 400, 450, 1.15, 0),
            (Pic("bug"), 400, 350, 1.1, 0),
        ],
    ),
    (
        Place::Indoors,
        &[
            (Prop("rug"), 400, 450, 1.15, 0),
            (Pic("bug"), 190, 385, 0.6, 0),
            (Pic("rat"), 450, 335, 1.5, 0),
        ],
    ),
    (
        Place::Indoors,
        &[
            (Prop("rug"), 400, 450, 1.15, 0),
            (Pic("bug"), 130, 395, 0.5, 0),
            (Pic("rat"), 290, 370, 0.85, 0),
            (Body("#ff7d1f", "#fff"), 550, 445, 1.2, 0),
            (Pic("cat"), 550, 235, 1.1, 0),
        ],
    ),
    (
        Place::Indoors,
        &[
            (Prop("rug"), 400, 450, 1.15, 0),
            (Pic("bug"), 130, 395, 0.5, 0),
            (Pic("rat"), 260, 375, 0.75, 0),
            (Body("#ff7d1f", "#fff"), 410, 445, 0.95, 0),
            (Pic("cat"), 410, 275, 0.85, 0),
            (Body("#fff", "#8a4b2a"), 600, 445, 1.1, 0),
            (Pic("dog"), 600, 250, 1.0, 0),
        ],
    ),
    (
        Place::Indoors,
        &[
            (Prop("rug"), 400, 450, 1.15, 0),
            (Body("#ff7ab8", "#ffb3d6"), 400, 455, 1.9, 0),
            (Pic("pig"), 400, 175, 1.4, 0),
            (Pic("bug"), 110, 130, 0.5, -20),
            (Pic("rat"), 120, 300, 0.7, -14),
            (Pic("cat"), 690, 150, 0.75, 16),
            (Pic("dog"), 690, 340, 0.75, 14),
        ],
    ),
    (
        Place::Indoors,
        &[
            (Prop("rug"), 400, 450, 1.15, 0),
            (Body("#ff7ab8", "#ffb3d6"), 400, 455, 1.6, 0),
            (Pic("pig"), 400, 235, 1.2, 0),
            (Pic("bug"), 400, 85, 0.6, 0),
        ],
    ),
];

const VAN: [(Place, &[Placed]); 6] = [
    (
        Place::Outdoors,
        &[
            (Prop("hill"), 400, 412, 1.0, 0),
            (Pic("van"), 300, 330, 2.0, 0),
            (Prop("hen"), 660, 440, 1.1, 0),
        ],
    ),
    (
        Place::Outdoors,
        &[
            (Pic("box"), 270, 320, 1.6, 0),
            (Prop("hen"), 580, 440, 1.5, 0),
        ],
    ),
    (
        Place::Outdoors,
        &[
            (Pic("sun"), 680, 100, 0.8, 0),
            (Prop("hill"), 400, 412, 1.0, 0),
            (Pic("box"), 390, 175, 0.7, 0),
            (Pic("van"), 430, 345, 1.8, 0),
            (Prop("noise"), 210, 345, 1.2, 0),
        ],
    ),
    (
        Place::Outdoors,
        &[
            (Pic("log"), 620, 395, 1.2, 0),
            (Pic("van"), 330, 335, 1.7, -7),
            (Pic("box"), 420, 100, 0.75, 24),
        ],
    ),
    (
        Place::Outdoors,
        &[
            (Pic("jam"), 370, 140, 1.2, -6),
            (Pic("box"), 370, 350, 1.35, 0),
            (Prop("hen"), 640, 440, 1.1, 0),
            (Prop("hop"), 190, 170, 0.6, 0),
        ],
    ),
    (
        Place::Outdoors,
        &[
            (Pic("sun"), 660, 110, 0.8, 0),
            (Worm(4, Joy), 220, 440, 1.1, 0),
            (Pic("jam"), 410, 360, 1.0, 0),
            (Prop("hen"), 610, 440, 1.3, 0),
        ],
    ),
];

const SOCK: [(Place, &[Placed]); 6] = [
    (
        Place::Outdoors,
        &[
            (Prop("puddle"), 330, 395, 1.7, 0),
            (Pic("duck"), 330, 260, 1.7, 0),
            (Pic("sock"), 640, 300, 1.1, 0),
        ],
    ),
    (
        Place::Outdoors,
        &[
            (Prop("puddle"), 330, 395, 1.7, 0),
            (Pic("duck"), 330, 260, 1.7, 0),
            (Pic("sock"), 298, 100, 0.95, 180),
        ],
    ),
    (
        Place::Outdoors,
        &[
            (Prop("puddle"), 330, 395, 1.7, 0),
            (Pic("duck"), 330, 260, 1.7, 0),
            (Pic("sock"), 298, 100, 0.95, 180),
            (Prop("noise"), 200, 60, 0.7, 40),
            (Worm(4, Leaning), 620, 440, 1.1, -4),
        ],
    ),
    (
        Place::Outdoors,
        &[
            (Prop("puddle"), 230, 410, 1.3, 0),
            (Pic("duck"), 230, 300, 1.3, 0),
            (Worm(2, Joy), 580, 440, 1.2, 0),
            (Pic("sock"), 592, 108, 1.0, 180),
        ],
    ),
    (
        Place::Indoors,
        &[
            (Worm(1, Happy), 426, 128, 0.8, 0),
            (Pic("sock"), 400, 275, 2.1, 0),
            (Prop("steam"), 650, 220, 1.0, 0),
            (Prop("steam"), 160, 240, 0.8, 0),
        ],
    ),
    (
        Place::Night,
        &[
            (Prop("window"), 650, 130, 0.8, 0),
            (Worm(1, Asleep), 426, 128, 0.8, 0),
            (Pic("sock"), 400, 275, 2.1, 0),
            (Pic("duck"), 660, 370, 0.8, 0),
        ],
    ),
];

const SHIP: [(Place, &[Placed]); 6] = [
    (
        Place::Sea,
        &[
            (Pic("sun"), 690, 100, 0.8, 0),
            (Worm(3, Happy), 270, 330, 0.8, 0),
            (Pic("ship"), 440, 290, 2.1, 0),
        ],
    ),
    (
        Place::Sea,
        &[
            (Worm(3, Happy), 330, 330, 0.8, 0),
            (Pic("ship"), 500, 290, 2.1, 0),
            (Pic("net"), 130, 210, 1.5, 0),
        ],
    ),
    (
        Place::Sea,
        &[
            (Pic("net"), 420, 270, 2.3, 0),
            (Pic("fish"), 450, 300, 1.0, 0),
            (Worm(2, Leaning), 130, 440, 1.0, 8),
        ],
    ),
    (
        Place::Sea,
        &[
            (Pic("fish"), 420, 250, 2.4, 0),
            (Prop("tear"), 288, 296, 1.3, 0),
            (Prop("tear"), 330, 340, 1.0, 0),
        ],
    ),
    (
        Place::Sea,
        &[
            (Pic("net"), 600, 270, 1.8, 0),
            (Pic("fish"), 622, 290, 0.8, 0),
            (Prop("scissors"), 400, 220, 1.3, 0),
            (Worm(3, Happy), 190, 440, 1.1, 0),
        ],
    ),
    (
        Place::Sea,
        &[
            (Prop("heart"), 400, 90, 1.0, 0),
            (Pic("fish"), 500, 300, 1.6, 0),
            (Worm(3, Joy), 290, 430, 1.1, 6),
        ],
    ),
];

const MAT: [(Place, &[Placed]); 5] = [
    (Place::Indoors, &[(Prop("mat"), 400, 450, 1.2, 0)]),
    (
        Place::Indoors,
        &[
            (Prop("mat"), 400, 450, 1.2, 0),
            (Worm(3, Happy), 400, 450, 1.1, 0),
        ],
    ),
    (
        Place::Indoors,
        &[
            (Prop("mat"), 400, 450, 1.2, 0),
            (Worm(3, Happy), 270, 450, 1.0, 0),
            (Pic("ant"), 510, 370, 1.0, 0),
        ],
    ),
    (
        Place::Indoors,
        &[
            (Prop("mat"), 400, 450, 1.2, 0),
            (Worm(3, Happy), 170, 450, 0.9, 0),
            (Pic("ant"), 300, 400, 0.7, 0),
            (Body("#2cc4f2", "#ffc48a"), 500, 450, 1.35, 0),
            (Pic("man"), 500, 217, 1.24, 0),
        ],
    ),
    (
        Place::Indoors,
        &[
            (Prop("mat"), 400, 450, 1.2, 0),
            (Worm(3, Joy), 150, 450, 0.9, 0),
            (Body("#2cc4f2", "#ffc48a"), 330, 450, 1.2, 0),
            (Pic("man"), 330, 243, 1.1, 0),
            (Pic("ant"), 630, 190, 1.1, -14),
            (Prop("hop"), 560, 350, 0.7, 0),
        ],
    ),
];

const TIN: [(Place, &[Placed]); 5] = [
    (Place::Indoors, &[(Prop("tin"), 400, 455, 1.7, 0)]),
    (
        Place::Indoors,
        &[
            (Prop("bubble"), 620, 130, 1.1, 0),
            (Pic("ant"), 620, 105, 0.8, 0),
            (Prop("tin"), 300, 455, 1.5, 0),
        ],
    ),
    (
        Place::Indoors,
        &[
            (Prop("bubble"), 620, 130, 1.1, 0),
            (Pic("man"), 620, 105, 0.8, 0),
            (Prop("tin"), 300, 455, 1.5, 0),
            (Prop("noise"), 150, 190, 0.9, 20),
        ],
    ),
    (
        Place::Indoors,
        &[
            (Worm(4, Joy), 400, 330, 1.1, 0),
            (Prop("tin"), 400, 455, 1.6, 0),
            (Prop("noise"), 190, 180, 0.9, -10),
        ],
    ),
    (
        Place::Indoors,
        &[
            (Worm(3, Happy), 400, 320, 1.2, 0),
            (Prop("tin"), 400, 455, 1.7, 0),
        ],
    ),
];

const FAN: [(Place, &[Placed]); 5] = [
    (
        Place::Indoors,
        &[
            (Worm(3, Happy), 230, 450, 1.2, 0),
            (Pic("fan"), 540, 320, 1.8, 0),
        ],
    ),
    (
        Place::Indoors,
        &[
            (Worm(3, Happy), 150, 450, 0.9, 0),
            (Prop("mat"), 510, 450, 0.95, 0),
            (Pic("ant"), 510, 365, 1.1, 0),
        ],
    ),
    (
        Place::Indoors,
        &[
            (Pic("fan"), 160, 330, 1.6, 0),
            (Prop("noise"), 300, 240, 0.9, 20),
            (Prop("mat"), 560, 250, 0.7, -18),
            (Pic("ant"), 590, 150, 0.9, 22),
        ],
    ),
    (
        Place::Indoors,
        &[
            (Worm(3, Leaning), 210, 450, 1.1, 0),
            (Prop("tin"), 560, 455, 1.5, 0),
        ],
    ),
    (
        Place::Indoors,
        &[
            (Worm(3, Joy), 170, 450, 1.0, 0),
            (Pic("ant"), 540, 212, 1.2, 0),
            (Prop("tin"), 540, 455, 1.5, 0),
        ],
    ),
];

const MAP: [(Place, &[Placed]); 6] = [
    (
        Place::Outdoors,
        &[
            (Prop("hill"), 400, 412, 1.0, 0),
            (Worm(3, Happy), 230, 450, 1.2, 0),
            (Pic("map"), 540, 310, 1.7, 0),
        ],
    ),
    (
        Place::Outdoors,
        &[
            (Pic("sun"), 670, 100, 0.8, 0),
            (Worm(4, Happy), 250, 450, 1.1, -4),
            (Prop("hop"), 470, 440, 0.8, 0),
            (Pic("map"), 620, 350, 0.9, 8),
        ],
    ),
    (
        Place::Outdoors,
        &[
            (Prop("pit"), 500, 440, 1.2, 0),
            (Worm(4, Leaning), 150, 440, 1.1, 6),
        ],
    ),
    (
        Place::Outdoors,
        &[
            (Prop("pit"), 400, 420, 1.6, 0),
            (Worm(3, Leaning), 400, 545, 1.1, 0),
            (Prop("pit-front"), 400, 420, 1.6, 0),
            (Pic("map"), 660, 240, 0.8, 24),
        ],
    ),
    (
        Place::Outdoors,
        &[
            (Prop("pit"), 400, 420, 1.75, 0),
            (Worm(3, Happy), 270, 540, 1.0, 0),
            (Prop("tin"), 520, 520, 1.0, 0),
            (Prop("pit-front"), 400, 420, 1.75, 0),
        ],
    ),
    (
        Place::Outdoors,
        &[
            (Prop("pit"), 400, 420, 1.75, 0),
            (Worm(3, Joy), 310, 545, 1.1, 0),
            (Pic("cup"), 500, 370, 1.0, -14),
            (Prop("pit-front"), 400, 420, 1.75, 0),
        ],
    ),
];

const TOP: [(Place, &[Placed]); 6] = [
    (
        Place::Indoors,
        &[
            (Prop("mat"), 400, 450, 1.2, 0),
            (Pic("pot"), 400, 330, 1.8, 0),
        ],
    ),
    (
        Place::Indoors,
        &[
            (Prop("mat"), 400, 450, 1.2, 0),
            (Pic("pot"), 400, 390, 1.1, 0),
            (Body("#2cc4f2", "#ffc48a"), 400, 310, 1.0, 0),
            (Pic("man"), 400, 138, 0.92, 0),
        ],
    ),
    (
        Place::Indoors,
        &[
            (Prop("mat"), 400, 450, 1.2, 0),
            (Pic("pot"), 400, 400, 0.9, 0),
            (Body("#2cc4f2", "#ffc48a"), 400, 335, 0.8, 0),
            (Pic("man"), 400, 197, 0.74, 0),
            (Worm(1, Happy), 400, 142, 0.65, 0),
        ],
    ),
    (
        Place::Indoors,
        &[
            (Prop("mat"), 400, 450, 1.2, 0),
            (Pic("pot"), 400, 410, 0.8, 0),
            (Body("#2cc4f2", "#ffc48a"), 400, 352, 0.7, 0),
            (Pic("man"), 400, 231, 0.64, 0),
            (Worm(1, Happy), 400, 182, 0.6, 0),
            (Pic("ant"), 400, 48, 0.5, 0),
        ],
    ),
    (
        Place::Indoors,
        &[
            (Prop("mat"), 400, 450, 1.2, 0),
            (Pic("pot"), 400, 410, 0.8, 0),
            (Body("#2cc4f2", "#ffc48a"), 400, 352, 0.7, 3),
            (Pic("man"), 400, 231, 0.64, 3),
            (Worm(1, Leaning), 412, 184, 0.6, 6),
            (Pic("ant"), 440, 50, 0.5, 14),
            (Prop("noise"), 220, 130, 0.8, 20),
        ],
    ),
    (
        Place::Indoors,
        &[
            (Prop("mat"), 400, 450, 1.2, 0),
            (Pic("pot"), 150, 370, 0.9, -30),
            (Body("#2cc4f2", "#ffc48a"), 360, 450, 1.0, 0),
            (Pic("man"), 360, 278, 0.92, 0),
            (Worm(3, Joy), 560, 450, 0.9, 8),
            (Pic("ant"), 660, 130, 0.7, 20),
            (Prop("hop"), 590, 250, 0.5, 0),
        ],
    ),
];

const DIG: [(Place, &[Placed]); 6] = [
    (
        Place::Outdoors,
        &[
            (Worm(4, Happy), 250, 450, 1.2, 0),
            (Prop("spade"), 450, 430, 1.1, 12),
            (Prop("dirt"), 620, 445, 1.2, 0),
        ],
    ),
    (
        Place::Outdoors,
        &[
            (Prop("dirt"), 620, 445, 1.3, 0),
            (Prop("spade"), 480, 430, 1.0, 14),
            (Body("#fff", "#8a4b2a"), 280, 450, 1.4, 0),
            (Pic("dog"), 280, 209, 1.29, 0),
        ],
    ),
    (
        Place::Outdoors,
        &[
            (Prop("dirt"), 610, 445, 1.7, 0),
            (Prop("drops"), 440, 250, 1.1, 0),
            (Body("#fff", "#8a4b2a"), 250, 450, 1.3, 8),
            (Pic("dog"), 250, 226, 1.2, 8),
        ],
    ),
    (
        Place::Outdoors,
        &[
            (Prop("pit"), 400, 420, 1.6, 0),
            (Body("#ff7d1f", "#fff"), 400, 530, 1.4, 0),
            (Pic("cat"), 400, 289, 1.29, 0),
            (Prop("pit-front"), 400, 420, 1.6, 0),
        ],
    ),
    (
        Place::Outdoors,
        &[
            (Prop("pit"), 500, 430, 1.2, 0),
            (Body("#ff7d1f", "#fff"), 500, 520, 1.1, 0),
            (Pic("cat"), 500, 330, 1.01, 0),
            (Prop("pit-front"), 500, 430, 1.2, 0),
            (Worm(4, Leaning), 150, 450, 1.1, 4),
        ],
    ),
    (
        Place::Night,
        &[
            (Pic("moon"), 660, 100, 0.8, 0),
            (Prop("dirt"), 640, 445, 1.1, 0),
            (Prop("cat-asleep"), 230, 375, 1.1, -6),
            (Prop("dog-asleep"), 420, 370, 1.1, 8),
        ],
    ),
];

const LOG: [(Place, &[Placed]); 6] = [
    (
        Place::Outdoors,
        &[
            (Prop("hill"), 400, 412, 1.0, 0),
            (Pic("log"), 400, 370, 2.0, 0),
            (Pic("hat"), 400, 215, 1.2, 0),
        ],
    ),
    (
        Place::Outdoors,
        &[
            (Prop("bubble"), 620, 120, 1.1, 0),
            (Pic("cat"), 620, 95, 0.8, 0),
            (Pic("log"), 300, 390, 1.6, 0),
            (Pic("hat"), 300, 265, 1.0, 0),
        ],
    ),
    (
        Place::Outdoors,
        &[
            (Prop("bubble"), 620, 120, 1.1, 0),
            (Pic("dog"), 620, 95, 0.8, 0),
            (Pic("log"), 300, 390, 1.6, 0),
            (Pic("hat"), 300, 265, 1.0, -6),
        ],
    ),
    (
        Place::Outdoors,
        &[
            (Pic("log"), 300, 390, 1.6, 0),
            (Prop("hop"), 450, 300, 0.8, 0),
            (Pic("hat"), 560, 180, 1.2, 14),
        ],
    ),
    (
        Place::Outdoors,
        &[
            (Pic("sun"), 130, 100, 0.8, 0),
            (Pic("log"), 170, 410, 1.0, 0),
            (Prop("hop"), 340, 390, 0.7, 0),
            (Prop("hop"), 520, 330, 0.7, 0),
            (Pic("hat"), 640, 200, 1.2, 16),
        ],
    ),
    (
        Place::Outdoors,
        &[
            (Pic("log"), 180, 410, 1.0, 0),
            (Worm(4, Joy), 470, 450, 1.2, 0),
            (Pic("hat"), 490, 80, 1.1, -8),
        ],
    ),
];

const SHOP: [(Place, &[Placed]); 6] = [
    (
        Place::Outdoors,
        &[
            (Worm(3, Leaning), 400, 440, 1.3, 0),
            (Prop("drops"), 400, 230, 1.4, 0),
            (Prop("puddle"), 400, 455, 1.2, 0),
        ],
    ),
    (
        Place::Outdoors,
        &[
            (Prop("hut"), 590, 425, 1.45, 0),
            (Pic("hat"), 590, 65, 0.7, 0),
            (Prop("hen"), 250, 445, 1.4, 0),
        ],
    ),
    (
        Place::Indoors,
        &[
            (Prop("hen"), 400, 445, 1.4, 0),
            (Pic("hat"), 160, 260, 1.6, 0),
            (Prop("wig"), 650, 260, 1.6, 0),
        ],
    ),
    (
        Place::Indoors,
        &[
            (Worm(4, Leaning), 250, 450, 1.1, 0),
            (Prop("wig"), 262, 120, 1.25, 6),
            (Prop("hen"), 590, 445, 1.4, 0),
        ],
    ),
    (
        Place::Indoors,
        &[
            (Worm(2, Happy), 250, 450, 1.1, 0),
            (Prop("tub"), 262, 205, 0.46, 176),
            (Prop("hen"), 590, 445, 1.4, 0),
        ],
    ),
    (
        Place::Outdoors,
        &[
            (Pic("sun"), 680, 100, 0.8, 0),
            (Prop("puddle"), 420, 455, 0.9, 0),
            (Worm(4, Joy), 330, 450, 1.2, 0),
            (Pic("hat"), 350, 90, 1.2, -6),
            (Prop("hen"), 620, 445, 1.0, 0),
        ],
    ),
];

const MOTH: [(Place, &[Placed]); 6] = [
    (
        Place::Night,
        &[
            (Pic("moon"), 670, 100, 0.7, 0),
            (Pic("web"), 400, 230, 2.2, 0),
            (Pic("moth"), 400, 240, 1.0, 0),
            (Prop("noise"), 170, 130, 0.9, 20),
        ],
    ),
    (
        Place::Night,
        &[
            (Pic("web"), 560, 190, 1.7, 0),
            (Pic("moth"), 560, 195, 0.8, 0),
            (Worm(3, Leaning), 210, 450, 1.2, 0),
        ],
    ),
    (
        Place::Night,
        &[
            (Pic("moon"), 130, 100, 0.7, 0),
            (Pic("web"), 600, 120, 1.0, 0),
            (Pic("moth"), 600, 125, 0.45, 0),
            (Worm(6, Happy), 360, 455, 1.15, 8),
        ],
    ),
    (
        Place::Night,
        &[
            (Pic("web"), 540, 230, 1.8, 0),
            (Pic("moth"), 560, 240, 0.8, 0),
            (Prop("scissors"), 330, 230, 1.3, 0),
            (Worm(4, Joy), 160, 450, 1.0, 0),
        ],
    ),
    (
        Place::Night,
        &[
            (Prop("heart"), 610, 120, 1.0, 0),
            (Worm(3, Joy), 390, 450, 1.3, 0),
            (Pic("moth"), 400, 110, 1.0, -6),
        ],
    ),
    (
        Place::Outdoors,
        &[
            (Pic("sun"), 620, 130, 1.3, 0),
            (Prop("hill"), 400, 412, 1.0, 0),
            (Pic("moth"), 290, 190, 1.5, 12),
            (Worm(1, Joy), 300, 150, 0.7, 12),
        ],
    ),
];

fn scene(story: &str, page: usize) -> Option<(Place, &'static [Placed])> {
    let pages: &[_] = match story {
        "mat" => &MAT,
        "tin" => &TIN,
        "fan" => &FAN,
        "map" => &MAP,
        "top" => &TOP,
        "dig" => &DIG,
        "log" => &LOG,
        "shop" => &SHOP,
        "moth" => &MOTH,
        "mug" => &MUG,
        "bus" => &BUS,
        "nap" => &NAP,
        "rug" => &RUG,
        "van" => &VAN,
        "sock" => &SOCK,
        "ship" => &SHIP,
        _ => return None,
    };
    pages.get(page).copied()
}

#[component]
pub fn Scene(story: &'static str, page: usize) -> Element {
    let Some((place, things)) = scene(story, page) else {
        return rsx! {};
    };
    let (wall, floor) = match place {
        Place::Indoors => ("#ffd21f", "#ff8a5c"),
        Place::Outdoors => ("#2cc4f2", "#17b26a"),
        Place::Night => ("#4b35c9", "#2417a3"),
        Place::Sea => ("#cfe6ff", "#2cc4f2"),
    };
    rsx! {
        svg {
            class: "scene",
            view_box: "0 0 800 500",
            style: "background: {wall}",
            "aria-hidden": "true",
            pointer_events: "none",
            rect { x: -3000, y: FLOOR, width: 8000, height: 3000, fill: floor }
            for (thing , x , y , size , lean) in things.iter().copied() {
                g {
                    transform: "translate({x} {y}) rotate({lean}) scale({size})",
                    // Kept as thick as the rest, however large the thing is.
                    stroke_width: 10.0 / size,
                    match thing {
                        // The class lets a few things move a little; see stories.css.
                        Prop(name) => rsx! {
                            g { class: "is is-{name}", r#use { href: "#prop-{name}" } }
                        },
                        Pic(name) => rsx! {
                            g { class: "is is-{name}", r#use { href: "#pic-{name}", x: "-110", y: "-110", width: "220", height: "220" } }
                        },
                        Body(fur, paw) => rsx! {
                            g { style: "--body: {fur}; --paw: {paw}",
                                r#use { href: "#prop-body" }
                            }
                        },
                        Worm(folds, mood) => rsx! {
                            Wiz { folds, rise: 34.0, mood, up: true, wearing: Outfit::default() }
                        },
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lit_core::stories::STORIES;

    #[test]
    fn every_page_has_a_picture_made_of_things_that_exist() {
        let props = include_str!("../assets/props.svg");
        let pics = include_str!("../assets/pictures.svg");
        for s in &STORIES {
            for page in 0..s.pages.len() {
                let (_, things) = scene(s.id, page).expect(s.id);
                for (thing, ..) in things {
                    match thing {
                        Prop(n) => assert!(props.contains(&format!("\"prop-{n}\"")), "{n}"),
                        Pic(n) => assert!(pics.contains(&format!("\"pic-{n}\"")), "{n}"),
                        Body(..) | Worm(..) => {}
                    }
                }
            }
        }
    }
}
