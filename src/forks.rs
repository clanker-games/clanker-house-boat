//! Forks in the river. Past every other landmark the river widens round a long
//! wooded island, and the two ways down it carry different goods. The boat
//! still only goes downstream: the way is all there is to pick. The map in the
//! book shows the forks coming, and the helm takes the way picked there.
//!
//! A fork's place depends on its landmark's number only, like the landmarks,
//! so the river, the drawing and the map can ask for it without the world.

use serde::{Deserialize, Serialize};

use crate::flotsam::Kind;
use crate::landmarks;
use crate::river::{hash, hash3, smooth};
use crate::stores::Good;

/// How long the island is, px.
pub const LENGTH: f32 = 2000.0;
/// How far before and after the island the river widens to meet it, px.
pub const RAMP: f32 = 420.0;
/// How much wider the river is round the island: 1 is twice as wide.
pub const WIDEN: f32 = 1.3;
/// The island's half height at its widest, as a share of the river's base
/// half width.
pub const ISLAND: f32 = 0.8;
/// Where the island starts, as a share of the way from its landmark to the next.
pub const START: f32 = 0.42;
/// The share of floating things down a way that are its own kind.
pub const OWN_SHARE: f32 = 0.8;

/// A way down one side of an island.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Way {
    /// Driftwood piles up in the slack water: wood.
    Timber,
    /// Old wrecks on the shoals: crates and scrap.
    Wreck,
    /// Orchards along the bank drop baskets of fruit: food.
    Orchard,
    /// Reed cutters' bundles drift loose: cloth.
    Reeds,
    /// A spring feeds clear water: barrels.
    Spring,
    /// A deep quiet hole: the fish bite fast and big.
    Hole,
}

impl Way {
    pub const ALL: [Way; 6] = [
        Way::Timber,
        Way::Wreck,
        Way::Orchard,
        Way::Reeds,
        Way::Spring,
        Way::Hole,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Way::Timber => "the timber run",
            Way::Wreck => "the wreck channel",
            Way::Orchard => "the orchard reach",
            Way::Reeds => "the reed cut",
            Way::Spring => "the spring channel",
            Way::Hole => "the fishing hole",
        }
    }

    /// What it brings, in a few words for the map.
    pub fn brings(self) -> &'static str {
        match self {
            Way::Timber => "wood",
            Way::Wreck => "scrap",
            Way::Orchard => "food",
            Way::Reeds => "cloth",
            Way::Spring => "water",
            Way::Hole => "fish",
        }
    }

    /// The good it brings most of.
    pub fn good(self) -> Good {
        match self {
            Way::Timber => Good::Wood,
            Way::Wreck => Good::Scrap,
            Way::Orchard | Way::Hole => Good::Food,
            Way::Reeds => Good::Cloth,
            Way::Spring => Good::Water,
        }
    }

    /// The floating thing it brings, if any: a fishing hole brings fish.
    pub fn kind(self) -> Option<Kind> {
        match self {
            Way::Timber => Some(Kind::Driftwood),
            Way::Wreck => Some(Kind::Scrap),
            Way::Orchard => Some(Kind::Basket),
            Way::Reeds => Some(Kind::Bundle),
            Way::Spring => Some(Kind::Barrel),
            Way::Hole => None,
        }
    }

    /// What the boat finds halfway down it, once: the log line and the goods,
    /// more on later laps.
    pub fn find(self, lap: u32) -> (&'static str, Good, u32) {
        let more = lap.min(3) * 2;
        match self {
            Way::Timber => (
                "A raft of logs has come loose upstream. The crew pole it alongside and take what they can.",
                Good::Wood,
                10 + more,
            ),
            Way::Wreck => (
                "A barge lies sunk in the shallows. The crew salvage nails, hinges and a good lamp.",
                Good::Scrap,
                8 + more,
            ),
            Way::Orchard => (
                "A farmer on the island throws over a sack of windfalls. Too many to sell, they say.",
                Good::Food,
                10 + more,
            ),
            Way::Reeds => (
                "The reed cutters hand a bundle across for the ride down to the next bend.",
                Good::Cloth,
                6 + more,
            ),
            Way::Spring => ("The crew fill every barrel at the spring.", Good::Water, 30),
            Way::Hole => (
                "The deep water is thick with fish, and a net over the side comes up full.",
                Good::Food,
                8 + more,
            ),
        }
    }

    /// What it says in the log as the boat goes in.
    pub fn line(self) -> &'static str {
        match self {
            Way::Timber => "Driftwood piles up in the slack water here.",
            Way::Wreck => "Old wrecks lie on the shoals, their cargo loose.",
            Way::Orchard => "Orchards line the bank, and fruit floats down in baskets.",
            Way::Reeds => "Reed cutters work the banks; their bundles drift loose.",
            Way::Spring => "A spring runs in, and the water is clear and sweet.",
            Way::Hole => "The water runs deep and quiet. Good fishing.",
        }
    }
}

/// One fork: where its island lies and the ways round it, up and down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fork {
    /// The landmark it comes after.
    pub n: u32,
    /// Where the island starts and ends.
    pub x0: f32,
    pub x1: f32,
    /// The way above the island (-1) and below it (1).
    pub up: Way,
    pub down: Way,
}

impl Fork {
    pub fn way(&self, side: i8) -> Way {
        if side < 0 { self.up } else { self.down }
    }

    /// Where the widening starts and ends.
    pub fn span(&self) -> (f32, f32) {
        (self.x0 - RAMP, self.x1 + RAMP)
    }
}

/// Whether landmark `n` has a fork after it: the barge, the lock, the herons,
/// the mill and the lantern festival, so five a lap.
pub fn after(n: u32) -> bool {
    n % 2 == 1
}

/// The fork after landmark `n` of a river with this seed, if it has one.
pub fn of(seed: u32, n: u32) -> Option<Fork> {
    if !after(n) {
        return None;
    }
    let (_, a) = landmarks::at(n);
    let (_, b) = landmarks::at(n + 1);
    let x0 = a + (b - a) * START;
    let h = hash(seed ^ 0xF0F, n);
    let i = (h % 6) as usize;
    let j = (i + 1 + (hash(h, 1) % 5) as usize) % 6;
    // The first fork is a plain one, wood or food, to learn on.
    let (up, down) = if n == 1 {
        (Way::Timber, Way::Orchard)
    } else {
        (Way::ALL[i], Way::ALL[j])
    };
    Some(Fork {
        n,
        x0,
        x1: x0 + LENGTH,
        up,
        down,
    })
}

/// The landmark whose stretch holds x: the last at or before it.
fn landmark_before(x: f32) -> Option<u32> {
    let (_, first) = landmarks::at(0);
    if x < first {
        return None;
    }
    // A lap is ten landmarks; find the lap first, then step.
    let mut n = 0;
    while landmarks::at(n + landmarks::COUNT).1 <= x {
        n += landmarks::COUNT;
    }
    while landmarks::at(n + 1).1 <= x {
        n += 1;
    }
    Some(n)
}

/// The fork whose widened stretch holds x.
pub fn at(seed: u32, x: f32) -> Option<Fork> {
    let n = landmark_before(x)?;
    let f = of(seed, n)?;
    let (a, b) = f.span();
    (x >= a && x <= b).then_some(f)
}

/// The forks whose stretches meet `x0..x1`, in order.
pub fn between(seed: u32, x0: f32, x1: f32) -> Vec<Fork> {
    let first = landmark_before(x0).unwrap_or(0);
    let mut out = Vec::new();
    let mut n = first;
    loop {
        if landmarks::at(n).1 > x1 {
            break;
        }
        if let Some(f) = of(seed, n) {
            let (a, b) = f.span();
            if b >= x0 && a <= x1 {
                out.push(f);
            }
        }
        n += 1;
    }
    out
}

/// How far the river has widened at x for a fork, 0 to 1.
pub fn widening(f: &Fork, x: f32) -> f32 {
    let (a, b) = f.span();
    if x <= a || x >= b {
        0.0
    } else if x < f.x0 {
        smooth((x - a) / RAMP)
    } else if x > f.x1 {
        smooth((b - x) / RAMP)
    } else {
        1.0
    }
}

/// The island's half height at x as a share of its widest, 0 off the island:
/// round at the head, long and tapering at the tail.
pub fn island_shape(f: &Fork, x: f32) -> f32 {
    if x <= f.x0 || x >= f.x1 {
        return 0.0;
    }
    let t = (x - f.x0) / (f.x1 - f.x0);
    let head = (t / 0.12).min(1.0);
    let head = (1.0 - (1.0 - head) * (1.0 - head)).sqrt();
    let tail = ((1.0 - t) / 0.3).min(1.0);
    let tail = smooth(tail);
    // A little wobble along its length.
    let along = (x - f.x0) / 160.0;
    let k = along as u32;
    let u = smooth(along - k as f32);
    let w0 = crate::river::unit(hash3(f.n, k, 0xA7));
    let w1 = crate::river::unit(hash3(f.n, k + 1, 0xA7));
    let wobble = 0.88 + 0.12 * (w0 + (w1 - w0) * u);
    head * tail * wobble
}

/// Where the find of fork `f`'s way on `side` is: halfway along the island.
pub fn find_x(f: &Fork) -> f32 {
    (f.x0 + f.x1) * 0.5
}
