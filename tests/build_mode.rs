//! Build mode by hand: every slot of the bar takes a click, the floors have
//! tabs and {b}, {b} held turns the arrows to the bar and the floors, a held
//! arrow walks the cursor, REMOVE clears with {a}, and a piece with no place on
//! the floor shown says why before it is tried.

use engine::prelude::*;
use house_boat::boat::Room;
use house_boat::build::{self, Refusal, Tool};
use house_boat::{Event, Tuning, World};

fn homestead() -> (World, Vec<Event>) {
    let tuning = Tuning {
        start: "homestead".into(),
        ..Tuning::default()
    };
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

fn click(w: &mut World, at: Vec2, events: &mut Vec<Event>) {
    let pointer = Some((at.x as i32, at.y as i32));
    for mouse_left in [false, true, false] {
        w.step(
            &Input {
                pointer,
                mouse_left,
                ..Input::default()
            },
            events,
        );
    }
}

fn b() -> Input {
    Input {
        b: true,
        ..Input::default()
    }
}

fn slot(tool: Tool) -> usize {
    build::BAR.iter().position(|&t| t == tool).unwrap()
}

#[test]
fn a_click_on_any_slot_picks_it_and_the_done_button_shuts_the_mode() {
    let (mut w, mut events) = homestead();
    for i in 0..build::BAR.len() {
        click(&mut w, build::slot_rect(i).center(), &mut events);
        assert!(w.build.open, "a click on slot {i} shut build mode");
        assert_eq!(w.build.tool, i, "a click on slot {i} did not pick it");
    }
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, Event::Built { .. } | Event::Refused { .. })),
        "picking built or refused: {events:?}"
    );
    let mut d = DrawList::default();
    w.draw(&mut d);
    assert!(d.tagged("build_done").next().is_some());
    click(&mut w, build::done_rect().center(), &mut events);
    assert!(!w.build.open, "the DONE button did not shut build mode");
}

#[test]
fn the_tabs_and_b_change_the_floor_shown() {
    let (mut w, mut events) = homestead();
    // The deck, the floor the boat has, and the one still to build.
    assert_eq!(build::floors_shown(&w.boat), 3);
    let mut d = DrawList::default();
    w.draw(&mut d);
    for f in 0..3u8 {
        assert!(
            d.tagged("floor_tab")
                .any(|c| c.tag.is_some_and(|t| t.id == u32::from(f)))
        );
    }
    let cursor = w.build.cursor;
    click(&mut w, build::floor_rect(1).center(), &mut events);
    assert_eq!(w.build.floor, 1);
    click(&mut w, build::floor_rect(2).center(), &mut events);
    assert_eq!(w.build.floor, 2);
    assert_eq!(w.build.cursor, cursor, "a click on a tab moved the cursor");
    // {b} alone goes up a floor, round to the deck.
    tap(&mut w, b(), &mut events);
    assert_eq!(w.build.floor, 0);
    tap(&mut w, b(), &mut events);
    assert_eq!(w.build.floor, 1);
    // {b} held with up and down goes straight there and stops at the ends.
    let b_and = |up: bool, down: bool| Input {
        b: true,
        up,
        down,
        ..Input::default()
    };
    for (up, want) in [(true, 2), (true, 2), (false, 1), (false, 0), (false, 0)] {
        w.step(&b(), &mut events);
        w.step(&b_and(up, !up), &mut events);
        w.step(&b(), &mut events);
        w.step(&Input::default(), &mut events);
        assert_eq!(w.build.floor, want);
    }
    assert_eq!(w.build.cursor, cursor);
    assert_eq!(w.build.tool, 0);
    assert!(events.is_empty(), "{events:?}");
}

#[test]
fn b_held_with_left_and_right_picks_a_piece() {
    let (mut w, mut events) = homestead();
    let cursor = w.build.cursor;
    let b_and = |left: bool| Input {
        b: true,
        left,
        right: !left,
        ..Input::default()
    };
    w.step(&b(), &mut events);
    for want in [1, 2] {
        w.step(&b_and(false), &mut events);
        w.step(&b(), &mut events);
        assert_eq!(w.build.tool, want);
    }
    for want in [1, 0, build::BAR.len() - 1] {
        w.step(&b_and(true), &mut events);
        w.step(&b(), &mut events);
        assert_eq!(w.build.tool, want);
    }
    w.step(&Input::default(), &mut events);
    assert_eq!(w.build.tool(), Tool::Remove);
    assert_eq!(
        w.build.floor, 0,
        "letting {{b}} go after a pick changed floor"
    );
    assert_eq!(w.build.cursor, cursor, "the arrows moved the cursor too");
}

#[test]
fn an_arrow_held_walks_the_cursor() {
    let (mut w, mut events) = homestead();
    let (col, row) = w.build.cursor;
    let right = Input {
        right: true,
        ..Input::default()
    };
    tap(&mut w, right, &mut events);
    assert_eq!(w.build.cursor, (col + 1, row), "a tap is one cell");
    let held = build::REPEAT_AFTER + 2 * build::REPEAT_EVERY;
    for _ in 0..=held {
        w.step(&right, &mut events);
    }
    // The press, then one at the wait's end and one each stretch after it.
    assert_eq!(w.build.cursor, (col + 5, row));
    w.step(&Input::default(), &mut events);
    for _ in 0..build::REPEAT_AFTER - 1 {
        w.step(&right, &mut events);
    }
    assert_eq!(w.build.cursor, (col + 6, row), "the wait starts again");
}

#[test]
fn remove_clears_at_the_cursor_with_a() {
    let (mut w, mut events) = homestead();
    w.build.tool = slot(Tool::Remove);
    let bed = w
        .boat
        .cells
        .iter()
        .find(|c| c.floor == 0 && c.room == Room::Bed)
        .map(|c| (c.col, c.row))
        .unwrap();
    w.build.cursor = bed;
    let before = w.stores;
    assert_eq!(
        build::clear_gives(&w.boat, 0, bed.0, bed.1).map(|s| (s.wood, s.cloth)),
        Some((1, 1))
    );
    let a = Input {
        a: true,
        ..Input::default()
    };
    tap(&mut w, a, &mut events);
    assert!(events.contains(&Event::Cleared {
        floor: 0,
        col: bed.0,
        row: bed.1
    }));
    assert_eq!(
        w.boat.cell(0, bed.0, bed.1).map(|c| c.room),
        Some(Room::Deck)
    );
    assert_eq!(w.stores.wood, before.wood + 1);
    assert_eq!(w.stores.cloth, before.cloth + 1);
    // A cell that holds up the floor above stays, and says so.
    let under = w
        .boat
        .cells
        .iter()
        .find(|c| c.floor == 0 && c.room == Room::Deck && w.boat.has(1, c.col, c.row))
        .map(|c| (c.col, c.row));
    if let Some(under) = under {
        w.build.cursor = under;
        events.clear();
        tap(&mut w, a, &mut events);
        assert!(events.contains(&Event::Refused {
            reason: Refusal::Holds
        }));
    }
    w.check_invariants().unwrap();
}

#[test]
fn a_piece_with_no_place_on_the_floor_says_why() {
    let (mut w, _) = homestead();
    let why =
        |w: &World, room: Room, f: u8| build::floor_reason(&w.boat, &w.river, Tool::Room(room), f);
    assert_eq!(why(&w, Room::Cabin, 0), Some(Refusal::CabinUp));
    assert_eq!(why(&w, Room::Lookout, 0), Some(Refusal::LookoutTop));
    assert_eq!(why(&w, Room::Fishing, 1), Some(Refusal::FishingDeck));
    assert_eq!(why(&w, Room::Stairs, 2), Some(Refusal::NoCell));
    assert_eq!(why(&w, Room::Bed, 0), None);
    assert_eq!(why(&w, Room::Lookout, 1), None);
    // No stairs on floor 1 yet, so floor 2 cannot start.
    assert_eq!(
        build::floor_reason(&w.boat, &w.river, Tool::Hull, 2),
        Some(Refusal::NoStairs)
    );
    assert_eq!(build::floor_reason(&w.boat, &w.river, Tool::Hull, 1), None);
    // The bar dims the cabin on the deck, and not on the floor above.
    let cabin = slot(Tool::Room(Room::Cabin)) as u32;
    let dimmed = |w: &World| {
        let mut d = DrawList::default();
        w.draw(&mut d);
        d.tagged("slot_off")
            .any(|c| c.tag.is_some_and(|t| t.id == cabin))
    };
    assert!(dimmed(&w));
    w.build.floor = 1;
    assert!(!dimmed(&w));
    // The floor still to build shades all there is under it.
    w.build.floor = 2;
    let mut d = DrawList::default();
    w.draw(&mut d);
    assert!(d.tagged("under_shade").next().is_some());
}

#[test]
fn the_hints_name_the_buttons_of_build_mode() {
    let (mut w, _) = homestead();
    let line = |w: &World, device| build::HINTS.line(&build::hints(&w.build), device);
    assert_eq!(
        line(&w, Device::Keyboard),
        "Z build  X floor  X+<> piece  Enter done"
    );
    assert_eq!(
        line(&w, Device::Pad),
        "A build  B floor  B+<> piece  Start done"
    );
    w.build.tool = slot(Tool::Remove);
    assert!(line(&w, Device::Keyboard).starts_with("Z remove"));
    let mut d = DrawList::default();
    w.draw(&mut d);
    assert!(d.tagged("build_hints").next().is_some());
}

#[test]
fn opening_build_mode_shows_a_floor_the_boat_has() {
    let mut w = World::new(3, Tuning::default());
    let mut events = Vec::new();
    w.step(&Input::default(), &mut events);
    // Left on a floor that went since, such as after the crew's own changes.
    w.build.floor = 2;
    tap(
        &mut w,
        Input {
            start: true,
            ..Input::default()
        },
        &mut events,
    );
    assert!(w.build.open);
    assert!(w.build.floor < build::floors_shown(&w.boat));
}

#[test]
fn the_slots_are_wide_enough_for_a_thumb_and_all_on_the_screen() {
    let screen = Rect::new(0.0, 0.0, house_boat::VIEW_W, house_boat::VIEW_H);
    for i in 0..build::BAR.len() {
        let r = build::slot_rect(i);
        assert!(r.w >= 44.0 && r.h >= 20.0, "slot {i} is {r:?}");
        assert!(screen.contains(vec2(r.x, r.y)) && r.right() <= 640.0 && r.bottom() <= 360.0);
        for j in 0..i {
            let o = build::slot_rect(j);
            assert!(
                o.right() <= r.x || r.right() <= o.x || o.bottom() <= r.y || r.bottom() <= o.y,
                "{i} over {j}"
            );
        }
    }
}

/// Where the engine's touch controller takes a finger on a tablet, where it
/// lies over the game's corners: the centre and the reach of the d-pad, A, B,
/// Shift, Start and the menu.
const TOUCH: [(f32, f32, f32); 6] = [
    (72.0, 288.0, 81.0),
    (595.0, 279.0, 38.0),
    (519.4, 315.0, 38.0),
    (559.2, 203.4, 38.0),
    (546.4, 36.0, 25.2),
    (604.0, 36.0, 25.2),
];

#[test]
fn nothing_to_tap_in_build_mode_lies_under_the_touch_controller() {
    let slots = (0..build::BAR.len()).map(build::slot_rect);
    let tabs = (0..3).map(build::floor_rect);
    for r in slots.chain(tabs).chain([build::done_rect()]) {
        for (x, y, reach) in TOUCH {
            let near = vec2(x.clamp(r.x, r.right()), y.clamp(r.y, r.bottom()));
            assert!(
                near.distance(vec2(x, y)) >= reach,
                "{r:?} is under the button at {x}, {y}"
            );
        }
    }
}

#[test]
fn every_line_on_a_piece_fits_over_the_slots() {
    let mut w = World::new(3, Tuning::default());
    let mut events = Vec::new();
    w.step(&Input::default(), &mut events);
    w.build.open = true;
    let header = build::header_rect();
    for floor in 0..build::floors_shown(&w.boat) {
        w.build.floor = floor;
        for tool in 0..build::BAR.len() {
            w.build.tool = tool;
            let mut d = DrawList::default();
            w.draw(&mut d);
            for c in d.tagged("hud") {
                if let Op::Text { pos, text, .. } = &c.op
                    && header.contains(*pos)
                {
                    let end = pos.x + 8.0 * text.chars().count() as f32;
                    assert!(end <= header.right(), "\"{text}\" runs out of the bar");
                }
            }
        }
    }
    for t in build::BAR {
        for f in 0..2 {
            assert!(t.about(f).len() <= 45, "{}", t.about(f));
        }
    }
}

#[test]
fn the_boat_stands_clear_of_the_bar_while_it_is_open() {
    for seed in 1..8 {
        let mut w = World::new(seed, Tuning::default());
        let mut events = Vec::new();
        for _ in 0..600 {
            w.step(&Input::default(), &mut events);
        }
        w.build.open = true;
        for _ in 0..240 {
            w.step(&Input::default(), &mut events);
        }
        assert!(w.build.open);
        // The whole grid, so there is room to add on every side.
        let top = w.boat.cell_rect(0, 0).y - w.camera.y;
        let bottom = (w.boat.cell_rect(0, house_boat::boat::GRID_H - 1)).bottom() - w.camera.y;
        assert!(top >= 24.0, "seed {seed}: the top row at {top}");
        assert!(
            bottom <= build::HINTS.band.y,
            "seed {seed}: the bottom row at {bottom}"
        );
    }
}
