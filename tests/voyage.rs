//! A long voyage left alone: a line of pieces marked out at the start, then an
//! hour of play with no input goes past the lighthouse twice; the crew put up
//! every piece in the line, the beds take a crew of three or more, and the
//! crew stay fed. Nothing is built beyond the line.

use engine::prelude::*;
use house_boat::boat::Room;
use house_boat::{Tuning, World};

#[test]
fn an_hour_alone_goes_past_two_laps_of_landmarks_building_the_line_with_a_fed_crew() {
    let mut w = World::new(
        7,
        Tuning {
            start: "queued".into(),
            ..Tuning::default()
        },
    );
    let line = w.plans.len();
    let cells = w.planned_boat().cells.len();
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
        w.plans.is_empty(),
        "{} of {line} pieces still waiting",
        w.plans.len()
    );
    assert_eq!(
        w.boat.cells.len(),
        cells,
        "built beyond the line ({cells_half} at half time)"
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
