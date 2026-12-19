//! Things floating on the river: driftwood, crates, barrels, bundles of cloth,
//! baskets. They drift slower than the boat, so they slide past it; the boat
//! picks up what its hull touches, and a hook thrown from the deck reels in
//! what it lands on.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::boat::Boat;
use crate::river::{Region, River};
use crate::stores::{Good, Stores};

/// What a floating thing is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Driftwood,
    Crate,
    Barrel,
    Bundle,
    Basket,
    Scrap,
    /// Someone clinging to a plank: they join the crew if there is a bed.
    Castaway,
    /// A dog paddling in the river: it comes aboard as the ship's dog.
    Dog,
    /// A bottle with a note in it, from a boat that went down the river before.
    Bottle,
}

impl Kind {
    /// What it gives when it comes on board, from its own roll.
    pub fn yield_of(self, roll: u32) -> Stores {
        let r = roll % 3;
        match self {
            // Wood, food and cloth come mostly from stops at the bank now: what
            // floats down is a handful, not a load.
            Kind::Driftwood => Stores::new(1 + r % 2, 0, 0, 0, 0),
            Kind::Crate => Stores::new(0, 1 + r, 0, 1, 0),
            Kind::Barrel => Stores::new(0, 1, 0, 0, 3 + r),
            Kind::Bundle => Stores::new(0, 0, 1 + r % 2, 0, 0),
            Kind::Basket => Stores::new(0, 0, 0, 1 + r % 2, 0),
            Kind::Scrap => Stores::new(0, 2 + r, 0, 0, 0),
            Kind::Castaway | Kind::Dog | Kind::Bottle => Stores::new(0, 0, 0, 0, 0),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Kind::Driftwood => "driftwood",
            Kind::Crate => "crate",
            Kind::Barrel => "barrel",
            Kind::Bundle => "bundle",
            Kind::Basket => "basket",
            Kind::Scrap => "scrap",
            Kind::Castaway => "castaway",
            Kind::Dog => "dog",
            Kind::Bottle => "bottle",
        }
    }

    /// The half size, for picking with the pointer and touching the hull.
    pub fn radius(self) -> f32 {
        match self {
            Kind::Driftwood | Kind::Castaway => 6.0,
            Kind::Crate | Kind::Barrel => 5.0,
            _ => 4.0,
        }
    }
}

/// One floating thing in this many is a castaway, past mile 2.
pub const CASTAWAY_ONE_IN: u32 = 90;

/// The notes in the bottles, found in this order: a boat that went down the
/// river before, writing back to whoever comes after.
pub const NOTES: [&str; 12] = [
    "\"We set off from the high stream in spring. The water was cold, and so were we.\"",
    "\"Traded a fiddle string for a whole basket of apples at the market. Worth it.\"",
    "\"The herons don't mind you if you drift by quietly.\"",
    "\"Lost our good rope at the old lock. The keeper laughed. A kind laugh.\"",
    "\"Fog for three days. We sang so other boats would hear us coming.\"",
    "\"The dog jumped in after a duck and came back with a stick. Very proud.\"",
    "\"The lighthouse parcels always have socks in them. Always.\"",
    "\"Built a second floor, then a third. The low bridge taught us to fold them.\"",
    "\"Winter. Ice knocked a hole in the bow and we patched it with a door.\"",
    "\"Someone on the bank waved every morning for a week. We never learned their name.\"",
    "\"They say the festival lanterns float all the way to the sea.\"",
    "\"We never went back. Nobody does. It is better further on.\"",
];

/// One floating thing in this many is a bottle with a note, past mile 1.
pub const BOTTLE_ONE_IN: u32 = 70;

/// Whether the crew want this thing: a castaway, a dog or a bottle always, else something the stores have room for.
fn wanted(i: &Item, stores: &Stores, caps: &Stores) -> bool {
    if matches!(i.kind, Kind::Castaway | Kind::Dog | Kind::Bottle) {
        return true;
    }
    let got = i.kind.yield_of(i.roll);
    Good::ALL
        .iter()
        .any(|&g| got.get(g) > 0 && stores.get(g) < caps.get(g))
}

/// Which kinds float in a region, by weight, in the order of `KINDS`.
const KINDS: [Kind; 6] = [
    Kind::Driftwood,
    Kind::Crate,
    Kind::Barrel,
    Kind::Bundle,
    Kind::Basket,
    Kind::Scrap,
];

fn weights(region: Region) -> [u32; 6] {
    match region {
        Region::Highland => [2, 1, 2, 0, 1, 2],
        Region::Pines => [2, 2, 2, 1, 1, 2],
        Region::Farmland => [1, 3, 3, 1, 1, 2],
        Region::Town => [1, 4, 3, 1, 1, 4],
        Region::Marsh => [1, 1, 2, 1, 1, 2],
        Region::Delta => [1, 3, 3, 1, 1, 3],
    }
}

/// How far past a floating thing's edge a click or a tap still hits it:
/// enough for a fingertip on a phone.
pub const TAP_SLOP: f32 = 12.0;

/// One floating thing.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub id: u32,
    pub kind: Kind,
    pub pos: Vec2,
    /// Its own roll: what it gives, how it lies.
    pub roll: u32,
    /// Whether a hook has it.
    pub hooked: bool,
}

/// A hook thrown from the boat at an item.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hook {
    pub item: u32,
    /// Steps since it was thrown.
    pub age: u32,
    /// Where on the deck it was thrown from, relative to the boat's grid.
    pub from: Vec2,
}

/// A "+3 wood" that rises from where something came aboard.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Popup {
    pub pos: Vec2,
    pub good: Good,
    pub amount: u32,
    pub age: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FlotsamTuning {
    /// The mean gap between floating things along the river, px.
    pub gap: f32,
    /// Their speed as a share of the current the boat feels.
    pub speed: f32,
    /// How far from the boat's middle a hook reaches, px.
    pub reach: f32,
    /// Steps a hook takes to fly out.
    pub throw: u32,
    /// Steps it takes to reel in.
    pub reel: u32,
    /// Steps between hooks thrown by the autopilot.
    pub auto_every: u32,
}

/// Everything floating, and the hooks out.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Flotsam {
    pub items: Vec<Item>,
    pub hooks: Vec<Hook>,
    pub popups: Vec<Popup>,
    /// The x up to which items have been spawned.
    pub spawned_to: f32,
    pub next_id: u32,
    pub auto_wait: u32,
    /// The x past which the next bottle may float, so the notes come spread out.
    #[serde(default)]
    pub next_bottle: f32,
}

/// The least distance between two bottles, in miles.
pub const BOTTLE_MILES: f32 = 1.5;

/// What came aboard in a step, for events.
pub struct Landed {
    pub kind: Kind,
    pub got: Stores,
    pub at: Vec2,
}

impl Flotsam {
    pub fn new(start_x: f32) -> Flotsam {
        Flotsam {
            items: Vec::new(),
            hooks: Vec::new(),
            popups: Vec::new(),
            spawned_to: start_x,
            next_id: 1,
            auto_wait: 0,
            next_bottle: 0.0,
        }
    }

    pub fn item(&self, id: u32) -> Option<&Item> {
        self.items.iter().find(|i| i.id == id)
    }

    /// Spawns ahead of the view and drops what is far behind.
    pub fn spawn(
        &mut self,
        rng: &mut Rng,
        river: &River,
        view_left: f32,
        view_w: f32,
        t: &FlotsamTuning,
    ) {
        let ahead = view_left + view_w + 120.0;
        while self.spawned_to < ahead {
            self.spawned_to += t.gap * rng.range_f32(0.4, 1.6);
            let x = self.spawned_to;
            let half = river.half_width(x);
            let mut y = river.center(x) + rng.range_f32(-0.8, 0.8) * half;
            // Round an island, down one way or the other, and mostly its own kind.
            let mut own = None;
            if let Some(fork) = river.fork_at(x)
                && river.island_half(x) > 0.0
            {
                let side: i8 = if rng.chance(0.5) { -1 } else { 1 };
                let (top, bottom) = river.lane(x, side);
                y = (top + bottom) * 0.5 + rng.range_f32(-0.35, 0.35) * (bottom - top);
                if rng.chance(crate::forks::OWN_SHARE) {
                    own = fork.way(side).kind();
                }
            }
            let w = weights(river.region(x));
            let total: u32 = w.iter().sum();
            let mut pick = rng.u32() % total;
            let mut kind = KINDS[0];
            for (k, &n) in KINDS.iter().zip(w.iter()) {
                if pick < n {
                    kind = *k;
                    break;
                }
                pick -= n;
            }
            if let Some(k) = own {
                kind = k;
            }
            // Now and then, past the first miles, someone in the water.
            let rare = rng.u32();
            if x > crate::river::MILE * 2.0 && rare.is_multiple_of(CASTAWAY_ONE_IN) {
                kind = Kind::Castaway;
            } else if x > crate::river::MILE
                && x >= self.next_bottle
                && (rare / CASTAWAY_ONE_IN).is_multiple_of(BOTTLE_ONE_IN)
            {
                kind = Kind::Bottle;
                self.next_bottle = x + crate::river::MILE * BOTTLE_MILES;
            }
            let pos = vec2(x, y);
            if river.in_water(pos) {
                self.items.push(Item {
                    id: self.next_id,
                    kind,
                    pos,
                    roll: rng.u32(),
                    hooked: false,
                });
                self.next_id += 1;
            }
        }
        let behind = view_left - 160.0;
        self.items.retain(|i| i.pos.x > behind || i.hooked);
    }

    /// Puts one item in the water, for a landmark.
    pub fn put(&mut self, kind: Kind, pos: Vec2, roll: u32) {
        self.items.push(Item {
            id: self.next_id,
            kind,
            pos,
            roll,
            hooked: false,
        });
        self.next_id += 1;
    }

    /// Moves the items with the current, keeping them off the banks.
    pub fn drift(&mut self, river: &River, current: f32, t: &FlotsamTuning) {
        for i in &mut self.items {
            if i.hooked {
                continue;
            }
            i.pos.x += current * river.current(i.pos.x) * t.speed / 60.0;
            let c = river.center(i.pos.x);
            let half = river.half_width(i.pos.x) - i.kind.radius() - 2.0;
            i.pos.y = i.pos.y.clamp(c - half, c + half);
            // Round an island, carried aside to the nearer way.
            i.pos.y = river.keep_in_channel(i.pos.x, i.pos.y, i.kind.radius() + 2.0);
        }
    }

    /// Throws a hook at the item nearest `at`, if one is close to it and in reach.
    /// Returns the item's id.
    pub fn throw_at(
        &mut self,
        boat: &Boat,
        at: Vec2,
        max_hooks: usize,
        t: &FlotsamTuning,
    ) -> Option<u32> {
        if self.hooks.len() >= max_hooks {
            return None;
        }
        let from = boat.center();
        let mut best: Option<(f32, u32)> = None;
        for i in &self.items {
            if i.hooked || (i.pos - from).length() > t.reach {
                continue;
            }
            let d = (i.pos - at).length();
            if d <= i.kind.radius() + crate::flotsam::TAP_SLOP && best.is_none_or(|(bd, _)| d < bd)
            {
                best = Some((d, i.id));
            }
        }
        let (_, id) = best?;
        self.hook(boat, id);
        Some(id)
    }

    fn hook(&mut self, boat: &Boat, id: u32) {
        if let Some(i) = self.items.iter_mut().find(|i| i.id == id) {
            i.hooked = true;
            let hull = boat.hull_rect();
            let side = if i.pos.y < hull.center().y {
                hull.y + 2.0
            } else {
                hull.bottom() - 2.0
            };
            let x = i.pos.x.clamp(hull.x + 4.0, hull.right() - 4.0);
            self.hooks.push(Hook {
                item: id,
                age: 0,
                from: vec2(x, side) - boat.pos,
            });
        }
    }

    /// The item worth hooking for the autopilot: the nearest in reach that the
    /// stores have room for.
    pub fn best_in_reach(
        &self,
        boat: &Boat,
        stores: &Stores,
        caps: &Stores,
        t: &FlotsamTuning,
    ) -> Option<u32> {
        let from = boat.center();
        let mut best: Option<(f32, u32)> = None;
        for i in &self.items {
            if i.hooked {
                continue;
            }
            let d = (i.pos - from).length();
            if d > t.reach * 0.9 {
                continue;
            }
            if wanted(i, stores, caps) && best.is_none_or(|(bd, _)| d < bd) {
                best = Some((d, i.id));
            }
        }
        best.map(|(_, id)| id)
    }

    /// The y of the nearest wanted item ahead, for the autopilot to steer to.
    pub fn wanted_ahead(&self, boat: &Boat, stores: &Stores, caps: &Stores) -> Option<f32> {
        let c = boat.center();
        let mut best: Option<(f32, f32)> = None;
        for i in &self.items {
            let dx = i.pos.x - c.x;
            if i.hooked || !(30.0..260.0).contains(&dx) {
                continue;
            }
            if !wanted(i, stores, caps) {
                continue;
            }
            if best.is_none_or(|(bd, _)| dx < bd) {
                best = Some((dx, i.pos.y));
            }
        }
        best.map(|(_, y)| y)
    }

    /// Throws for the autopilot every so often.
    pub fn auto_throw(
        &mut self,
        boat: &Boat,
        stores: &Stores,
        caps: &Stores,
        max_hooks: usize,
        t: &FlotsamTuning,
    ) {
        if self.auto_wait > 0 {
            self.auto_wait -= 1;
            return;
        }
        if self.hooks.len() >= max_hooks {
            return;
        }
        if let Some(id) = self.best_in_reach(boat, stores, caps, t) {
            self.hook(boat, id);
            self.auto_wait = t.auto_every;
        }
    }

    /// Flies the hooks, reels in, and takes aboard what the hull touches or a
    /// hook brings in. Returns what landed.
    pub fn haul(
        &mut self,
        boat: &Boat,
        stores: &mut Stores,
        caps: &Stores,
        t: &FlotsamTuning,
    ) -> Vec<Landed> {
        let mut landed = Vec::new();
        let mut done: Vec<u32> = Vec::new();
        for h in &mut self.hooks {
            h.age += 1;
            let Some(item) = self.items.iter_mut().find(|i| i.id == h.item) else {
                done.push(h.item);
                continue;
            };
            if h.age > t.throw {
                // Reel: the item comes to where the hook was thrown from.
                let to = boat.pos + h.from;
                let left = (t.throw + t.reel).saturating_sub(h.age) as f32 + 1.0;
                item.pos += (to - item.pos) / left;
                if h.age >= t.throw + t.reel {
                    done.push(h.item);
                }
            }
        }
        // Touching the hull: anything inside the hull's box, near a hull cell.
        let hull = boat.hull_rect();
        for i in &self.items {
            if i.hooked {
                continue;
            }
            let near = Rect::new(hull.x - 2.0, hull.y - 2.0, hull.w + 6.0, hull.h + 4.0);
            if near.contains(i.pos) {
                let (col, row) = boat.grid_at(i.pos);
                let touching =
                    (-1..=1).any(|dc| (-1..=1).any(|dr| boat.has(0, col + dc, row + dr)));
                if touching {
                    done.push(i.id);
                }
            }
        }
        for id in done {
            self.hooks.retain(|h| h.item != id);
            let Some(n) = self.items.iter().position(|i| i.id == id) else {
                continue;
            };
            let item = self.items.remove(n);
            let offer = item.kind.yield_of(item.roll);
            let mut got = Stores::default();
            let mut up = 0.0;
            for g in Good::ALL {
                let n = stores.add(g, offer.get(g), caps);
                *got.get_mut(g) = n;
                if n > 0 {
                    self.popups.push(Popup {
                        pos: item.pos - vec2(0.0, up),
                        good: g,
                        amount: n,
                        age: 0,
                    });
                    up += 9.0;
                }
            }
            landed.push(Landed {
                kind: item.kind,
                got,
                at: item.pos,
            });
        }
        for p in &mut self.popups {
            p.age += 1;
            p.pos.y -= 0.25;
        }
        self.popups.retain(|p| p.age < 90);
        landed
    }

    /// Where a hook's head is drawn, and the boat end of its line.
    pub fn hook_line(&self, boat: &Boat, h: &Hook, t: &FlotsamTuning) -> Option<(Vec2, Vec2)> {
        let item = self.item(h.item)?;
        let from = boat.pos + h.from;
        let head = if h.age <= t.throw {
            let k = h.age as f32 / t.throw.max(1) as f32;
            from + (item.pos - from) * k - vec2(0.0, trig::sin(k * core::f32::consts::PI) * 14.0)
        } else {
            item.pos
        };
        Some((from, head))
    }
}
