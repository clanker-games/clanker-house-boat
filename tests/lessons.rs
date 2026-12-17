//! The first trip's lesson: it starts on a new voyage, moves on as the world
//! shows each step done, finishes, and does not start in a scenario.

use engine::prelude::*;
use house_boat::boat::Room;
use house_boat::lessons::LESSONS;
use house_boat::{Tuning, World};

fn shown(w: &World) -> Option<&'static str> {
    w.lessons.now(LESSONS).map(|n| n.step.name)
}

fn go(w: &mut World, steps: u32) {
    let mut events = Vec::new();
    for _ in 0..steps {
        w.step(&Input::default(), &mut events);
    }
}

#[test]
fn the_lessons_are_well_formed() {
    engine::lessons::check_lessons(LESSONS).unwrap();
}

#[test]
fn the_first_trip_walks_from_hook_to_leaving_it_be() {
    let mut w = World::new(5, Tuning::default());
    go(&mut w, 2);
    assert_eq!(shown(&w), Some("first_hook"));
    w.thrown = 1;
    go(&mut w, 1);
    assert_eq!(shown(&w), Some("first_build_mode"));
    w.build.open = true;
    go(&mut w, 1);
    assert_eq!(shown(&w), Some("first_bed"));
    w.boat.set_room(0, 8, 3, Room::Bed);
    w.build.open = false;
    go(&mut w, 1);
    assert_eq!(shown(&w), Some("first_leave_it"));
    let wait = w.tuning.camera.idle_helm + 2;
    go(&mut w, wait);
    assert_eq!(shown(&w), None);
    assert!(w.lessons.finished(&LESSONS[0]));
}

#[test]
fn a_scenario_has_no_lesson() {
    let t = Tuning {
        start: "homestead".into(),
        ..Tuning::default()
    };
    let mut w = World::new(5, t);
    go(&mut w, 30);
    assert_eq!(shown(&w), None);
}
