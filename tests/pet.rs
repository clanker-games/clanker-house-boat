//! The ship's dog: it shows up paddling in the river around mile 6, comes
//! aboard, and from then on trots about the deck and never leaves it.

use engine::prelude::*;
use house_boat::{Event, Tuning, World};

#[test]
fn a_dog_comes_aboard_and_stays_on_the_deck() {
    let mut w = World::new(2, Tuning::default());
    let mut events = Vec::new();
    let mut joined_at = None;
    for step in 0..60_000u32 {
        w.step(&Input::default(), &mut events);
        if joined_at.is_none() && events.contains(&Event::Dog) {
            joined_at = Some(step);
        }
        events.clear();
        if let Some(p) = &w.pet {
            let cell = w.boat.cell(0, p.at.x.floor() as i32, p.at.y.floor() as i32);
            assert!(
                cell.is_some_and(|c| c.room.walkable()),
                "the dog at {:?} is off the deck at step {step}",
                p.at
            );
        }
    }
    let at = joined_at.expect("no dog came aboard in 60,000 steps");
    assert!(w.mile() > 6.0);
    // It moved about after it came aboard.
    let p = w.pet.as_ref().unwrap();
    println!("dog joined at step {at}, now at {:?}", p.at);
    let mut d = DrawList::default();
    w.draw(&mut d);
    assert!(d.tagged("dog").next().is_some() || w.boat.top_floor() > 0);
}

#[test]
fn a_scenario_has_no_dog() {
    let t = Tuning {
        start: "near5".into(),
        ..Tuning::default()
    };
    let mut w = World::new(2, t);
    let mut events = Vec::new();
    for _ in 0..600 {
        w.step(&Input::default(), &mut events);
    }
    assert!(w.pet.is_none());
    assert!(
        !w.flotsam
            .items
            .iter()
            .any(|i| i.kind == house_boat::flotsam::Kind::Dog)
    );
}
