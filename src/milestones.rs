//! Milestones of the voyage: a bed, more crew, more floors, miles, a dog, a
//! lap of the landmarks, a year afloat. Each is told once in the log when it
//! is first reached, and the voyage log lists them. Reached ones stay reached.

use crate::World;
use crate::boat::Room;

/// A milestone: its name in the log, and whether the world has reached it.
pub type Milestone = (&'static str, fn(&World) -> bool);

pub const ALL: &[Milestone] = &[
    ("A bed aboard", |w| w.boat.count(Room::Bed) > 0),
    ("Ten miles down", |w| w.miles >= 10),
    ("A second floor", |w| w.boat.top_floor() >= 1),
    ("Five aboard", |w| w.crew.len() >= 5),
    ("A dog aboard", |w| w.pet.is_some()),
    ("A third floor", |w| w.boat.top_floor() >= 2),
    ("Twenty-five miles down", |w| w.miles >= 25),
    ("Eight aboard", |w| w.crew.len() >= 8),
    ("The boat dressed in full", |w| {
        w.dressed >= crate::DRESSINGS
    }),
    ("A full lap of the landmarks", |w| w.landmarks.next >= 10),
    ("Fifty miles down", |w| w.miles >= 50),
    ("A whole year afloat", |w| w.clock().0 > 16),
    ("Every note from a bottle", |w| {
        w.notes as usize >= crate::flotsam::NOTES.len()
    }),
    ("A hundred miles down", |w| w.miles >= 100),
    // New ones go on the end: a save keeps them by their place.
    ("A wedding on deck", |w| w.wedding.is_some()),
    ("Two hundred miles down", |w| w.miles >= 200),
    ("Two whole years afloat", |w| w.clock().0 > 32),
    ("A passenger seen safely home", |w| w.fares.carried >= 1),
    ("Ten parcels delivered", |w| w.fares.delivered >= 10),
    ("Twenty-five passengers", |w| w.fares.carried >= 25),
    ("A hundred potfuls cooked", |w| w.kitchen.pots >= 100),
    ("Every recipe known", |w| {
        w.kitchen.known.len() >= crate::cooking::Dish::learned().len()
    }),
    ("A master of a trade aboard", |w| {
        w.crew.iter().any(|m| {
            m.skills
                .best()
                .is_some_and(|(_, l)| l >= crate::growth::TOP)
        })
    }),
    ("Six kinds of rooms that work together", |w| {
        w.pairs.is_some_and(|k| k.count_ones() >= 6)
    }),
    ("A cat aboard", |w| {
        w.cat.as_ref().is_some_and(|c| c.land.is_none())
    }),
    ("A wish come true", |w| w.wishes.granted >= 1),
    ("Ten wishes come true", |w| w.wishes.granted >= 10),
    ("A letter from an old passenger", |w| w.friends.came >= 1),
    ("An old passenger back aboard", |w| w.friends.back >= 1),
    ("A passenger who stayed for good", |w| w.friends.stayed >= 1),
];

/// The milestones reached, as bits of `ALL`.
pub fn met(w: &World) -> u32 {
    ALL.iter()
        .enumerate()
        .filter(|(_, (_, reached))| reached(w))
        .fold(0, |bits, (k, _)| bits | 1 << k)
}

/// Marks what is newly reached and tells it in the log. The first look, at a
/// new world or an old save, marks what is already so without a word.
pub fn step(w: &mut World, events: &mut Vec<crate::Event>) {
    let now = met(w);
    let Some(had) = w.milestones else {
        w.milestones = Some(now);
        return;
    };
    let new = now & !had;
    if new == 0 {
        return;
    }
    w.milestones = Some(had | new);
    for (k, (name, _)) in ALL.iter().enumerate() {
        if new & 1 << k != 0 {
            w.say(format!("Milestone: {}.", name.to_lowercase()));
            events.push(crate::Event::Milestone { n: k as u32 });
        }
    }
}

/// How many are reached, and the names of the reached ones, in order.
pub fn reached(w: &World) -> Vec<&'static str> {
    let bits = w.milestones.unwrap_or(0);
    ALL.iter()
        .enumerate()
        .filter(|(k, _)| bits & 1 << k != 0)
        .map(|(_, (name, _))| *name)
        .collect()
}

/// The first milestone not reached yet.
pub fn next(w: &World) -> Option<&'static str> {
    let bits = w.milestones.unwrap_or(0);
    ALL.iter()
        .enumerate()
        .find(|(k, _)| bits & 1 << k == 0)
        .map(|(_, (name, _))| *name)
}
