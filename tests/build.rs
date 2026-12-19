//! Building: a piece costs what the bar says, must touch the boat, refuses when
//! the stores are short, and the crew's own plan grows the boat while it is
//! left alone without ever breaking it.

use engine::prelude::*;
use house_boat::boat::{Boat, Room};
use house_boat::build::{self, Refusal, Tool};
use house_boat::river::River;
use house_boat::stores::{self, Stores};
use house_boat::{Event, Tuning, World};

fn setup() -> (Boat, River) {
    let river = River::new(9, 118.0, 120.0);
    let boat = Boat::starter(vec2(100.0, river.center(150.0) - 54.0));
    (boat, river)
}

const PLENTY: Stores = Stores::new(99, 99, 99, 99, 99);

#[test]
fn a_hull_cell_costs_what_the_bar_says_and_must_touch_the_boat() {
    let (mut b, river) = setup();
    let mut s = PLENTY;
    assert_eq!(
        build::can_build(&b, &river, &s, Tool::Hull, 0, 11, 4),
        Ok(())
    );
    build::build(&mut b, &mut s, Tool::Hull, 0, 11, 4);
    assert_eq!(s, Stores::new(99 - Tool::Hull.cost().wood, 99, 99, 99, 99));
    assert!(b.has(0, 11, 4));
    assert_eq!(
        build::can_build(&b, &river, &s, Tool::Hull, 0, 14, 4),
        Err(Refusal::NotTouching)
    );
    assert_eq!(
        build::can_build(&b, &river, &s, Tool::Hull, 0, 11, 4),
        Err(Refusal::Taken)
    );
    assert_eq!(
        build::can_build(&b, &river, &s, Tool::Hull, 0, 40, 4),
        Err(Refusal::OffGrid)
    );
}

#[test]
fn a_room_needs_open_deck_and_the_stores() {
    let (mut b, river) = setup();
    let short = Stores::new(1, 0, 0, 0, 0);
    let bed = Tool::Room(Room::Bed);
    assert_eq!(
        build::can_build(&b, &river, &short, bed, 0, 8, 3),
        Err(Refusal::Short)
    );
    assert_eq!(
        build::can_build(&b, &river, &PLENTY, bed, 0, 7, 4),
        Err(Refusal::NotDeck),
        "the crate is there"
    );
    assert_eq!(
        build::can_build(&b, &river, &PLENTY, bed, 0, 2, 2),
        Err(Refusal::NoCell)
    );
    let mut s = PLENTY;
    build::build(&mut b, &mut s, bed, 0, 8, 3);
    assert_eq!(b.cell(0, 8, 3).unwrap().room, Room::Bed);
    let caps = stores::caps(&b);
    let mut s = Stores::default();
    let back = build::clear(&mut b, &mut s, &caps, 0, 8, 3).unwrap();
    assert_eq!(back.cloth, bed.cost().cloth / 2, "clearing gives back half");
    assert_eq!(b.cell(0, 8, 3).unwrap().room, Room::Deck);
}

#[test]
fn the_top_of_the_stairs_stays_clear_to_walk_on() {
    let (mut b, river) = setup();
    let mut s = PLENTY;
    build::build(&mut b, &mut s, Tool::Room(Room::Stairs), 0, 8, 4);
    build::build(&mut b, &mut s, Tool::Hull, 1, 8, 4);
    for room in [Room::Planter, Room::Crate, Room::Sail] {
        assert_eq!(
            build::can_build(&b, &river, &s, Tool::Room(room), 1, 8, 4),
            Err(Refusal::Landing),
            "{room:?}"
        );
    }
    assert_eq!(
        build::can_build(&b, &river, &s, Tool::Room(Room::Cabin), 1, 8, 4),
        Ok(())
    );
}

#[test]
fn a_floor_above_starts_over_stairs() {
    let (mut b, river) = setup();
    let mut s = PLENTY;
    assert_eq!(
        build::can_build(&b, &river, &s, Tool::Hull, 1, 8, 4),
        Err(Refusal::NoStairs)
    );
    build::build(&mut b, &mut s, Tool::Room(Room::Stairs), 0, 8, 4);
    assert_eq!(
        build::can_build(&b, &river, &s, Tool::Hull, 1, 8, 4),
        Ok(())
    );
    build::build(&mut b, &mut s, Tool::Hull, 1, 8, 4);
    assert_eq!(
        build::can_build(&b, &river, &s, Tool::Hull, 1, 9, 4),
        Ok(())
    );
    assert_eq!(
        build::can_build(&b, &river, &s, Tool::Hull, 1, 12, 4),
        Err(Refusal::NothingBelow)
    );
    assert_eq!(
        build::can_build(&b, &river, &s, Tool::Room(Room::Cabin), 1, 8, 4),
        Ok(())
    );
    assert_eq!(
        build::can_build(&b, &river, &s, Tool::Room(Room::Cabin), 0, 9, 4),
        Err(Refusal::CabinUp)
    );
}

#[test]
fn build_mode_builds_at_the_cursor_with_the_keys() {
    // The piece is marked out at the cursor; once build mode shuts, the crew
    // carry the goods to it and put it up.
    let script = Script::parse_inline(
        "wait:10 start:2 wait:5 down:2 wait:5 down:2 wait:5 a:2 wait:10 start:2 wait:3600",
    )
    .unwrap();
    // The crew's own building off, so the stores tell only of this piece.
    let mut tuning = Tuning::default();
    tuning.build.auto = false;
    tuning.shore.auto = false;
    let run = Run::<World>::new(1, tuning, script);
    let mut runner = run.runner();
    runner.run_to(run.end());
    let count = |f: &dyn Fn(&Event) -> bool| runner.events().iter().filter(|e| f(&e.event)).count();
    assert_eq!(
        count(&|e| matches!(e, Event::Planned { by_crew: false, .. })),
        1
    );
    assert_eq!(
        count(&|e| matches!(e, Event::Built { by_crew: false, .. })),
        1
    );
    assert!(count(&|e| matches!(e, Event::Delivered { .. })) >= 1);
    let w = runner.state();
    assert!(w.plans.is_empty());
    assert_eq!(w.boat.hull_count(), 16);
    let landed: u32 = runner
        .events()
        .iter()
        .map(|e| {
            if let Event::Landed { wood, .. } = e.event {
                wood
            } else {
                0
            }
        })
        .sum();
    assert_eq!(
        w.stores.wood,
        stores::START.wood - Tool::Hull.cost().wood + landed
    );
}

#[test]
fn the_crew_grow_the_boat_on_a_long_watch_and_never_break_it() {
    let script = Script::parse_inline("wait:60000").unwrap();
    let tuning = Tuning {
        start: "auto".into(),
        ..Tuning::default()
    };
    let run = Run::<World>::new(2, tuning, script);
    let mut runner = run.runner();
    for i in 0..60000 {
        runner.step();
        if i % 600 == 0 {
            runner.state().check_invariants().unwrap();
        }
    }
    let w = runner.state();
    assert!(
        w.boat.hull_count() >= 20,
        "only {} hull cells after 17 minutes",
        w.boat.hull_count()
    );
    assert!(
        w.boat.count(Room::Bed) >= 1 && w.boat.count(Room::Crate) >= 2,
        "rooms: {:?}",
        w.boat.cells.iter().map(|c| c.room).collect::<Vec<_>>()
    );
    let outside = w
        .boat
        .hull()
        .filter(|c| !w.river.in_water(w.boat.cell_rect(c.col, c.row).center()))
        .count();
    assert_eq!(outside, 0);
}

#[test]
fn a_bare_cell_comes_away_unless_it_holds_up_a_floor_or_splits_the_boat() {
    let (mut b, river) = setup();
    let mut s = PLENTY;
    let caps = PLENTY;
    // Starter hull: cols 6..=10, rows 3..=5. A cell off the end comes away.
    build::build(&mut b, &mut s, Tool::Hull, 0, 11, 4);
    let cells = b.cells.len();
    assert!(build::clear(&mut b, &mut s, &caps, 0, 11, 4).is_ok());
    assert_eq!(b.cells.len(), cells - 1);
    // A strip one cell wide: taking its middle splits it.
    build::build(&mut b, &mut s, Tool::Hull, 0, 11, 4);
    build::build(&mut b, &mut s, Tool::Hull, 0, 12, 4);
    assert_eq!(
        build::clear(&mut b, &mut s, &caps, 0, 11, 4),
        Err(Refusal::Splits)
    );
    // A cell under a floor stays; so do the only stairs.
    build::build(&mut b, &mut s, Tool::Room(Room::Stairs), 0, 8, 4);
    build::build(&mut b, &mut s, Tool::Hull, 1, 8, 4);
    build::build(&mut b, &mut s, Tool::Hull, 1, 9, 4);
    assert_eq!(
        build::clear(&mut b, &mut s, &caps, 0, 9, 4),
        Err(Refusal::Holds)
    );
    assert_eq!(
        build::clear(&mut b, &mut s, &caps, 0, 8, 4),
        Err(Refusal::OnlyStairs)
    );
    // Nothing on the floor above is left over thin air.
    assert!(build::clear(&mut b, &mut s, &caps, 1, 9, 4).is_ok());
    for c in b.cells.iter().filter(|c| c.floor > 0) {
        assert!(b.has(c.floor - 1, c.col, c.row), "cell {c:?} over air");
    }
    assert_eq!(
        build::can_build(&b, &river, &s, Tool::Hull, 2, 9, 4),
        Err(Refusal::NothingBelow)
    );
}
