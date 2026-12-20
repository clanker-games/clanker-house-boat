//! Things that grow at the water's edge: berry bushes, stands of trees and reed
//! beds. The boat ties up beside one and the crew go ashore to pick, chop or cut
//! (see `moor.rs`).
//!
//! Where they grow comes from the seed alone, a slot every few dozen pixels along
//! the river. The world keeps only which slots were picked lately.

use crate::boat::Boat;
use crate::river::{Region, River, hash, hash3, unit};
use crate::stores::{Good, Stores};
use crate::weather::Season;
use engine::prelude::*;
use serde::{Deserialize, Serialize};

/// World pixels between slots along the river.
pub const SPACING: f32 = 90.0;

/// How close the hull's side comes to the water's edge for the crew to reach a patch.
pub const REACH: f32 = 16.0;

/// What grows in a patch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Growth {
    /// Food for the crew. Bare in winter.
    Berries,
    /// Cut and woven into cloth.
    Reeds,
    /// A stand of trees at the water's edge, chopped for wood.
    Timber,
}

impl Growth {
    pub fn good(self) -> Good {
        match self {
            Growth::Berries => Good::Food,
            Growth::Reeds => Good::Cloth,
            Growth::Timber => Good::Wood,
        }
    }

    /// All a patch gives when picked clean.
    pub fn total(self) -> u32 {
        match self {
            Growth::Berries => 8,
            Growth::Reeds => 8,
            Growth::Timber => 12,
        }
    }

    /// Steps of work for each one of its goods.
    pub fn work(self) -> u32 {
        match self {
            Growth::Berries => 120,
            Growth::Reeds => 150,
            Growth::Timber => 210,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Growth::Berries => "berries",
            Growth::Reeds => "reeds",
            Growth::Timber => "trees",
        }
    }
}

/// The trees in a stand, one for each third of its wood.
pub const TREES: u32 = 3;

/// One patch at the water's edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Patch {
    pub slot: i32,
    pub growth: Growth,
    /// On the far (top) bank, or the near (bottom) one.
    pub top: bool,
    /// Where it stands, on the bank's lip.
    pub pos: Vec2,
}

/// How often a slot holds each kind of patch in a region.
fn growth_of(region: Region) -> &'static [(f32, Growth)] {
    match region {
        Region::Highland => &[(0.14, Growth::Berries), (0.25, Growth::Timber)],
        Region::Pines => &[(0.16, Growth::Berries), (0.3, Growth::Timber)],
        Region::Farmland => &[
            (0.22, Growth::Berries),
            (0.16, Growth::Timber),
            (0.05, Growth::Reeds),
        ],
        Region::Town => &[],
        Region::Marsh => &[
            (0.4, Growth::Reeds),
            (0.08, Growth::Berries),
            (0.1, Growth::Timber),
        ],
        Region::Delta => &[(0.3, Growth::Reeds), (0.12, Growth::Timber)],
    }
}

/// The patch in slot `n`, if one grows there.
pub fn patch(river: &River, n: i32) -> Option<Patch> {
    if n < 2 {
        return None;
    }
    let h = hash3(river.seed ^ 0x5B0E, n as u32, 7);
    let x = n as f32 * SPACING + 10.0 + unit(hash(h, 1)) * (SPACING - 20.0);
    let roll = unit(h);
    let mut sum = 0.0;
    let growth = growth_of(river.region(x)).iter().find_map(|&(chance, g)| {
        sum += chance;
        (roll < sum).then_some(g)
    })?;
    let top = hash(h, 2) & 1 == 0;
    let y = if top {
        river.top(x) - 5.0
    } else {
        river.bottom(x) + 5.0
    };
    Some(Patch {
        slot: n,
        growth,
        top,
        pos: vec2(x.floor(), y.floor()),
    })
}

/// The patches between two x places.
pub fn patches_between(river: &River, from: f32, to: f32) -> impl Iterator<Item = Patch> + '_ {
    let first = (from / SPACING).floor() as i32;
    let last = (to / SPACING).floor() as i32;
    (first..=last).filter_map(move |n| patch(river, n))
}

/// Whether a patch has anything on it to pick in a season.
pub fn bears(growth: Growth, season: Season) -> bool {
    !(growth == Growth::Berries && season == Season::Winter)
}

/// What the world keeps about the banks.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Shore {
    /// Slots picked lately, oldest first.
    pub picked: Vec<i32>,
}

impl Shore {
    pub fn is_picked(&self, slot: i32) -> bool {
        self.picked.contains(&slot)
    }

    pub fn pick(&mut self, slot: i32) {
        self.picked.push(slot);
        if self.picked.len() > 24 {
            self.picked.remove(0);
        }
    }

    /// The patch the boat can pick from now: one beside the hull, on the side
    /// within `reach` of the bank, still bearing and not yet picked.
    pub fn in_reach(
        &self,
        boat: &Boat,
        river: &River,
        season: Season,
        reach: f32,
    ) -> Option<Patch> {
        let hull = boat.hull_rect();
        patches_between(river, hull.x, hull.right()).find(|p| {
            if self.is_picked(p.slot) || !bears(p.growth, season) {
                return false;
            }
            if p.pos.x < hull.x || p.pos.x > hull.right() {
                return false;
            }
            let gap = if p.top {
                hull.y - river.top(p.pos.x)
            } else {
                river.bottom(p.pos.x) - hull.bottom()
            };
            gap <= reach
        })
    }

    /// Where across the river the helm would steer for the next patch worth
    /// picking ahead, if any: close along its bank. With a fork coming, `side`
    /// is the way round its island, and only patches on that way's bank count.
    pub fn wanted_ahead(
        &self,
        boat: &Boat,
        river: &River,
        season: Season,
        // The stores, and what of them is not set aside for pieces marked out.
        (stores, free): (&Stores, &Stores),
        caps: &Stores,
        side: Option<i8>,
    ) -> Option<f32> {
        let hull = boat.hull_rect();
        patches_between(river, hull.x + hull.w * 0.3, hull.right() + 200.0)
            .find(|p| {
                side.is_none_or(|s| (s < 0) == p.top)
                    && !self.is_picked(p.slot)
                    && bears(p.growth, season)
                    && crate::moor::wants(stores, free, caps, p.growth.good())
            })
            .map(|p| {
                let half = hull.h * 0.5;
                if p.top {
                    river.top(p.pos.x) + half
                } else {
                    river.bottom(p.pos.x) - half
                }
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patches_grow_on_the_lip_of_the_bank_and_town_has_none() {
        let river = River::new(5, 90.0, 1.0);
        let mut seen = 0;
        for n in 2..4000 {
            if let Some(p) = patch(&river, n) {
                seen += 1;
                assert_ne!(river.region(p.pos.x), Region::Town);
                let edge = if p.top {
                    river.top(p.pos.x)
                } else {
                    river.bottom(p.pos.x)
                };
                assert!((p.pos.y - edge).abs() < 7.0, "patch {n} sits on its bank");
                assert!(!river.in_water(p.pos), "patch {n} is on land");
            }
        }
        assert!(seen > 300, "patches are common: {seen}");
    }

    #[test]
    fn berries_are_bare_in_winter_and_reeds_are_not() {
        assert!(!bears(Growth::Berries, Season::Winter));
        assert!(bears(Growth::Berries, Season::Autumn));
        assert!(bears(Growth::Reeds, Season::Winter));
    }
}
