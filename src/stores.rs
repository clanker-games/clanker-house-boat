//! What the boat carries: wood, scrap, cloth, food and water, each with a cap
//! that grows with the crates and barrels on board.

use serde::{Deserialize, Serialize};

use crate::boat::{Boat, Room};

/// A kind of goods.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Good {
    Wood,
    Scrap,
    Cloth,
    Food,
    Water,
}

impl Good {
    pub const ALL: [Good; 5] = [
        Good::Wood,
        Good::Scrap,
        Good::Cloth,
        Good::Food,
        Good::Water,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Good::Wood => "wood",
            Good::Scrap => "scrap",
            Good::Cloth => "cloth",
            Good::Food => "food",
            Good::Water => "water",
        }
    }
}

/// An amount of each good: what is in the stores, what a thing costs, or a cap.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stores {
    pub wood: u32,
    pub scrap: u32,
    pub cloth: u32,
    pub food: u32,
    pub water: u32,
}

impl Stores {
    pub const fn new(wood: u32, scrap: u32, cloth: u32, food: u32, water: u32) -> Stores {
        Stores {
            wood,
            scrap,
            cloth,
            food,
            water,
        }
    }

    pub fn get(&self, g: Good) -> u32 {
        match g {
            Good::Wood => self.wood,
            Good::Scrap => self.scrap,
            Good::Cloth => self.cloth,
            Good::Food => self.food,
            Good::Water => self.water,
        }
    }

    pub fn get_mut(&mut self, g: Good) -> &mut u32 {
        match g {
            Good::Wood => &mut self.wood,
            Good::Scrap => &mut self.scrap,
            Good::Cloth => &mut self.cloth,
            Good::Food => &mut self.food,
            Good::Water => &mut self.water,
        }
    }

    /// Adds up to `n` of `g` without passing `cap`, and says how many went in.
    pub fn add(&mut self, g: Good, n: u32, cap: &Stores) -> u32 {
        let room = cap.get(g).saturating_sub(self.get(g));
        let n = n.min(room);
        *self.get_mut(g) += n;
        n
    }

    /// Whether every good of `cost` is in the stores.
    pub fn has(&self, cost: &Stores) -> bool {
        Good::ALL.iter().all(|&g| self.get(g) >= cost.get(g))
    }

    /// Takes `cost` out; the caller has checked `has`.
    pub fn take(&mut self, cost: &Stores) {
        for g in Good::ALL {
            *self.get_mut(g) = self.get(g).saturating_sub(cost.get(g));
        }
    }

    /// Cuts each good down to its cap and says what went over the side.
    pub fn trim(&mut self, cap: &Stores) -> Stores {
        let mut lost = Stores::default();
        for g in Good::ALL {
            let over = self.get(g).saturating_sub(cap.get(g));
            *lost.get_mut(g) = over;
            *self.get_mut(g) -= over;
        }
        lost
    }

    /// Whether every good is at its cap.
    pub fn full(&self, cap: &Stores) -> bool {
        Good::ALL.iter().all(|&g| self.get(g) >= cap.get(g))
    }

    /// How full the stores are, 0 to 1, over the goods that have a cap.
    pub fn fullness(&self, cap: &Stores) -> f32 {
        let have: u32 = Good::ALL.iter().map(|&g| self.get(g).min(cap.get(g))).sum();
        let total: u32 = Good::ALL.iter().map(|&g| cap.get(g)).sum();
        if total == 0 {
            1.0
        } else {
            have as f32 / total as f32
        }
    }
}

/// The caps of a boat: a base, more for each crate, water for each barrel.
pub fn caps(boat: &Boat) -> Stores {
    let crates = boat.count(Room::Crate) as u32;
    let barrels = boat.count(Room::Barrel) as u32;
    let cabins = boat.count(Room::Cabin) as u32;
    Stores {
        wood: 20 + 20 * crates,
        scrap: 20 + 20 * crates,
        cloth: 10 + 15 * crates,
        food: 10 + 10 * crates + 5 * cabins,
        water: 4 + 12 * barrels,
    }
}

/// What the boat starts with.
pub const START: Stores = Stores::new(12, 4, 2, 10, 8);
