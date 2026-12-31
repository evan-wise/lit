//! What is behind the houses and under them, in each place.

use dioxus::prelude::*;
use lit_core::surprises::Place;

use crate::art::Critter;

/// Beyond the houses, in front of the sky.
#[component]
pub fn Behind(place: Place, width: f32, ground: f32) -> Element {
    match place {
        Place::Street => rsx! {},
        Place::Seaside => rsx! {
            g { transform: "translate({width * 0.5} {ground - 176.0})",
                g { class: "sailing", Critter { word: "ship", size: 170.0 } }
            }
            g { transform: "translate(0 {ground})",
                path { fill: "url(#ink-2a6bff)", d: "M-3000 60V-118q25 -26 50 0{waves()}V60Z" }
                path { class: "fine", style: "stroke: #cfe6ff", fill: "none", d: "M-40 -70h60M{width * 0.46} -84h70M{width - 60.0} -52h80" }
            }
        },
        Place::Woods => rsx! {
            g { transform: "translate(0 {ground})",
                path { fill: "url(#ink-7ed957)", d: "M-3000 40V-90Q{-width * 0.4} -330 {width * 0.3} -150Q{width * 0.8} -360 {width * 1.5} -120L6000 -90V40Z" }
                for (x , size) in [(-0.16, 1.1), (0.02, 1.5), (0.5, 1.7), (0.98, 1.6), (1.16, 1.2)] {
                    g { transform: "translate({width * x} -20) scale({size})", Tree {} }
                }
            }
        },
    }
}

/// Waves from one side of any screen to the other.
fn waves() -> String {
    "t50 0".repeat(160)
}

#[component]
fn Tree() -> Element {
    rsx! {
        path { fill: "url(#ink-8a4b2a)", d: "M-16 20L-12 -120H12L16 20Z" }
        path { fill: "url(#ink-17b26a)", d: "M-40 -104Q-96 -108 -84 -164Q-108 -214 -58 -236Q-40 -292 6 -276Q62 -286 70 -232Q108 -206 82 -160Q92 -106 36 -104Q0 -84 -40 -104Z" }
        path { class: "fine", fill: "none", d: "M-34 -196q14 -18 30 -4M10 -150q16 -16 32 -2" }
    }
}

#[component]
pub fn Ground(place: Place, ground: f32) -> Element {
    let (ink, edge) = match place {
        Place::Street => ("ff5a36", "#ff8a5c"),
        Place::Seaside => ("ffc48a", "#fff3d6"),
        Place::Woods => ("17b26a", "#7ed957"),
    };
    rsx! {
        rect { x: -3000, y: ground, width: 8000, height: 900, fill: "url(#ink-{ink})" }
        rect { x: -3000, y: ground, width: 8000, height: 30, fill: edge }
    }
}
