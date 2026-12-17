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

fn shows_hint(w: &World) -> bool {
    let mut d = DrawList::default();
    w.draw(&mut d);
    d.commands().iter().any(|c| match &c.op {
        Op::Text { text, .. } => text.contains("hook it"),
        _ => false,
    })
}

#[test]
fn the_lesson_waits_while_the_screen_is_for_watching() {
    let mut w = World::new(3, Tuning::default());
    let mut events = Vec::new();
    w.step(&Input::NONE, &mut events);
    assert!(shows_hint(&w));
    for _ in 0..w.tuning.camera.watch_after {
        w.step(&Input::NONE, &mut events);
    }
    assert!(w.watching());
    assert!(!shows_hint(&w));
    let steer = Input {
        up: true,
        ..Input::default()
    };
    w.step(&steer, &mut events);
    assert!(shows_hint(&w));
}

#[test]
fn the_name_of_the_game_shows_as_a_voyage_begins_then_fades() {
    let mut w = World::new(3, Tuning::default());
    let mut events = Vec::new();
    let shown = |w: &World| {
        let mut d = DrawList::default();
        w.draw(&mut d);
        d.tagged("title").count()
    };
    assert!(shown(&w) > 0, "no title at the start");
    for _ in 0..house_boat::draw::TITLE {
        w.step(&Input::NONE, &mut events);
    }
    assert_eq!(shown(&w), 0, "the title is still up");
}
