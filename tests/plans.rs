//! Building bit by bit: a piece placed in build mode is only marked out, as
//! an outline that holds its goods back; once build mode shuts, the crew
//! carry the goods from the crates to it and put it up. REMOVE on an outline
//! lets it go and gives back what was carried.

use engine::prelude::*;
use house_boat::boat::Room;
use house_boat::build::{BAR, Refusal, Tool};
use house_boat::stores::Stores;
use house_boat::{Event, Tuning, World};

/// A homestead boat with build mode open and the crew's own building off.
fn homestead() -> (World, Vec<Event>) {
    let mut tuning = Tuning {
        start: "homestead".into(),
        ..Tuning::default()
    };
    tuning.build.auto = false;
    // No stops at the bank either, so the stores tell only of the building.
    tuning.shore.auto = false;
    tuning.day.start_hour = 9.0;
    let mut w = World::new(2, tuning);
    let mut events = Vec::new();
    w.step(&Input::default(), &mut events);
    tap(
        &mut w,
        Input {
            start: true,
            ..Input::default()
        },
        &mut events,
    );
    assert!(w.build.open);
    events.clear();
    (w, events)
}

fn tap(w: &mut World, input: Input, events: &mut Vec<Event>) {
    w.step(&input, events);
    w.step(&Input::default(), events);
}

/// Picks `tool` and presses {a} at `cell` on the deck.
fn mark(w: &mut World, tool: Tool, cell: (i32, i32), events: &mut Vec<Event>) {
    w.build.tool = BAR.iter().position(|&t| t == tool).unwrap();
    w.build.floor = 0;
    w.build.cursor = cell;
    tap(
        w,
        Input {
            a: true,
            ..Input::default()
        },
        events,
    );
}

fn shut(w: &mut World, events: &mut Vec<Event>) {
    tap(
        w,
        Input {
            start: true,
            ..Input::default()
        },
        events,
    );
    assert!(!w.build.open);
}

/// The wood, scrap and cloth that came aboard off the river in `events`.
fn landed(events: &[Event]) -> (u32, u32, u32) {
    events.iter().fold((0, 0, 0), |(w, s, c), e| match e {
        Event::Landed {
            wood, scrap, cloth, ..
        } => (w + wood, s + scrap, c + cloth),
        _ => (w, s, c),
    })
}

fn decks(w: &World) -> Vec<(i32, i32)> {
    w.boat
        .cells
        .iter()
        .filter(|c| c.floor == 0 && c.room == Room::Deck)
        .map(|c| (c.col, c.row))
        .collect()
}

#[test]
fn a_piece_placed_is_an_outline_that_holds_its_goods_back() {
    let (mut w, mut events) = homestead();
    w.stores = Stores::new(20, 20, 20, 10, 10);
    let at = decks(&w)[0];
    mark(&mut w, Tool::Room(Room::Lantern), at, &mut events);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Planned { by_crew: false, .. })),
        "nothing marked out: {events:?}"
    );
    assert!(!events.iter().any(|e| matches!(e, Event::Built { .. })));
    // The deck is still bare, the stores still whole, but the goods spoken for.
    assert_eq!(w.boat.cell(0, at.0, at.1).unwrap().room, Room::Deck);
    assert_eq!(w.stores, Stores::new(20, 20, 20, 10, 10));
    assert_eq!(w.free_stores(), Stores::new(19, 19, 19, 10, 10));
    // The outline is drawn.
    let mut d = DrawList::default();
    w.draw(&mut d);
    assert!(d.tagged("plan_outline").count() > 0, "no outline drawn");
    // A piece the goods not spoken for cannot pay for is refused.
    w.stores = Stores::new(1, 1, 1, 10, 10);
    events.clear();
    let other = decks(&w)[1];
    mark(&mut w, Tool::Room(Room::Lantern), other, &mut events);
    assert!(
        events.iter().any(|e| matches!(
            e,
            Event::Refused {
                reason: Refusal::Short
            }
        )),
        "{events:?}"
    );
    assert_eq!(w.plans.len(), 1);
}

#[test]
fn once_build_mode_shuts_the_crew_carry_the_goods_and_put_it_up() {
    let (mut w, mut events) = homestead();
    w.stores = Stores::new(20, 20, 20, 10, 10);
    let at = decks(&w)[0];
    mark(&mut w, Tool::Room(Room::Bed), at, &mut events);
    // While build mode is open nobody starts on it.
    for _ in 0..600 {
        w.step(&Input::default(), &mut events);
    }
    assert!(
        w.crew.iter().all(|m| m.site == 0),
        "work began in build mode"
    );
    assert_eq!(w.plans[0].brought, Stores::default());
    shut(&mut w, &mut events);
    let mut carried = false;
    let mut seen_at_half = false;
    for _ in 0..6000 {
        w.step(&Input::default(), &mut events);
        carried |= w.crew.iter().any(|m| m.carry != Stores::default());
        if let Some(p) = w.plans.first() {
            seen_at_half |= p.progress() > 0.4 && p.progress() < 0.9;
            // Never more brought than it needs, and never more taken than the
            // stores held.
            assert!(p.owed().wood <= Tool::Room(Room::Bed).cost().wood);
        } else {
            break;
        }
    }
    assert!(carried, "nobody carried anything");
    assert!(seen_at_half, "it went up all at once");
    assert!(w.plans.is_empty(), "the bed never went up");
    assert_eq!(w.boat.cell(0, at.0, at.1).unwrap().room, Room::Bed);
    let count = |f: fn(&Event) -> bool| events.iter().filter(|e| f(e)).count();
    assert!(count(|e| matches!(e, Event::Delivered { .. })) >= 2);
    assert!(count(|e| matches!(e, Event::Hammered { .. })) >= 2);
    assert_eq!(
        count(|e| matches!(e, Event::Built { by_crew: false, .. })),
        1
    );
    // What it cost came out of the stores, and nothing else did.
    let (wood, _, cloth) = landed(&events);
    assert_eq!(w.stores.wood, 20 - 3 + wood);
    assert_eq!(w.stores.cloth, 20 - 3 + cloth);
    assert!(w.log.iter().any(|l| l.text == "The crew finished the bed."));
    w.check_invariants().unwrap();
}

#[test]
fn remove_on_an_outline_lets_it_go_and_gives_back_what_was_carried() {
    let (mut w, mut events) = homestead();
    w.stores = Stores::new(20, 20, 20, 10, 10);
    let at = decks(&w)[0];
    mark(&mut w, Tool::Room(Room::Workbench), at, &mut events);
    shut(&mut w, &mut events);
    // Some goods carried over, then build mode again and REMOVE on it.
    for _ in 0..6000 {
        w.step(&Input::default(), &mut events);
        if w.plans[0].brought.wood >= 2 {
            break;
        }
    }
    assert!(w.plans[0].brought.wood >= 2, "nothing carried over");
    tap(
        &mut w,
        Input {
            start: true,
            ..Input::default()
        },
        &mut events,
    );
    let before = events.len();
    mark(&mut w, Tool::Remove, at, &mut events);
    assert!(
        events[before..]
            .iter()
            .any(|e| matches!(e, Event::Cleared { .. }))
    );
    assert!(w.plans.is_empty());
    assert_eq!(w.boat.cell(0, at.0, at.1).unwrap().room, Room::Deck);
    shut(&mut w, &mut events);
    // Whatever was on its way goes back too.
    for _ in 0..10 {
        w.step(&Input::default(), &mut events);
    }
    let (wood, scrap, _) = landed(&events);
    assert_eq!(w.stores.wood, 20 + wood);
    assert_eq!(w.stores.scrap, 20 + scrap);
    assert!(w.crew.iter().all(|m| m.carry == Stores::default()));
}

#[test]
fn a_piece_boxed_in_by_crates_still_goes_up_with_the_crew_climbing_over() {
    let (mut w, mut events) = homestead();
    w.stores = Stores::new(60, 20, 20, 10, 10);
    // Fill every bare deck cell round one with crates, so no open boards
    // reach it, then mark a lantern out on it.
    let cells = decks(&w);
    let at = cells[cells.len() / 2];
    for c in &mut w.boat.cells {
        if c.floor == 0
            && c.room == Room::Deck
            && (c.col, c.row) != at
            && (c.col - at.0).abs() <= 2
            && (c.row - at.1).abs() <= 2
        {
            c.room = Room::Crate;
        }
    }
    mark(&mut w, Tool::Room(Room::Lantern), at, &mut events);
    assert_eq!(w.plans.len(), 1, "{events:?}");
    shut(&mut w, &mut events);
    for _ in 0..8000 {
        w.step(&Input::default(), &mut events);
        if w.plans.is_empty() {
            break;
        }
    }
    assert!(w.plans.is_empty(), "the boxed-in lantern never went up");
    assert_eq!(w.boat.cell(0, at.0, at.1).unwrap().room, Room::Lantern);
}

#[test]
fn left_to_themselves_the_crew_mark_out_their_own_pieces_and_build_them() {
    let tuning = Tuning {
        start: "auto".into(),
        ..Tuning::default()
    };
    let mut w = World::new(3, tuning);
    let mut events = Vec::new();
    let mut planned = 0;
    let mut built = 0;
    let mut most = 0;
    for _ in 0..40_000 {
        w.step(&Input::default(), &mut events);
        for e in events.drain(..) {
            match e {
                Event::Planned { by_crew: true, .. } => planned += 1,
                Event::Built { by_crew: true, .. } => built += 1,
                _ => {}
            }
        }
        most = most.max(w.plans.len());
    }
    assert!(planned >= 6, "only {planned} pieces marked out");
    assert!(built >= 5, "only {built} pieces put up");
    // A few at a time, not the whole boat marked out at once.
    assert!(most <= 4, "{most} pieces marked out at once");
    w.check_invariants().unwrap();
}

#[test]
fn stairs_then_the_floor_over_them_go_up_in_turn() {
    // A new voyage's boat, with nothing above the deck.
    let mut tuning = Tuning::default();
    tuning.build.auto = false;
    tuning.day.start_hour = 9.0;
    let mut w = World::new(2, tuning);
    let mut events = Vec::new();
    w.step(&Input::default(), &mut events);
    tap(
        &mut w,
        Input {
            start: true,
            ..Input::default()
        },
        &mut events,
    );
    w.stores = Stores::new(30, 20, 20, 10, 10);
    let at = decks(&w)[0];
    mark(&mut w, Tool::Room(Room::Stairs), at, &mut events);
    // Up a floor with {b}: the floor tool is picked for the bare floor, and
    // its place over the stairs is open though the stairs are only marked.
    w.build.tool = 1;
    tap(
        &mut w,
        Input {
            b: true,
            ..Input::default()
        },
        &mut events,
    );
    assert_eq!(w.build.floor, 1);
    assert_eq!(w.build.tool(), Tool::Hull);
    w.build.cursor = at;
    tap(
        &mut w,
        Input {
            a: true,
            ..Input::default()
        },
        &mut events,
    );
    assert_eq!(w.plans.len(), 2, "{:?}", w.build.refused);
    shut(&mut w, &mut events);
    // Most of a day: of an evening only one keeps at the building.
    for _ in 0..16000 {
        w.step(&Input::default(), &mut events);
        if w.plans.is_empty() {
            break;
        }
    }
    assert!(w.plans.is_empty(), "left: {:?}", w.plans);
    assert_eq!(w.boat.cell(0, at.0, at.1).unwrap().room, Room::Stairs);
    assert!(w.boat.has(1, at.0, at.1));
    let built: Vec<_> = events
        .iter()
        .filter_map(|e| match e {
            Event::Built { floor, .. } => Some(*floor),
            _ => None,
        })
        .collect();
    assert_eq!(built, vec![0, 1]);
    w.check_invariants().unwrap();
}
