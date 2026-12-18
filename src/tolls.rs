//! Tolls: dues the boat pays as it goes, so coins keep a use on a long
//! voyage. The lock keeper, the bridge keeper and the ferryman take dues on
//! every lap, and a keeper on one way round most forks takes a toll for it.
//! Each is priced by the hull's size, so a bigger boat pays more.
//!
//! A toll never holds the boat. When the purse is short the keeper waves the
//! boat through and takes nothing.

use engine::prelude::*;

use crate::forks::{self, Fork};
use crate::river::hash;
use crate::towns::CoinPop;
use crate::{Event, World};

/// Where a toll is taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Toll {
    Lock,
    Bridge,
    Ferry,
    /// One way round a fork's island.
    Way,
}

/// The least any toll costs.
pub const LEAST: u32 = 5;

impl Toll {
    /// Half coins a hull cell.
    fn halves(self) -> u32 {
        match self {
            Toll::Lock => 2,
            Toll::Bridge | Toll::Ferry => 1,
            Toll::Way => 3,
        }
    }

    /// Who takes it.
    pub fn keeper(self) -> &'static str {
        match self {
            Toll::Lock => "The lock keeper",
            Toll::Bridge => "The bridge keeper",
            Toll::Ferry => "The ferryman",
            Toll::Way => "The toll keeper on the island",
        }
    }

    /// What for, after "for".
    fn what(self) -> &'static str {
        match self {
            Toll::Lock => "the lock",
            Toll::Bridge => "passing under the bridge",
            Toll::Ferry => "lifting the rope",
            Toll::Way => "this way round",
        }
    }
}

/// What a toll costs a boat of `hull` cells: a share a cell, at least LEAST.
pub fn price_for(kind: Toll, hull: usize) -> u32 {
    ((hull as u32 * kind.halves()).div_ceil(2)).max(LEAST)
}

/// What a toll costs the boat as it is.
pub fn price(w: &World, kind: Toll) -> u32 {
    price_for(kind, w.boat.hull().count())
}

/// The way round fork `f` that has a toll keeper, if one: -1 above the island,
/// 1 below. The first fork, the one to learn on, has none.
pub fn toll_side(seed: u32, f: &Fork) -> Option<i8> {
    if f.n == 1 || !forks::after(f.n) {
        return None;
    }
    Some(if hash(seed ^ 0x7011, f.n).is_multiple_of(2) {
        -1
    } else {
        1
    })
}

/// Takes a toll if the purse holds it, or waves the boat through if not.
/// Returns whether it was paid.
pub fn pay(w: &mut World, kind: Toll, events: &mut Vec<Event>) -> bool {
    let cost = price(w, kind);
    let paid = w.purse.coins >= cost;
    if paid {
        w.purse.coins -= cost;
        w.purse.spent += cost;
        w.purse.tolls += cost;
        w.purse.pops.push(CoinPop {
            pos: w.boat.center() + vec2(0.0, -14.0),
            amount: cost,
            age: 0,
            paid: true,
        });
        w.say(format!(
            "{} takes {cost} coins for {}.",
            kind.keeper(),
            kind.what()
        ));
    } else {
        w.purse.waived += 1;
        w.say(format!(
            "{} asks {cost} coins for {}, sees the purse and waves us through.",
            kind.keeper(),
            kind.what()
        ));
    }
    events.push(Event::Toll { paid });
    paid
}
