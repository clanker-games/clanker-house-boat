//! The anchor: {b} drops it and the boat holds still for a minute, then it drags
//! free and needs a rest; {b} again weighs it early.

use engine::prelude::*;
use house_boat::{Event, Tuning, World};

fn go(w: &mut World, steps: u32, events: &mut Vec<Event>) {
    for _ in 0..steps {
        w.step(&Input::default(), events);
    }
}

/// Drifts on until no patch is beside the hull, where {b} would tie up instead.
fn clear_of_the_bank(w: &mut World, events: &mut Vec<Event>) {
    while house_boat::moor::spot(w).is_some() {
        w.step(&Input::default(), events);
    }
}

fn press_b(w: &mut World, events: &mut Vec<Event>) {
    let b = Input {
        b: true,
        ..Input::default()
    };
    w.step(&b, events);
    w.step(&Input::default(), events);
}

#[test]
fn the_anchor_holds_then_drags_free() {
    let mut tuning = Tuning::default();
    tuning.shore.auto = false;
    let mut w = World::new(4, tuning);
    let mut events = Vec::new();
    go(&mut w, 300, &mut events);
    clear_of_the_bank(&mut w, &mut events);
    press_b(&mut w, &mut events);
    assert!(w.anchor.down);
    assert!(events.contains(&Event::Anchor { down: true }));
    let x = w.boat.center().x;
    go(&mut w, 1200, &mut events);
    assert!(
        (w.boat.center().x - x).abs() < 1.0,
        "the boat drifted at anchor"
    );
    let hold = w.tuning.boat.anchor_hold;
    go(&mut w, hold - 1200 + 5, &mut events);
    assert!(!w.anchor.down, "the anchor never dragged free");
    go(&mut w, 120, &mut events);
    assert!(w.boat.center().x > x + 20.0, "the boat did not move on");
    // Resting: another press does nothing yet.
    press_b(&mut w, &mut events);
    assert!(!w.anchor.down);
    let rest = w.tuning.boat.anchor_rest - 120;
    go(&mut w, rest, &mut events);
    clear_of_the_bank(&mut w, &mut events);
    press_b(&mut w, &mut events);
    assert!(w.anchor.down);
    // And up again early.
    press_b(&mut w, &mut events);
    assert!(!w.anchor.down);
    assert!(events.contains(&Event::Anchor { down: false }));
    w.check_invariants().unwrap();
}

#[test]
fn b_in_build_mode_changes_floor_not_the_anchor() {
    let mut w = World::new(4, Tuning::default());
    let mut events = Vec::new();
    go(&mut w, 10, &mut events);
    w.build.open = true;
    press_b(&mut w, &mut events);
    assert!(!w.anchor.down);
}
