//! Rooms that work together: what makes a pair, what each does, how the game
//! shows them, and that the log tells of each kind once.
use engine::prelude::*;
use house_boat::boat::{Boat, Room};
use house_boat::build::{self, Tool};
use house_boat::pairs::{self, Pair};
use house_boat::{BookPage, Event, Tuning, World, cooking, crew};

/// A bare deck of 16 by 7 cells.
fn deck() -> Boat {
    let mut b = Boat::starter(Vec2::ZERO);
    b.cells.clear();
    for col in 1..17 {
        for row in 1..8 {
            b.cells
                .push(house_boat::boat::BoatCell::new(0, col, row, Room::Deck));
        }
    }
    b
}

fn world(start: &str) -> World {
    let mut t = Tuning::default();
    t.day.weather = "clear".into();
    t.start = start.into();
    World::new(1, t)
}

#[test]
fn each_pair_needs_its_two_pieces_touching_on_one_floor() {
    for (p, a, t) in [
        (Pair::Galley, Room::Stove, Room::Table),
        (Pair::Larder, Room::Stove, Room::Pantry),
        (Pair::Garden, Room::Planter, Room::Barrel),
        (Pair::Livewell, Room::Fishing, Room::Barrel),
        (Pair::Workshop, Room::Workbench, Room::Woodpile),
        (Pair::CommonRoom, Room::Table, Room::Lantern),
        (Pair::GuestRoom, Room::Bunk, Room::Lantern),
        (Pair::Crosstrees, Room::Sail, Room::Lookout),
    ] {
        let mut b = deck();
        b.set_room(0, 5, 4, a);
        assert_eq!(pairs::count(&b, p), 0, "{p:?} with nothing by it");
        b.set_room(0, 7, 4, t);
        assert_eq!(pairs::count(&b, p), 0, "{p:?} a cell apart");
        b.set_room(0, 6, 5, t);
        assert_eq!(pairs::count(&b, p), 1, "{p:?} at a corner");
        assert_eq!(pairs::partner(&b, p, (0, 5, 4)), Some((0, 6, 5)));
        assert!(!p.takes().is_empty() && !p.does().is_empty());
    }
}

#[test]
fn a_bed_is_quiet_two_cells_from_the_noise() {
    let mut b = deck();
    b.set_room(0, 5, 4, Room::Bed);
    assert_eq!(pairs::count(&b, Pair::QuietBed), 1);
    b.set_room(0, 8, 4, Room::Workbench);
    assert_eq!(pairs::count(&b, Pair::QuietBed), 1);
    assert_eq!(pairs::would_wake(&b, Room::Stove, (0, 7, 5)).len(), 1);
    b.set_room(0, 7, 5, Room::Stove);
    assert_eq!(pairs::count(&b, Pair::QuietBed), 0);
}

#[test]
fn what_a_piece_would_make_is_what_it_makes() {
    let mut b = deck();
    b.set_room(0, 5, 4, Room::Stove);
    let makes = pairs::would_make(&b, Room::Table, (0, 6, 4));
    assert_eq!(makes, vec![(Pair::Galley, (0, 5, 4))]);
    b.set_room(0, 6, 4, Room::Table);
    // And the other way about, for what the pair is about.
    let makes = pairs::would_make(&b, Room::Stove, (0, 7, 4));
    assert_eq!(makes, vec![(Pair::Galley, (0, 6, 4))]);
    assert!(pairs::would_make(&b, Room::Crate, (0, 7, 4)).is_empty());
}

#[test]
fn a_galley_feeds_two_more_and_a_pantry_quickens_the_cook() {
    let mut w = world("homestead");
    let had = pairs::fed(&w.boat);
    let s = w
        .boat
        .cells
        .iter()
        .find(|c| c.room == Room::Stove)
        .unwrap()
        .spot();
    let free = Boat::neighbours(s.1, s.2)
        .into_iter()
        .find(|&(c, r)| w.boat.cell(s.0, c, r).is_some_and(|x| x.room == Room::Deck))
        .unwrap();
    w.boat.set_room(s.0, free.0, free.1, Room::Table);
    assert!(pairs::fed(&w.boat) >= had + 2);
    let m = &w.crew[0];
    assert!(cooking::takes(m, true) < cooking::takes(m, false));
}

#[test]
fn a_planter_by_a_barrel_is_ripe_sooner() {
    let mut w = world("homestead");
    for c in &mut w.boat.cells {
        if c.room == Room::Barrel || c.room == Room::Planter {
            c.room = Room::Deck;
        }
    }
    let row = 4;
    w.boat.set_room(0, 6, row, Room::Barrel);
    w.boat.set_room(0, 5, row, Room::Planter);
    w.boat.set_room(0, 9, row, Room::Planter);
    let mut events = Vec::new();
    w.crew.clear();
    for _ in 0..1_500 {
        w.step(&Input::NONE, &mut events);
    }
    let fill = |c| w.boat.cell(0, c, row).unwrap().fill;
    assert!(fill(5) > fill(9), "{} against {}", fill(5), fill(9));
}

#[test]
fn a_quiet_bed_rests_whoever_has_it_sooner() {
    let rested = |noise: bool| {
        let mut w = world("voyage");
        w.boat = {
            let mut b = deck();
            b.pos = w.boat.pos;
            b.set_room(0, 5, 4, Room::Bed);
            if noise {
                b.set_room(0, 6, 5, Room::Workbench);
            }
            b
        };
        w.stores.food = 0;
        w.crew[0].job = crew::Job::Sleep;
        w.crew[0].target = (0, 5, 4);
        w.crew[0].at = vec2(5.5, 4.5);
        w.crew[0].floor = 0;
        w.crew[0].path.clear();
        w.crew[0].rest = 0.1;
        let mut events = Vec::new();
        for _ in 0..600 {
            w.step(&Input::NONE, &mut events);
        }
        w.crew[0].rest
    };
    assert!(rested(false) > rested(true));
}

#[test]
fn a_sail_by_a_lookout_pulls_harder() {
    let mut b = deck();
    b.set_room(0, 5, 4, Room::Sail);
    let one = b.sails();
    b.set_room(0, 6, 4, Room::Lookout);
    assert!(b.sails() > one);
}

#[test]
fn the_log_tells_of_each_kind_once_and_not_of_what_was_there() {
    let mut w = world("homestead");
    let mut events = Vec::new();
    for _ in 0..60 {
        w.step(&Input::NONE, &mut events);
    }
    assert!(!events.iter().any(|e| matches!(e, Event::Paired { .. })));
    w.boat.set_room(0, 6, 3, Room::Table);
    w.boat.set_room(0, 6, 4, Room::Lantern);
    let mut told = 0;
    for _ in 0..300 {
        w.step(&Input::NONE, &mut events);
        told += w
            .log
            .iter()
            .filter(|l| l.tick == w.tick && l.text.contains("makes a common room"))
            .count();
    }
    assert_eq!(told, 1);
    let paired = events
        .iter()
        .filter(|e| matches!(e, Event::Paired { .. }))
        .count();
    assert_eq!(paired, 1);
}

#[test]
fn build_mode_draws_the_links_and_says_what_a_piece_would_make() {
    let mut w = world("homestead");
    w.stores.wood = 40;
    w.stores.cloth = 10;
    w.build.open = true;
    w.build.floor = 0;
    w.build.tool = build::BAR
        .iter()
        .position(|&t| t == Tool::Room(Room::Table))
        .unwrap();
    let s = w
        .boat
        .cells
        .iter()
        .find(|c| {
            c.floor == 0
                && c.room == Room::Deck
                && pairs::would_make(&w.boat, Room::Table, c.spot())
                    .iter()
                    .any(|m| m.0 == Pair::Galley)
        })
        .expect("a place by a stove")
        .spot();
    w.build.cursor = (s.1, s.2);
    let mut d = DrawList::default();
    w.draw(&mut d);
    assert!(d.tagged("pair_link").next().is_some());
    let text: Vec<String> = d
        .tagged("hud")
        .filter_map(|c| match &c.op {
            Op::Text { text, .. } => Some(text.to_string()),
            _ => None,
        })
        .collect();
    let all = text.join(" ");
    assert!(all.contains("a galley"), "{all}");
}

#[test]
fn the_boats_page_fits_and_lists_them_all() {
    let mut w = world("homestead");
    w.journal = true;
    w.page = BookPage::Boat;
    let p = house_boat::pairs_draw::panel();
    assert!(p.y >= 0.0 && p.bottom() <= 360.0, "{p:?}");
    let mut d = DrawList::default();
    w.draw(&mut d);
    assert_eq!(d.tagged("pairs_count").count(), Pair::ALL.len());
    assert_eq!(d.tagged("pairs_row").count(), 2 * Pair::ALL.len());
}

#[test]
fn the_best_place_for_a_table_is_by_the_stove() {
    let w = world("homestead");
    let (f, c, r) =
        build::best_spot(&w.boat, &w.river, Tool::Room(Room::Table)).expect("somewhere");
    assert!(!pairs::would_make(&w.boat, Room::Table, (f, c, r)).is_empty());
}
