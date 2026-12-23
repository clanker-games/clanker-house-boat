//! What the game keeps between launches: the boat, its crew and stores, how far
//! down the river it is, and the time of day. Not the World: the flotsam, the
//! log and the build mode start fresh.

use serde::{Deserialize, Serialize};

use crate::World;
use crate::boat::Boat;
use crate::crew::Member;
use crate::landmarks::Landmarks;
use crate::stores::Stores;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Kept {
    /// What the fields mean, for later changes.
    #[serde(default)]
    pub version: u32,
    pub tick: u64,
    pub boat: Boat,
    pub stores: Stores,
    pub crew: Vec<Member>,
    pub next_crew: u32,
    pub miles: u32,
    pub day: u32,
    pub landmarks: Landmarks,
    #[serde(default)]
    pub hauled: u32,
    #[serde(default)]
    pub thrown: u32,
    #[serde(default)]
    pub lessons: engine::prelude::Lessons,
    #[serde(default)]
    pub pet: Option<crate::pet::Pet>,
    #[serde(default)]
    pub cat: Option<crate::cat::Cat>,
    #[serde(default = "first_dog_mile")]
    pub dog_mile: u32,
    /// Where the next steamer comes; one going by is not kept.
    #[serde(default = "first_steamer_mile")]
    pub steamer_mile: u32,
    /// How far the crew have dressed the boat.
    #[serde(default)]
    pub dressed: u8,
    /// Notes found in bottles so far.
    #[serde(default)]
    pub notes: u32,
    /// The milestones reached; an older save marks them on its first look.
    #[serde(default)]
    pub milestones: Option<u32>,
    /// The wedding on deck, once it has been.
    #[serde(default)]
    pub wedding: Option<crate::wedding::Wedding>,
    /// The fish book.
    #[serde(default)]
    pub book: crate::fish::Book,
    /// The ways picked on the map, and where the helm stands at the fork in
    /// hand, so a find is not taken twice.
    #[serde(default)]
    pub picks: Vec<(u32, i8)>,
    #[serde(default)]
    pub fork_told: u32,
    #[serde(default)]
    pub fork_in: u32,
    #[serde(default)]
    pub fork_way: i8,
    #[serde(default)]
    pub fork_found: u32,
    /// The angling match under way, and the matches won.
    #[serde(default)]
    pub angling: Option<crate::angling::Match>,
    #[serde(default)]
    pub matches_won: u32,
    #[serde(default)]
    pub purse: crate::towns::Purse,
    /// The passengers and parcels aboard, and the tallies.
    #[serde(default)]
    pub fares: crate::fares::Fares,
    #[serde(default)]
    pub growth: crate::growth::Growth,
    #[serde(default)]
    pub friends: crate::friends::Friends,
    #[serde(default)]
    pub tales: crate::tales::Tales,
    #[serde(default)]
    pub wishes: crate::wishes::Wishes,
    #[serde(default)]
    pub kitchen: crate::cooking::Kitchen,
    #[serde(default)]
    pub pairs: Option<u32>,
    /// The pieces marked out and not yet up.
    #[serde(default)]
    pub plans: Vec<crate::plans::Plan>,
    #[serde(default)]
    pub plan_ids: u32,
    /// A stop at the bank under way, and the stops so far.
    #[serde(default)]
    pub moor: Option<crate::moor::Mooring>,
    #[serde(default)]
    pub moor_wait: u32,
    #[serde(default)]
    pub stops: u32,
    /// What the crew have asked for.
    #[serde(default)]
    pub asks: Vec<crate::asks::Ask>,
    #[serde(default)]
    pub asks_past: Vec<(crate::build::Tool, u64)>,
}

fn first_steamer_mile() -> u32 {
    crate::traffic::FIRST_MILE
}

fn first_dog_mile() -> u32 {
    crate::pet::FIRST_MILE
}

impl Kept {
    pub fn of(w: &World) -> Kept {
        Kept {
            version: 1,
            tick: w.tick,
            boat: w.boat.clone(),
            stores: w.stores,
            crew: w.crew.clone(),
            next_crew: w.next_crew,
            miles: w.miles,
            day: w.day,
            landmarks: w.landmarks.clone(),
            hauled: w.hauled,
            thrown: w.thrown,
            lessons: w.lessons.clone(),
            pet: w.pet.clone(),
            cat: w.cat.clone(),
            dog_mile: w.dog_mile,
            steamer_mile: w.steamer_mile,
            dressed: w.dressed,
            notes: w.notes,
            milestones: w.milestones,
            wedding: w.wedding.clone(),
            book: w.book.clone(),
            picks: w.picks.clone(),
            fork_told: w.fork_told,
            fork_in: w.fork_in,
            fork_way: w.fork_way,
            fork_found: w.fork_found,
            angling: w.angling.clone(),
            matches_won: w.matches_won,
            purse: crate::towns::Purse {
                pops: Vec::new(),
                sell_wait: 0,
                ..w.purse.clone()
            },
            fares: w.fares.clone(),
            growth: w.growth.clone(),
            friends: w.friends.clone(),
            tales: w.tales.clone(),
            wishes: w.wishes.clone(),
            kitchen: w.kitchen.clone(),
            pairs: w.pairs,
            plans: w.plans.clone(),
            plan_ids: w.plan_ids,
            moor: w.moor,
            moor_wait: w.moor_wait,
            stops: w.stops,
            asks: w.asks.clone(),
            asks_past: w.asks_past.clone(),
        }
    }

    /// Puts what was kept into a fresh world.
    pub fn put_into(self, w: &mut World) {
        w.tick = self.tick;
        w.boat = self.boat;
        w.stores = self.stores;
        w.crew = self.crew;
        w.next_crew = self.next_crew;
        w.miles = self.miles;
        w.day = self.day;
        w.landmarks = self.landmarks;
        w.hauled = self.hauled;
        w.thrown = self.thrown;
        w.lessons = self.lessons;
        w.pet = self.pet;
        w.cat = self.cat;
        w.dog_mile = self.dog_mile;
        w.steamer_mile = self.steamer_mile;
        w.dressed = self.dressed;
        w.notes = self.notes;
        w.milestones = self.milestones;
        w.wedding = self.wedding;
        w.book = self.book;
        w.picks = self.picks;
        w.fork_told = self.fork_told;
        w.fork_in = self.fork_in;
        w.fork_way = self.fork_way;
        w.fork_found = self.fork_found;
        w.angling = self.angling;
        w.matches_won = self.matches_won;
        w.purse = self.purse;
        w.fares = self.fares;
        w.growth = self.growth;
        w.friends = self.friends;
        w.tales = self.tales;
        w.wishes = self.wishes;
        w.kitchen = self.kitchen;
        w.pairs = self.pairs;
        w.plans = self.plans;
        w.plan_ids = self.plan_ids;
        w.moor = self.moor;
        w.moor_wait = self.moor_wait;
        w.stops = self.stops;
        w.asks = self.asks;
        w.asks_past = self.asks_past;
        let x = w.boat.center().x;
        w.flotsam = crate::flotsam::Flotsam::new(x - 300.0);
        w.camera_y = w.boat.center().y - crate::VIEW_H * 0.5;
        w.step_camera_now();
        w.log.clear();
        w.say(format!("Back on the river at mile {:.1}.", w.mile()));
    }
}
