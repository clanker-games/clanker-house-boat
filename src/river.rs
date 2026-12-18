//! The river: made from the seed alone, so any stretch can be rebuilt at any time
//! and the state keeps only the seed.
//!
//! The river flows along +x. `center(x)` is the middle of the water at x, and
//! `half_width(x)` how far the water reaches either side. A reach is `REACH`
//! pixels long and has a kind; a region lasts `REGION_MILES` miles and sets the
//! colors and what grows on the banks. Everything here is a pure function of the
//! seed and the place, so `draw` can call it as freely as `step`.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

/// World pixels in a mile.
pub const MILE: f32 = 2400.0;
/// World pixels in a reach.
pub const REACH: f32 = 640.0;
/// Miles in a region.
pub const REGION_MILES: f32 = 2.0;
/// Space between the control points of the river's middle line.
const CENTER_STEP: f32 = 220.0;
/// Space between the control points of the long swings of the middle line.
const SWING_STEP: f32 = 1500.0;
/// Space between the control points of the width.
const WIDTH_STEP: f32 = 260.0;
/// How long the river takes to change from one reach's width to the next.
const BLEND: f32 = 160.0;

/// A whole-number hash of two numbers: the river's only source of chance.
pub fn hash(a: u32, b: u32) -> u32 {
    let mut h = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA77).rotate_left(13);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    h
}

/// A hash of three numbers.
pub fn hash3(a: u32, b: u32, c: u32) -> u32 {
    hash(hash(a, b), c)
}

/// A hash as a number in [0, 1).
pub fn unit(h: u32) -> f32 {
    (h >> 8) as f32 / 16_777_216.0
}

/// The index of the step of `size` that holds `x`, for negative x too.
pub fn index_of(x: f32, size: f32) -> i32 {
    (x / size).floor() as i32
}

pub fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Catmull-Rom between p1 and p2 at t in [0, 1].
fn catmull(p0: f32, p1: f32, p2: f32, p3: f32, t: f32) -> f32 {
    let t2 = t * t;
    let t3 = t2 * t;
    0.5 * ((2.0 * p1)
        + (-p0 + p2) * t
        + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
        + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t3)
}

/// What a reach is like.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReachKind {
    Straight,
    Bend,
    Narrows,
    Pool,
    Rapids,
}

impl ReachKind {
    /// The width, as a share of the river's base width.
    pub fn width(self) -> f32 {
        match self {
            ReachKind::Straight => 1.0,
            ReachKind::Bend => 1.0,
            ReachKind::Narrows => 0.7,
            ReachKind::Pool => 1.45,
            ReachKind::Rapids => 0.95,
        }
    }

    /// The current, as a share of the base current.
    pub fn current(self) -> f32 {
        match self {
            ReachKind::Straight => 1.0,
            ReachKind::Bend => 0.95,
            ReachKind::Narrows => 1.4,
            ReachKind::Pool => 0.65,
            ReachKind::Rapids => 1.6,
        }
    }

    /// How much the middle line swings, as a share.
    pub fn swing(self) -> f32 {
        match self {
            ReachKind::Straight => 0.35,
            ReachKind::Bend => 1.3,
            ReachKind::Narrows => 0.6,
            ReachKind::Pool => 0.8,
            ReachKind::Rapids => 0.5,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            ReachKind::Straight => "straight",
            ReachKind::Bend => "bend",
            ReachKind::Narrows => "narrows",
            ReachKind::Pool => "pool",
            ReachKind::Rapids => "rapids",
        }
    }
}

/// A stretch of country with its own colors and banks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Region {
    Highland,
    Pines,
    Farmland,
    Town,
    Marsh,
    Delta,
}

impl Region {
    pub const ALL: [Region; 6] = [
        Region::Highland,
        Region::Pines,
        Region::Farmland,
        Region::Town,
        Region::Marsh,
        Region::Delta,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Region::Highland => "Highland stream",
            Region::Pines => "Pine woods",
            Region::Farmland => "Farmland",
            Region::Town => "Old town",
            Region::Marsh => "The marsh",
            Region::Delta => "The delta",
        }
    }

    /// The width, as a share of the river's base width.
    pub fn width(self) -> f32 {
        match self {
            Region::Highland => 0.85,
            Region::Pines => 0.95,
            Region::Farmland => 1.05,
            Region::Town => 1.0,
            Region::Marsh => 1.15,
            Region::Delta => 1.3,
        }
    }

    /// The current, as a share of the base current.
    pub fn current(self) -> f32 {
        match self {
            Region::Highland => 1.2,
            Region::Pines => 1.05,
            Region::Farmland => 0.95,
            Region::Town => 0.9,
            Region::Marsh => 0.8,
            Region::Delta => 0.85,
        }
    }

    /// The chance that a reach here is rapids.
    pub fn rapids(self) -> f32 {
        match self {
            Region::Highland => 0.3,
            Region::Pines => 0.15,
            Region::Farmland => 0.05,
            Region::Town => 0.0,
            Region::Marsh => 0.0,
            Region::Delta => 0.0,
        }
    }
}

/// A rock in the water.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rock {
    pub pos: Vec2,
    pub radius: f32,
}

/// The river of one seed. It holds nothing but the seed and the base sizes.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct River {
    pub seed: u32,
    /// Half the width of a straight reach, in pixels.
    pub base_half_width: f32,
    /// How far the middle line wanders up and down, in pixels.
    pub meander: f32,
}

impl River {
    pub fn new(seed: u32, base_half_width: f32, meander: f32) -> River {
        River {
            seed,
            base_half_width,
            meander,
        }
    }

    /// The region at x. The first region is the highland, then they follow in
    /// order and come round again.
    pub fn region(&self, x: f32) -> Region {
        let n = index_of(x.max(0.0), MILE * REGION_MILES);
        Region::ALL[n.rem_euclid(Region::ALL.len() as i32) as usize]
    }

    /// The region at x, with its edge broken up so two regions mix over a short
    /// stretch: for colors, not rules.
    pub fn region_mixed(&self, x: f32, y: f32) -> Region {
        let jitter = (unit(hash3(
            self.seed ^ 0x51,
            x as i32 as u32 / 8,
            y as i32 as u32 / 8,
        )) - 0.5)
            * 160.0;
        self.region(x + jitter)
    }

    /// The kind of reach number `n`. The first two are straight, for a gentle start.
    pub fn reach_kind(&self, n: i32) -> ReachKind {
        if n < 2 {
            return ReachKind::Straight;
        }
        // The landmarks that need it get a straight, calm reach.
        let x0 = n as f32 * REACH;
        if crate::landmarks::between(x0 - REACH * 0.5, x0 + REACH * 1.5)
            .iter()
            .any(|l| l.1.wants_straight())
        {
            return ReachKind::Straight;
        }
        // A fork runs straight and calm round its island.
        if !crate::forks::between(self.seed, x0 - REACH * 0.5, x0 + REACH * 1.5).is_empty() {
            return ReachKind::Straight;
        }
        let region = self.region(n as f32 * REACH + REACH * 0.5);
        let r = unit(hash(self.seed ^ 0xA11, n as u32));
        let rapids = region.rapids();
        if r < rapids {
            ReachKind::Rapids
        } else {
            let r = (r - rapids) / (1.0 - rapids);
            if r < 0.3 {
                ReachKind::Straight
            } else if r < 0.6 {
                ReachKind::Bend
            } else if r < 0.8 {
                ReachKind::Narrows
            } else {
                ReachKind::Pool
            }
        }
    }

    /// The kind of reach at x.
    pub fn reach_at(&self, x: f32) -> ReachKind {
        self.reach_kind(index_of(x, REACH))
    }

    /// A value that is one per reach, eased into the next reach's over `BLEND`.
    fn reach_blend(&self, x: f32, f: impl Fn(ReachKind) -> f32) -> f32 {
        let n = index_of(x, REACH);
        let into = x - n as f32 * REACH;
        let here = f(self.reach_kind(n));
        if into > REACH - BLEND {
            let next = f(self.reach_kind(n + 1));
            let t = smooth((into - (REACH - BLEND)) / BLEND);
            here + (next - here) * t
        } else {
            here
        }
    }

    /// The same for the region.
    fn region_blend(&self, x: f32, f: impl Fn(Region) -> f32) -> f32 {
        let size = MILE * REGION_MILES;
        let n = index_of(x.max(0.0), size);
        let into = x.max(0.0) - n as f32 * size;
        let here = f(self.region(x));
        if into > size - BLEND * 2.0 {
            let next = f(self.region(x + BLEND * 2.0));
            let t = smooth((into - (size - BLEND * 2.0)) / (BLEND * 2.0));
            here + (next - here) * t
        } else {
            here
        }
    }

    fn center_point(&self, k: i32) -> f32 {
        unit(hash(self.seed ^ 0xC3, k as u32)) * 2.0 - 1.0
    }

    fn swing_point(&self, k: i32) -> f32 {
        unit(hash(self.seed ^ 0x5A, k as u32)) * 2.0 - 1.0
    }

    /// The middle of the water at x.
    pub fn center(&self, x: f32) -> f32 {
        let k = index_of(x, CENTER_STEP);
        let t = x / CENTER_STEP - k as f32;
        let near = catmull(
            self.center_point(k - 1),
            self.center_point(k),
            self.center_point(k + 1),
            self.center_point(k + 2),
            t,
        );
        let s = index_of(x, SWING_STEP);
        let u = x / SWING_STEP - s as f32;
        let far = catmull(
            self.swing_point(s - 1),
            self.swing_point(s),
            self.swing_point(s + 1),
            self.swing_point(s + 2),
            u,
        );
        let swing = self.reach_blend(x, ReachKind::swing);
        // The first stretch starts on the middle line, so the boat starts in the water.
        let settle = smooth((x - 200.0) / 600.0);
        (near * 0.35 * swing + far) * self.meander * settle
    }

    /// The slope of the middle line at x: how many pixels it moves for one pixel on.
    pub fn slope(&self, x: f32) -> f32 {
        (self.center(x + 4.0) - self.center(x - 4.0)) / 8.0
    }

    fn width_point(&self, k: i32) -> f32 {
        0.88 + unit(hash(self.seed ^ 0x77, k as u32)) * 0.24
    }

    /// How far the water reaches from the middle line at x.
    pub fn half_width(&self, x: f32) -> f32 {
        let k = index_of(x, WIDTH_STEP);
        let t = x / WIDTH_STEP - k as f32;
        let wobble = catmull(
            self.width_point(k - 1),
            self.width_point(k),
            self.width_point(k + 1),
            self.width_point(k + 2),
            t,
        );
        let fork = self
            .fork_at(x)
            .map_or(0.0, |f| crate::forks::widening(&f, x) * crate::forks::WIDEN);
        self.base_half_width
            * wobble
            * self.reach_blend(x, ReachKind::width)
            * self.region_blend(x, Region::width)
            * (1.0 + fork)
    }

    /// The top edge of the water at x.
    pub fn top(&self, x: f32) -> f32 {
        self.center(x) - self.half_width(x)
    }

    /// The bottom edge of the water at x.
    pub fn bottom(&self, x: f32) -> f32 {
        self.center(x) + self.half_width(x)
    }

    /// The edges of the open water across `x` around the point at `y`: the
    /// banks, or a bank and the island where the river forks.
    pub fn channel_edges(&self, x: f32, y: f32) -> (f32, f32) {
        self.lane(x, if y < self.center(x) { -1 } else { 1 })
    }

    /// `y` moved into the open water at `x`, `margin` clear of the banks and
    /// any island: off an island to its nearer side.
    pub fn keep_in_channel(&self, x: f32, y: f32, margin: f32) -> f32 {
        let (a, b) = self.channel_edges(x, y);
        if b - a <= margin * 2.0 {
            return (a + b) * 0.5;
        }
        y.clamp(a + margin, b - margin)
    }

    /// The water across `x` on one side of an island, -1 above it and 1 below:
    /// from bank to bank where there is no island.
    pub fn lane(&self, x: f32, side: i8) -> (f32, f32) {
        let ih = self.island_half(x);
        if ih <= 0.0 {
            return (self.top(x), self.bottom(x));
        }
        let c = self.center(x);
        if side < 0 {
            (self.top(x), c - ih)
        } else {
            (c + ih, self.bottom(x))
        }
    }

    /// The fork whose widened stretch holds x.
    pub fn fork_at(&self, x: f32) -> Option<crate::forks::Fork> {
        crate::forks::at(self.seed, x)
    }

    /// The island's half height at x, 0 where there is none.
    pub fn island_half(&self, x: f32) -> f32 {
        match self.fork_at(x) {
            Some(f) => {
                crate::forks::ISLAND * self.base_half_width * crate::forks::island_shape(&f, x)
            }
            None => 0.0,
        }
    }

    /// Whether a point is in the water.
    pub fn in_water(&self, p: Vec2) -> bool {
        let dy = (p.y - self.center(p.x)).abs();
        dy < self.half_width(p.x) && dy >= self.island_half(p.x)
    }

    /// How far a point on land is from the water, px; 0 or less in it.
    pub fn dry_distance(&self, x: f32, y: f32) -> f32 {
        let dy = (y - self.center(x)).abs();
        let ih = self.island_half(x);
        if ih > 0.0 && dy < ih {
            ih - dy
        } else {
            dy - self.half_width(x)
        }
    }

    /// The current at x, as a share of the base current.
    pub fn current(&self, x: f32) -> f32 {
        self.reach_blend(x, ReachKind::current) * self.region_blend(x, Region::current)
    }

    /// The rocks of reach `n`, in order of x. Only rapids have rocks.
    pub fn rocks(&self, n: i32) -> Vec<Rock> {
        if self.reach_kind(n) != ReachKind::Rapids {
            return Vec::new();
        }
        let count = 5 + (hash(self.seed ^ 0xB0, n as u32) % 4) as i32;
        let start = n as f32 * REACH + 90.0;
        let space = (REACH - 160.0) / count as f32;
        (0..count)
            .map(|i| {
                let h = hash3(self.seed ^ 0xB1, n as u32, i as u32);
                let x = start + space * i as f32 + unit(h) * space * 0.5;
                let side = if (i + n) % 2 == 0 { -1.0 } else { 1.0 };
                let off = 0.5 + unit(hash(h, 1)) * 0.35;
                let y = self.center(x) + side * off * self.half_width(x);
                Rock {
                    pos: vec2(x, y),
                    radius: 5.0 + unit(hash(h, 2)) * 6.0,
                }
            })
            .collect()
    }

    /// The rocks between two x, in order.
    pub fn rocks_between(&self, from: f32, to: f32) -> Vec<Rock> {
        let mut out = Vec::new();
        for n in index_of(from, REACH)..=index_of(to, REACH) {
            for rock in self.rocks(n) {
                if rock.pos.x >= from && rock.pos.x <= to {
                    out.push(rock);
                }
            }
        }
        out
    }

    /// The mile at x, counted from 0.
    pub fn mile(x: f32) -> f32 {
        x / MILE
    }
}
