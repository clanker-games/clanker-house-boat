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
    /// The pace the river was going at.
    #[serde(default = "plain_pace")]
    pub speed: u8,
    /// The milestones reached; an older save marks them on its first look.
    #[serde(default)]
    pub milestones: Option<u32>,
    /// The wedding on deck, once it has been.
    #[serde(default)]
    pub wedding: Option<crate::wedding::Wedding>,
    /// The fish book.
    #[serde(default)]
    pub book: crate::fish::Book,
}

fn plain_pace() -> u8 {
    1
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
            dog_mile: w.dog_mile,
            steamer_mile: w.steamer_mile,
            dressed: w.dressed,
            notes: w.notes,
            speed: w.speed,
            milestones: w.milestones,
            wedding: w.wedding.clone(),
            book: w.book.clone(),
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
        w.dog_mile = self.dog_mile;
        w.steamer_mile = self.steamer_mile;
        w.dressed = self.dressed;
        w.notes = self.notes;
        w.milestones = self.milestones;
        w.wedding = self.wedding;
        w.book = self.book;
        w.speed = self.speed.clamp(1, crate::MAX_SPEED);
        let x = w.boat.center().x;
        w.flotsam = crate::flotsam::Flotsam::new(x - 300.0);
        w.camera_y = w.boat.center().y - crate::VIEW_H * 0.5;
        w.step_camera_now();
        w.log.clear();
        w.say(format!("Back on the river at mile {:.1}.", w.mile()));
    }
}
