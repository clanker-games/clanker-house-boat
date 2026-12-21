//! The crew keep the boat running, and ask for what it lacks: the player
//! decides what to build. An ask shows in the log, as a bubble over who asked
//! and as a mark on the build button and the bar; opening build mode picks
//! the piece asked for and points at where it would go, and marking one out
//! answers it.

use engine::prelude::*;
use house_boat::asks::Why;
use house_boat::boat::Room;
use house_boat::build::{BAR, Tool};
use house_boat::stores::{Good, Stores};
use house_boat::{Event, Tuning, World};

fn night_start() -> World {
    let mut t = Tuning::default();
    t.day.start_hour = 22.0;
    t.day.weather = "clear".into();
    World::new(3, t)
}

fn steps(w: &mut World, n: u32, input: &Input) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..n {
        w.step(input, &mut events);
    }
    events
}

#[test]
fn a_new_boat_starts_with_a_small_stove() {
    let w = World::new(1, Tuning::default());
    assert_eq!(w.boat.count(Room::Stove), 1);
}

#[test]
fn sleeping_on_the_boards_someone_asks_for_a_bed_and_build_mode_points_at_it() {
    let mut w = night_start();
    steps(&mut w, 700, &Input::default());
    let ask = w
        .asks
        .iter()
        .find(|a| a.why == Why::NoBed)
        .expect("a bed asked for")
        .clone();
    assert_eq!(ask.tool, Tool::Room(Room::Bed));
    assert!(w.log.iter().any(|l| l.text.contains("asks for a bed")));
    // The bubble over who asked, and the mark on the build button.
    let mut d = DrawList::default();
    w.draw(&mut d);
    assert!(d.tagged("ask_bubble").count() > 0, "no bubble");
    assert!(d.tagged("ask_mark").count() > 0, "no mark on BUILD");
    // Build mode opens on the bed, with the cursor where one fits.
    let mut events = Vec::new();
    w.step(
        &Input {
            start: true,
            ..Input::default()
        },
        &mut events,
    );
    w.step(&Input::default(), &mut events);
    assert!(w.build.open);
    assert_eq!(BAR[w.build.tool], Tool::Room(Room::Bed));
    let mut d = DrawList::default();
    w.draw(&mut d);
    assert!(d.tagged("slot_ask").count() > 0, "no mark on the bar");
    // Marking it out answers the ask, though the stores cannot pay for it yet.
    w.stores = Stores::new(0, 0, 0, 10, 10);
    w.step(
        &Input {
            a: true,
            ..Input::default()
        },
        &mut events,
    );
    w.step(&Input::default(), &mut events);
    assert_eq!(w.plans.len(), 1, "{events:?}");
    assert_eq!(w.plans[0].tool, Tool::Room(Room::Bed));
    assert!(w.asks.iter().all(|a| a.why != Why::NoBed));
    // Not asked again while the bed is on the way.
    w.step(
        &Input {
            start: true,
            ..Input::default()
        },
        &mut events,
    );
    steps(&mut w, 3000, &Input::default());
    assert!(w.asks.iter().all(|a| a.why != Why::NoBed));
}

#[test]
fn more_aboard_than_a_stove_can_cook_for_and_someone_asks_for_another() {
    let mut t = Tuning::default();
    t.day.start_hour = 9.0;
    let mut w = World::new(2, t);
    while w.crew.len() < 6 {
        w.add_crew();
    }
    steps(&mut w, 2000, &Input::default());
    let ask = w
        .asks
        .iter()
        .find(|a| a.why == Why::Stove)
        .expect("a stove asked for");
    assert_eq!(ask.tool, Tool::Room(Room::Stove));
    assert!(ask.words("Ada", 6).contains("cannot cook for 6"));
}

#[test]
fn an_ask_goes_once_what_it_was_about_has_passed() {
    let mut w = night_start();
    steps(&mut w, 700, &Input::default());
    assert!(w.asks.iter().any(|a| a.why == Why::NoBed));
    // A bed put in by hand: the ask goes at the next look.
    let (col, row) = w
        .boat
        .cells
        .iter()
        .find(|c| c.floor == 0 && c.room == Room::Deck)
        .map(|c| (c.col, c.row))
        .unwrap();
    w.boat.set_room(0, col, row, Room::Bed);
    steps(&mut w, 700, &Input::default());
    assert!(w.asks.iter().all(|a| a.why != Why::NoBed));
}

#[test]
fn a_save_keeps_the_asks() {
    let mut w = night_start();
    steps(&mut w, 700, &Input::default());
    assert!(!w.asks.is_empty());
    let save = w.save().expect("a save");
    let loaded = World::load(3, w.tuning.clone(), &save).expect("it loads");
    assert_eq!(loaded.asks, w.asks);
}

#[test]
fn with_no_room_for_more_wood_someone_asks_for_a_woodpile() {
    let mut t = Tuning::default();
    t.day.start_hour = 9.0;
    t.shore.auto = false;
    let mut w = World::new(2, t);
    let caps = house_boat::stores::caps(&w.boat);
    let mut events = Vec::new();
    for _ in 0..2000 {
        // Keep the wood at its cap, and everything else well short of it.
        w.stores = Stores::new(caps.wood, 0, 0, caps.food / 2, caps.water / 2);
        w.step(&Input::default(), &mut events);
        if w.asks.iter().any(|a| a.why == Why::Full(Good::Wood)) {
            break;
        }
    }
    let ask = w
        .asks
        .iter()
        .find(|a| a.why == Why::Full(Good::Wood))
        .expect("a store for wood asked for");
    assert_eq!(ask.tool, Tool::Room(Room::Woodpile));
    assert!(
        ask.words("Ada", 2).contains("a woodpile"),
        "{}",
        ask.words("Ada", 2)
    );
}
