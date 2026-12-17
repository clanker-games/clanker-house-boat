//! The hand-made moments along the river: where each landmark stands, and the
//! state of the ones that need it (the lock's wait, which ones were reached).
//!
//! The ten come in a lap of 20 miles, then come round again, each lap spaced a
//! quarter wider than the last. A landmark's place depends on its number only,
//! so the river and the drawing can ask for it without the world.

use serde::{Deserialize, Serialize};

use crate::river::MILE;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Landmark {
    Landing,
    Barge,
    Market,
    Lock,
    Bridge,
    Herons,
    Lighthouse,
    Mill,
    Ferry,
    Lanterns,
}

impl Landmark {
    pub const ALL: [Landmark; 10] = [
        Landmark::Landing,
        Landmark::Barge,
        Landmark::Market,
        Landmark::Lock,
        Landmark::Bridge,
        Landmark::Herons,
        Landmark::Lighthouse,
        Landmark::Mill,
        Landmark::Ferry,
        Landmark::Lanterns,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Landmark::Landing => "the landing",
            Landmark::Barge => "the sunken barge",
            Landmark::Market => "the floating market",
            Landmark::Lock => "the old lock",
            Landmark::Bridge => "the low bridge",
            Landmark::Herons => "the heron colony",
            Landmark::Lighthouse => "the lighthouse",
            Landmark::Mill => "the old mill",
            Landmark::Ferry => "the rope ferry",
            Landmark::Lanterns => "the lantern festival",
        }
    }

    /// Whether the river runs straight past it.
    pub fn wants_straight(self) -> bool {
        matches!(
            self,
            Landmark::Market
                | Landmark::Lock
                | Landmark::Bridge
                | Landmark::Landing
                | Landmark::Ferry
                | Landmark::Mill
        )
    }

    /// How far before its place the boat is said to reach it, px.
    pub fn reached_before(self) -> f32 {
        match self {
            Landmark::Barge => 900.0,
            Landmark::Herons => 200.0,
            Landmark::Market => 200.0,
            Landmark::Lanterns => 300.0,
            Landmark::Ferry => 260.0,
            _ => 120.0,
        }
    }
}

/// The miles of the first lap.
const MILES: [f32; 10] = [1.0, 3.0, 5.0, 7.0, 9.0, 11.0, 13.0, 15.0, 17.0, 19.0];
const LAP: f32 = 20.0;

/// How many landmarks make a lap.
pub const COUNT: u32 = Landmark::ALL.len() as u32;

fn lap_scale(lap: u32) -> f32 {
    1.0 + 0.25 * lap as f32
}

fn lap_start(lap: u32) -> f32 {
    (0..lap).map(|l| LAP * lap_scale(l)).sum()
}

/// Which time round the river landmark number `n` is on: 0 the first, then
/// 1, 2 and so on. Later laps bring small changes.
pub fn lap(n: u32) -> u32 {
    n / COUNT
}

/// The lantern festival's colors on a lap: three sets in turn, with the color
/// of their glow.
pub fn festival_colors(n: u32) -> ([engine::prelude::Color; 4], (u8, u8, u8)) {
    use crate::colors::*;
    match lap(n) % 3 {
        0 => ([FIRE2, FIRE1, ROOF3, FIRE2], (255, 190, 110)),
        1 => ([SNOW2, FOAM, WATER4, SNOW2], (170, 210, 255)),
        _ => ([LEAF4, FIELD3, FIRE2, LEAF4], (210, 240, 140)),
    }
}

/// Landmark number `n` (counting from 0 along the whole river): what it is and
/// its x in the world.
pub fn at(n: u32) -> (Landmark, f32) {
    let lap = n / COUNT;
    let i = (n % COUNT) as usize;
    let mile = lap_start(lap) + MILES[i] * lap_scale(lap);
    (Landmark::ALL[i], mile * MILE)
}

/// The landmarks whose places fall in `x0..x1`.
pub fn between(x0: f32, x1: f32) -> Vec<(u32, Landmark, f32)> {
    let mut out = Vec::new();
    let mut n = 0;
    loop {
        let (kind, x) = at(n);
        if x >= x1 {
            break;
        }
        if x >= x0 {
            out.push((n, kind, x));
        }
        n += 1;
    }
    out
}

/// The span of river a landmark works over, from its place: (before, after), px.
pub fn span(kind: Landmark) -> (f32, f32) {
    match kind {
        Landmark::Market => (160.0, 420.0),
        Landmark::Herons => (240.0, 1400.0),
        Landmark::Bridge => (40.0, 40.0),
        Landmark::Lanterns => (200.0, 1100.0),
        _ => (0.0, 0.0),
    }
}

/// The landmark of `kind` whose span holds x, if one does.
pub fn in_span(kind: Landmark, x: f32) -> Option<(u32, f32)> {
    let (before, after) = span(kind);
    between(x - after - 1.0, x + before + 1.0)
        .into_iter()
        .find(|&(_, k, lx)| k == kind && x >= lx - before && x <= lx + after)
        .map(|(n, _, lx)| (n, lx))
}

/// The state the landmarks keep.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Landmarks {
    /// The number of the next landmark to reach.
    pub next: u32,
    /// Steps the boat has waited at the lock or ferry it is held at, if any.
    pub lock_wait: u32,
    /// The number of the last lock or ferry the boat went past.
    pub lock_passed: Option<u32>,
    /// Steps until the market's next trade.
    pub trade_wait: u32,
}

/// Steps the lock takes to fill.
pub const LOCK_STEPS: u32 = 720;
/// Steps the ferry takes to cross while the boat waits.
pub const FERRY_STEPS: u32 = 480;

/// Whether a landmark holds the boat until it is done.
pub fn holds(kind: Landmark) -> bool {
    matches!(kind, Landmark::Lock | Landmark::Ferry)
}

/// The x the boat's bow stops at for a landmark that holds it.
pub fn stop_x(kind: Landmark, lx: f32) -> f32 {
    match kind {
        Landmark::Lock => gate_x(lx) - 6.0,
        _ => lx - 26.0,
    }
}

/// How long a landmark holds the boat, in steps.
pub fn hold_steps(kind: Landmark) -> u32 {
    match kind {
        Landmark::Lock => LOCK_STEPS,
        _ => FERRY_STEPS,
    }
}

impl Landmarks {
    /// The lock or ferry ahead that the boat has not yet gone past: its number,
    /// kind and place.
    pub fn hold_ahead(&self, hull_right: f32) -> Option<(u32, Landmark, f32)> {
        between(hull_right - 200.0, hull_right + 120.0)
            .into_iter()
            .find(|&(n, k, _)| holds(k) && self.lock_passed.is_none_or(|p| p < n))
    }

    /// Whether the boat has gone past landmark `n`'s hold.
    pub fn passed(&self, n: u32) -> bool {
        self.lock_passed.is_some_and(|p| p >= n)
    }

    /// The next landmark ahead and how many miles to it.
    pub fn next_ahead(&self, x: f32) -> (Landmark, f32) {
        let (kind, lx) = at(self.next);
        (kind, ((lx - x) / MILE).max(0.0))
    }
}

/// The world x of the lock's gate for landmark `n`: a little past its place, so
/// the chamber fits before it.
pub fn gate_x(lx: f32) -> f32 {
    lx + 90.0
}

/// A stable small hash for drawing.
pub fn roll(n: u32, k: u32) -> f32 {
    crate::river::unit(crate::river::hash(n.wrapping_mul(31).wrapping_add(7), k))
}

/// Which side of the river a landmark sits on: true for the top bank.
pub fn top_side(n: u32) -> bool {
    roll(n, 99) < 0.5
}

/// Where the market's rafts float: offsets from the landmark's x, and whether
/// each is above or below the middle line.
pub fn market_rafts(n: u32) -> [(f32, bool); 4] {
    let side = top_side(n);
    [(0.0, side), (90.0, !side), (190.0, side), (290.0, !side)]
}

pub fn mile_of(x: f32) -> f32 {
    x / MILE
}
