//! The game played with the mouse alone: a click on something afloat throws a
//! hook at it, the BUILD button opens build mode, a click on the bar picks a
//! piece, a click on the deck builds it there, and the button closes it again.

use engine::prelude::*;
use house_boat::boat::Room;
use house_boat::build::{self, Tool};
use house_boat::{Event, Tuning, World};

fn click(w: &mut World, at: Vec2, events: &mut Vec<Event>) {
    let p = Some((at.x as i32, at.y as i32));
    w.step(
        &Input {
            pointer: p,
            ..Input::default()
        },
        events,
    );
    w.step(
        &Input {
            pointer: p,
            mouse_left: true,
            ..Input::default()
        },
        events,
    );
    w.step(
        &Input {
            pointer: p,
            ..Input::default()
        },
        events,
    );
}

#[test]
fn hook_and_build_with_the_mouse() {
    let tuning = Tuning {
        start: "homestead".into(),
        ..Tuning::default()
    };
    let mut w = World::new(2, tuning);
    let mut events = Vec::new();
    for _ in 0..30 {
        w.step(&Input::default(), &mut events);
    }
    // A hook at the nearest thing afloat that is on the screen.
    let target = w
        .flotsam
        .items
        .iter()
        .filter(|i| !i.hooked)
        .map(|i| i.pos - w.camera)
        .filter(|p| p.x > 10.0 && p.x < 600.0 && p.y > 40.0 && p.y < 300.0)
        .min_by(|a, b| a.x.total_cmp(&b.x));
    let p = target.expect("nothing afloat on the screen");
    events.clear();
    click(&mut w, p, &mut events);
    assert!(
        events.iter().any(|e| matches!(e, Event::Hooked { .. })),
        "a click on flotsam threw no hook"
    );
    // Open build mode with the button.
    let button = build::button_rect().center();
    click(&mut w, button, &mut events);
    assert!(w.build.open, "the BUILD button did not open build mode");
    // Pick the lantern off the bar.
    let lantern = build::BAR
        .iter()
        .position(|t| *t == Tool::Room(Room::Lantern))
        .unwrap();
    click(&mut w, build::slot_rect(lantern).center(), &mut events);
    assert_eq!(w.build.tool, lantern);
    // Plenty to build with, then a click on bare deck.
    w.stores = house_boat::stores::Stores::new(50, 50, 50, 20, 20);
    let deck = w
        .boat
        .cells
        .iter()
        .find(|c| c.floor == 0 && c.room == Room::Deck)
        .map(|c| (c.col, c.row))
        .expect("no bare deck");
    let at = house_boat::boat_draw::cell_center(&w.boat, 0, deck.0, deck.1) - w.camera;
    events.clear();
    click(&mut w, at, &mut events);
    assert!(
        events.iter().any(|e| matches!(e, Event::Built { .. })),
        "a click on the deck built nothing: {events:?}"
    );
    assert_eq!(
        w.boat.cell(0, deck.0, deck.1).map(|c| c.room),
        Some(Room::Lantern)
    );
    // And the button closes it.
    click(&mut w, button, &mut events);
    assert!(!w.build.open, "the BUILD button did not close build mode");
}
