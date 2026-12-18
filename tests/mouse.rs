//! The game played with the mouse alone: a click on something afloat throws a
//! hook at it, the BUILD button opens build mode, a click on the bar picks a
//! piece, a click on the deck builds it there, and the DONE button closes it.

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
        events.iter().any(|e| matches!(e, Event::Planned { .. })),
        "a click on the deck marked nothing out: {events:?}"
    );
    // Marked out, not yet up.
    assert_eq!(
        w.boat.cell(0, deck.0, deck.1).map(|c| c.room),
        Some(Room::Deck)
    );
    // And the DONE button closes it, and the crew put the lantern up.
    click(&mut w, build::done_rect().center(), &mut events);
    assert!(!w.build.open, "the DONE button did not close build mode");
    for _ in 0..3000 {
        w.step(&Input::default(), &mut events);
        if w.plans.is_empty() {
            break;
        }
    }
    assert_eq!(
        w.boat.cell(0, deck.0, deck.1).map(|c| c.room),
        Some(Room::Lantern)
    );
}

#[test]
fn a_crate_cleared_from_full_stores_tips_the_extra_overboard() {
    let tuning = Tuning {
        start: "homestead".into(),
        ..Tuning::default()
    };
    let mut w = World::new(2, tuning);
    let mut events = Vec::new();
    w.step(&Input::default(), &mut events);
    click(&mut w, build::button_rect().center(), &mut events);
    assert!(w.build.open);
    let caps = house_boat::stores::caps(&w.boat);
    w.stores = caps;
    let crate_at = w
        .boat
        .cells
        .iter()
        .find(|c| c.floor == 0 && c.room == Room::Crate)
        .map(|c| (c.col, c.row))
        .expect("no crate");
    let p = house_boat::boat_draw::cell_center(&w.boat, 0, crate_at.0, crate_at.1) - w.camera;
    let at = Some((p.x as i32, p.y as i32));
    w.step(
        &Input {
            pointer: at,
            ..Input::default()
        },
        &mut events,
    );
    w.step(
        &Input {
            pointer: at,
            mouse_right: true,
            ..Input::default()
        },
        &mut events,
    );
    assert_eq!(
        w.boat.cell(0, crate_at.0, crate_at.1).map(|c| c.room),
        Some(Room::Deck)
    );
    let after = house_boat::stores::caps(&w.boat);
    for g in house_boat::stores::Good::ALL {
        assert!(w.stores.get(g) <= after.get(g), "{} over its cap", g.name());
    }
    w.check_invariants().unwrap();
}

/// Pointing at one of the crew shows a card with their name and their needs;
/// pointing at open water shows none.
#[test]
fn pointing_at_a_crew_member_shows_their_card() {
    let mut w = World::new(1, Tuning::default());
    let mut events = Vec::new();
    for _ in 0..30 {
        w.step(&Input::default(), &mut events);
    }
    let m = w.crew[0].clone();
    let at = m.world(&w.boat) - w.camera;
    let input = Input {
        pointer: Some((at.x.round() as i32, at.y.round() as i32)),
        ..Input::default()
    };
    w.step(&input, &mut events);
    // Where they stand after the step.
    let m = w.crew.iter().find(|c| c.id == m.id).unwrap().clone();
    let at = m.world(&w.boat) - w.camera;
    let input = Input {
        pointer: Some((at.x.round() as i32, at.y.round() as i32)),
        ..Input::default()
    };
    w.step(&input, &mut events);
    let mut d = DrawList::default();
    w.draw(&mut d);
    assert!(d.tagged("crew_card").count() > 0, "no card");
    let name = m.name().to_uppercase();
    assert!(
        d.tagged("crew_card")
            .any(|c| matches!(&c.op, Op::Text { text, .. } if text.starts_with(&name))),
        "the card does not name {name}"
    );
    // A crew member from the start joined on day 1, today.
    assert!(
        d.tagged("crew_card")
            .any(|c| matches!(&c.op, Op::Text { text, .. } if text == "JOINED TODAY")),
        "the card does not say when they came aboard"
    );
    // Once wed, the card says to whom.
    w.wedding = Some(house_boat::wedding::Wedding {
        names: ("Someone".into(), m.name().to_string()),
        day: 2,
        tick: 0,
    });
    let mut d = DrawList::default();
    w.draw(&mut d);
    assert!(
        d.tagged("crew_card")
            .any(|c| matches!(&c.op, Op::Text { text, .. } if text == "WED TO SOMEONE")),
        "the card does not say who they wed"
    );
    let input = Input {
        pointer: Some((2, 200)),
        ..Input::default()
    };
    w.step(&input, &mut events);
    let mut d = DrawList::default();
    w.draw(&mut d);
    assert_eq!(d.tagged("crew_card").count(), 0);
}

/// Pointing at something afloat within reach of a hook names it over it.
#[test]
fn pointing_at_something_afloat_names_it() {
    let tuning = Tuning {
        start: "homestead".into(),
        ..Tuning::default()
    };
    let mut w = World::new(2, tuning);
    let mut events = Vec::new();
    for _ in 0..30 {
        w.step(&Input::default(), &mut events);
    }
    let from = w.boat.center();
    let reach = w.reach();
    let item = *w
        .flotsam
        .items
        .iter()
        .find(|i| !i.hooked && (i.pos - from).length() < reach * 0.8)
        .expect("nothing afloat in reach");
    let p = item.pos - w.camera;
    let input = Input {
        pointer: Some((p.x.round() as i32, p.y.round() as i32)),
        ..Input::default()
    };
    w.step(&input, &mut events);
    let mut d = DrawList::default();
    w.draw(&mut d);
    let name = item.kind.name().to_uppercase();
    assert!(
        d.tagged("hover_name")
            .any(|c| matches!(&c.op, Op::Text { text, .. } if *text == name)),
        "no {name} over the thing pointed at"
    );
}
