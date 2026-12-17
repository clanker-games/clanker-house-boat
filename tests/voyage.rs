//! A long voyage left alone: an hour of play with no input goes past the
//! lighthouse twice with a crew of three or more, beds for them and a
//! floor above, the boat still growing in its second half, and the crew fed.

use engine::prelude::*;
use house_boat::boat::Room;
use house_boat::{Tuning, World};

#[test]
fn an_hour_alone_goes_past_two_laps_of_landmarks_with_a_growing_boat_and_a_fed_crew() {
    let mut w = World::new(7, Tuning::default());
    let mut events = Vec::new();
    let mut cells_half = 0;
    let mut hungry_steps = 0u32;
    for step in 0..216_000u32 {
        w.step(&Input::default(), &mut events);
        events.clear();
        if step == 108_000 {
            cells_half = w.boat.cells.len();
        }
        if w.crew.iter().any(|m| m.food <= 0.0 || m.water <= 0.0) {
            hungry_steps += 1;
        }
    }
    assert!(w.miles >= 26, "only {} miles", w.miles);
    println!(
        "miles {} crew {} cells {} (half {cells_half}) hungry {hungry_steps}",
        w.miles,
        w.crew.len(),
        w.boat.cells.len()
    );
    assert!(w.crew.len() >= 3, "crew {}", w.crew.len());
    assert!(
        w.boat.count(Room::Bed) >= 3,
        "beds {}",
        w.boat.count(Room::Bed)
    );
    assert!(w.boat.cells.iter().any(|c| c.floor > 0), "no floor above");
    assert!(
        w.boat.cells.len() > cells_half,
        "the boat stopped growing at {cells_half} cells"
    );
    // A moment now and then is fine; a hundredth of the hour is not.
    assert!(
        hungry_steps < 2_160,
        "someone went without food or water for {hungry_steps} steps"
    );
    assert!(
        w.crew.len() <= 12,
        "crew {} grew past the plan",
        w.crew.len()
    );
}
