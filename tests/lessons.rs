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
    assert!(w.lessons.finished(lesson("first_trip")));
}

#[test]
fn marking_out_another_piece_ends_the_ask_for_a_bed() {
    use house_boat::build::Tool;
    let mut w = World::new(5, Tuning::default());
    go(&mut w, 2);
    w.thrown = 1;
    go(&mut w, 1);
    w.build.open = true;
    go(&mut w, 1);
    assert_eq!(shown(&w), Some("first_bed"));
    let crate_at = house_boat::build::BAR
        .iter()
        .position(|&t| t == Tool::Room(Room::Crate));
    w.build.tool = crate_at.unwrap();
    let press = Input {
        a: true,
        ..Input::default()
    };
    let mut events = Vec::new();
    let spots = (0..12).flat_map(|c| (0..8).map(move |r| (c, r)));
    let done = (spots.into_iter()).any(|at| {
        w.build.cursor = at;
        w.step(&press, &mut events);
        w.step(&Input::default(), &mut events);
        !w.plans.is_empty()
    });
    assert!(done, "no room for a crate");
    assert_eq!(w.boat.count(Room::Bed), 0);
    assert_eq!(shown(&w), Some("first_leave_it"));
}

fn lesson(name: &str) -> &'static Lesson<World> {
    LESSONS.iter().find(|l| l.name == name).unwrap()
}

#[test]
fn going_up_starts_with_a_look_up_and_walks_to_the_crew_building() {
    let mut w = World::new(5, Tuning::default());
    go(&mut w, 2);
    assert_eq!(shown(&w), Some("first_hook"));
    // The first look at the floor above, with nothing up there.
    w.build.open = true;
    w.build.floor = 1;
    go(&mut w, 1);
    assert_eq!(shown(&w), Some("up_stairs"));
    // The stairs go on the deck: the next step is the floor over them, as the
    // floor above is shown already.
    w.boat.set_room(0, 8, 4, Room::Stairs);
    go(&mut w, 1);
    assert_eq!(shown(&w), Some("up_lay_floor"));
    house_boat::build::put(&mut w.boat, house_boat::build::Tool::Hull, 1, 8, 4);
    go(&mut w, 1);
    assert_eq!(shown(&w), Some("up_shut"));
    w.build.open = false;
    go(&mut w, 1);
    assert!(w.lessons.finished(lesson("going_up")));
    // And the first trip goes on.
    assert!(shown(&w).is_some_and(|s| s.starts_with("first_")));
}

#[test]
fn going_up_never_starts_on_a_boat_already_up_a_floor() {
    let mut w = World::new(5, Tuning::default());
    w.boat.set_room(0, 8, 4, Room::Stairs);
    house_boat::build::put(&mut w.boat, house_boat::build::Tool::Hull, 1, 8, 4);
    w.build.open = true;
    w.build.floor = 1;
    go(&mut w, 2);
    assert_ne!(shown(&w).map(|s| &s[..3]), Some("up_"));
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

#[test]
fn folk_left_on_the_quay_start_the_lesson_of_the_guest_bunk() {
    let mut w = World::new(5, Tuning::default());
    w.lessons.skip("first_trip");
    w.lessons.skip("first_stop");
    go(&mut w, 2);
    assert_eq!(shown(&w), None);
    w.fares.left_at = 1;
    w.fares.left_tick = w.tick;
    go(&mut w, 1);
    assert_eq!(shown(&w), Some("first_bunk"));
    // One marked out will do.
    w.boat.set_room(0, 8, 4, Room::Bunk);
    go(&mut w, 1);
    assert!(w.lessons.finished(lesson("first_fares")));

    // And a boat that is only watched is let be after a while.
    let mut w = World::new(5, Tuning::default());
    w.fares.left_at = 1;
    go(&mut w, 1);
    assert!(!w.lessons.finished(lesson("first_fares")));
    w.tick += 60 * 200;
    go(&mut w, 1);
    assert!(w.lessons.finished(lesson("first_fares")));
}

#[test]
fn at_the_first_quay_with_someone_waiting_the_bunk_is_taught_and_asked_for() {
    let mut w = World::new(7, Tuning::default());
    w.lessons.skip("first_trip");
    w.lessons.skip("first_stop");
    let mut at_quay = 0;
    for _ in 0..24_000 {
        go(&mut w, 1);
        if house_boat::fares::wants_bunk(&w) {
            at_quay += 1;
            assert_eq!(w.fares.left_at, 0, "nobody was left behind yet");
            if at_quay == 1200 {
                break;
            }
        }
    }
    assert_eq!(at_quay, 1200, "never long at a quay by day");
    assert_eq!(shown(&w), Some("first_bunk"));
    assert!((w.asks.iter()).any(|a| a.why == house_boat::asks::Why::Guest));
}

#[test]
fn a_few_miles_down_the_book_is_shown_and_its_pages_turned() {
    let mut w = World::new(5, Tuning::default());
    w.lessons.skip("first_trip");
    w.lessons.skip("first_stop");
    w.miles = 3;
    go(&mut w, 1);
    assert_eq!(shown(&w), Some("first_book_open"));
    w.journal = true;
    go(&mut w, 1);
    assert_eq!(shown(&w), Some("first_book_turn"));
    w.page = w.page.turn(1);
    go(&mut w, 1);
    assert!(w.lessons.finished(lesson("first_book")));
}
