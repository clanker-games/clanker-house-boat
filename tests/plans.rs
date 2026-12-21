//! Building bit by bit: a piece placed in build mode is only marked out, as
//! an outline that holds its goods back; once build mode shuts, the crew
//! carry the goods from the crates to it and put it up. REMOVE on an outline
//! lets it go and gives back what was carried.

use engine::prelude::*;
use house_boat::boat::Room;
use house_boat::build::{BAR, Refusal, Tool};
use house_boat::crew::Job;
use house_boat::stores::Stores;
use house_boat::{Event, Tuning, World};

/// A homestead boat with build mode open and the crew's own building off.
fn homestead() -> (World, Vec<Event>) {
    let mut tuning = Tuning {
        start: "homestead".into(),
        ..Tuning::default()
    };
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
    // A piece the goods not spoken for cannot pay for yet goes in line for
    // them, drawn fainter, and the crew fetch what it lacks.
    w.stores = Stores::new(1, 1, 1, 10, 10);
    events.clear();
    let other = decks(&w)[1];
    mark(&mut w, Tool::Room(Room::Lantern), other, &mut events);
    assert!(
        !events.iter().any(|e| matches!(e, Event::Refused { .. })),
        "{events:?}"
    );
    assert_eq!(w.plans.len(), 2);
    let keep = house_boat::plans::keep(&w.tuning.build);
    let waiting = house_boat::plans::waiting(&w.plans, &w.stores, &keep);
    assert_eq!(waiting, vec![w.plans[0].id, w.plans[1].id]);
}

#[test]
fn the_line_of_pieces_marked_out_has_an_end() {
    let (mut w, mut events) = homestead();
    w.stores = Stores::new(0, 0, 0, 10, 10);
    let mut n = 0;
    'out: for col in 0..house_boat::boat::GRID_W {
        for row in 0..house_boat::boat::GRID_H {
            if w.plans.len() >= house_boat::plans::MOST {
                break 'out;
            }
            mark(&mut w, Tool::Hull, (col, row), &mut events);
            n += 1;
        }
    }
    assert_eq!(w.plans.len(), house_boat::plans::MOST, "after {n} tries");
    events.clear();
    let spot = (0..house_boat::boat::GRID_W)
        .flat_map(|c| (0..house_boat::boat::GRID_H).map(move |r| (c, r)))
        .find(|&(c, r)| {
            house_boat::plans::place_ok(&w.boat, &w.river, &w.plans, Tool::Hull, (0, c, r)).is_ok()
        })
        .expect("room for one more on the plan");
    mark(&mut w, Tool::Hull, spot, &mut events);
    assert!(events.contains(&Event::Refused {
        reason: Refusal::Queue
    }));
    assert_eq!(w.plans.len(), house_boat::plans::MOST);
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
fn left_to_themselves_the_crew_mark_out_nothing_and_the_boat_stays_as_it_is() {
    // Growing the boat is the player's: the crew live on it, gather, fish
    // and trade, but put up only what the player marked out.
    let tuning = Tuning {
        start: "auto".into(),
        ..Tuning::default()
    };
    let mut w = World::new(3, tuning);
    let cells = w.boat.cells.clone();
    let mut events = Vec::new();
    for _ in 0..40_000 {
        w.step(&Input::default(), &mut events);
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, Event::Planned { .. } | Event::Built { .. })),
            "the crew built of their own accord"
        );
        events.clear();
    }
    assert!(w.plans.is_empty());
    assert_eq!(
        w.boat
            .cells
            .iter()
            .map(|c| (c.floor, c.col, c.row, c.room))
            .collect::<Vec<_>>(),
        cells
            .iter()
            .map(|c| (c.floor, c.col, c.row, c.room))
            .collect::<Vec<_>>(),
    );
    w.check_invariants().unwrap();
}

#[test]
fn a_line_of_pieces_short_of_wood_is_built_out_as_the_crew_bring_it_in() {
    let (mut w, mut events) = homestead();
    w.tuning.shore.auto = true;
    // Only the wood kept for leaks, and six pieces that want 21 more.
    w.stores = Stores::new(4, 10, 10, 20, 16);
    let spots = decks(&w);
    for &cell in spots.iter().take(3) {
        mark(&mut w, Tool::Room(Room::Lantern), cell, &mut events);
    }
    let hulls: Vec<(i32, i32)> = (0..house_boat::boat::GRID_W)
        .flat_map(|c| (0..house_boat::boat::GRID_H).map(move |r| (c, r)))
        .filter(|&(c, r)| {
            house_boat::plans::place_ok(&w.boat, &w.river, &w.plans, Tool::Hull, (0, c, r)).is_ok()
        })
        .take(3)
        .collect();
    for cell in hulls {
        mark(&mut w, Tool::Hull, cell, &mut events);
    }
    assert_eq!(w.plans.len(), 6);
    shut(&mut w, &mut events);
    // Left alone: the helm goes for wood at the bank, the crew carry it in.
    let mut steps = 0;
    for _ in 0..60_000 {
        w.step(&Input::default(), &mut events);
        events.clear();
        steps += 1;
        if w.plans.is_empty() {
            break;
        }
    }
    assert!(w.plans.is_empty(), "{} pieces still waiting", w.plans.len());
    assert!(steps > 600, "built at once in {steps} steps");
    w.check_invariants().unwrap();
}

#[test]
fn stairs_then_the_floor_over_them_go_up_in_turn() {
    // A new voyage's boat, with nothing above the deck.
    let mut tuning = Tuning::default();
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

#[test]
fn the_crew_carry_no_wood_to_a_piece_below_what_is_kept_for_leaks() {
    let (mut w, mut events) = homestead();
    w.stores = Stores::new(6, 10, 10, 20, 16);
    let at = decks(&w)[0];
    // A bed wants 3 wood; 2 can go to it, and 4 stay for leaks.
    mark(&mut w, Tool::Room(Room::Bed), at, &mut events);
    shut(&mut w, &mut events);
    for _ in 0..4000 {
        // Nothing comes aboard off the river meanwhile.
        w.flotsam.items.clear();
        w.step(&Input::default(), &mut events);
    }
    assert_eq!(w.plans.len(), 1, "the bed went up with the leak wood");
    assert_eq!(w.plans[0].brought.wood, 2);
    assert_eq!(w.stores.wood, 4);
}

#[test]
fn the_crew_walk_right_up_to_a_piece_to_build_it() {
    let (mut w, mut events) = homestead();
    w.stores = Stores::new(20, 20, 20, 10, 10);
    // Hull off the edge of the deck, with open deck beside it.
    let deck = decks(&w);
    let spot = (0..house_boat::boat::GRID_W)
        .flat_map(|c| (0..house_boat::boat::GRID_H).map(move |r| (c, r)))
        .find(|&(c, r)| {
            house_boat::plans::place_ok(&w.boat, &w.river, &w.plans, Tool::Hull, (0, c, r)).is_ok()
                && deck
                    .iter()
                    .any(|&(dc, dr)| (dc - c).abs() <= 1 && (dr - r).abs() <= 1)
        })
        .expect("room for hull beside the deck");
    mark(&mut w, Tool::Hull, spot, &mut events);
    let id = w.plans[0].id;
    shut(&mut w, &mut events);
    let mut worked = 0;
    for _ in 0..6000 {
        w.step(&Input::default(), &mut events);
        for m in &w.crew {
            let at_work = (m.job == Job::Build
                || (m.job == Job::Haul && m.carry != Stores::default()))
                && m.site == id
                && m.path.is_empty();
            if at_work {
                let (f, c, r) = m.cell();
                assert_eq!(f, 0);
                assert!(
                    (c - spot.0).abs() <= 1 && (r - spot.1).abs() <= 1,
                    "{} works on the piece at {spot:?} from ({c}, {r})",
                    m.name()
                );
                worked += 1;
            }
        }
        if w.plans.is_empty() {
            break;
        }
    }
    assert!(worked > 0, "nobody worked on it");
    assert!(w.plans.is_empty(), "the hull never went up");
}

#[test]
fn a_store_of_one_good_holds_a_lot_more_of_it_and_the_crew_fetch_from_it() {
    use house_boat::stores::Good;
    use house_boat::stores::{ONE_GOOD, caps, store_for};
    let (w, _) = homestead();
    let before = caps(&w.boat);
    for g in [Good::Wood, Good::Scrap, Good::Cloth, Good::Food] {
        let mut b = w.boat.clone();
        let at = b
            .cells
            .iter()
            .find(|c| c.floor == 0 && c.room == Room::Deck)
            .map(|c| (c.col, c.row))
            .unwrap();
        b.set_room(0, at.0, at.1, store_for(g));
        let after = caps(&b);
        for h in Good::ALL {
            let more = after.get(h) - before.get(h);
            if h == g {
                assert_eq!(more, ONE_GOOD.get(g), "{}", g.name());
                // A good deal more than a crate gives.
                let mut c = w.boat.clone();
                c.set_room(0, at.0, at.1, Room::Crate);
                assert!(more >= 2 * (caps(&c).get(g) - before.get(g)));
            } else {
                assert_eq!(more, 0, "a {} store held {}", g.name(), h.name());
            }
        }
        assert!(!store_for(g).walkable());
        assert!(store_for(g).stows());
    }
}

#[test]
fn a_woodpile_marked_out_goes_up_and_the_wood_cap_grows() {
    let (mut w, mut events) = homestead();
    w.stores = Stores::new(20, 20, 20, 10, 10);
    let before = house_boat::stores::caps(&w.boat);
    let at = decks(&w)[0];
    mark(&mut w, Tool::Room(Room::Woodpile), at, &mut events);
    assert_eq!(w.plans.len(), 1, "{events:?}");
    shut(&mut w, &mut events);
    for _ in 0..6000 {
        w.step(&Input::default(), &mut events);
        if w.plans.is_empty() {
            break;
        }
    }
    assert!(w.plans.is_empty(), "the woodpile never went up");
    assert_eq!(w.boat.cell(0, at.0, at.1).unwrap().room, Room::Woodpile);
    let after = house_boat::stores::caps(&w.boat);
    assert_eq!(after.wood, before.wood + 60);
    assert_eq!(after.scrap, before.scrap);
    // It was drawn as itself.
    let mut d = DrawList::default();
    w.draw(&mut d);
    assert!(d.tagged("woodpile").count() > 0);
    w.check_invariants().unwrap();
}
