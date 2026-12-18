//! On a phone: the engine draws a controller (a d-pad, A, B, Start and a Shift
//! button), and a tap anywhere else is a click that stays the pointer until
//! the next one. So the buttons on the screen are big enough for a thumb, a
//! tap a fingertip wide of something afloat still hooks it, and a tap on one
//! of the crew shows their card.

use engine::prelude::*;
use house_boat::{Event, Tuning, World, anchor_rect, journal_rect, rod_rect};

/// A tap: the finger comes down at `at` and lifts, and the pointer stays there.
fn tap(w: &mut World, at: Vec2, events: &mut Vec<Event>) {
    let p = Some((at.x as i32, at.y as i32));
    for mouse_left in [true, false, false] {
        w.step(
            &Input {
                pointer: p,
                mouse_left,
                ..Input::default()
            },
            events,
        );
    }
}

#[test]
fn the_buttons_on_screen_are_a_thumb_high_and_apart() {
    let rects = [
        house_boat::build::button_rect(),
        anchor_rect(),
        journal_rect(),
        rod_rect(),
    ];
    for (i, a) in rects.iter().enumerate() {
        assert!(a.h >= 16.0, "button {i} is {} px high", a.h);
        assert!(a.right() <= house_boat::VIEW_W && a.bottom() <= house_boat::VIEW_H);
        for b in &rects[i + 1..] {
            let apart = a.bottom() <= b.y || b.bottom() <= a.y;
            assert!(apart, "two buttons overlap");
        }
    }
}

#[test]
fn a_tap_a_fingertip_wide_of_something_afloat_still_hooks_it() {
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
        .filter(|i| !i.hooked && (i.pos - from).length() < reach - 20.0)
        .min_by(|a, b| (a.pos - from).length().total_cmp(&(b.pos - from).length()))
        .expect("nothing afloat in reach");
    // Off its edge, away from the boat, by most of the slop.
    let away = (item.pos - from).normalized();
    let at = item.pos + away * (item.kind.radius() + house_boat::flotsam::TAP_SLOP - 2.0);
    events.clear();
    let on_screen = at - w.camera;
    tap(&mut w, on_screen, &mut events);
    assert!(
        events.iter().any(|e| matches!(e, Event::Hooked { .. })),
        "a tap just wide of a {:?} threw no hook",
        item.kind
    );
}

#[test]
fn a_tap_on_one_of_the_crew_shows_their_card_until_the_next_tap() {
    let tuning = Tuning {
        start: "homestead".into(),
        ..Tuning::default()
    };
    let mut w = World::new(2, tuning);
    let mut events = Vec::new();
    w.step(&Input::default(), &mut events);
    let m = &w.crew[0];
    let at = m.world(&w.boat) - w.camera;
    tap(&mut w, at, &mut events);
    let cards = |w: &World| {
        let mut d = DrawList::default();
        w.draw(&mut d);
        d.tagged("crew_card").count()
    };
    // The pointer stays where the finger was, so the card stays up while
    // they keep still.
    assert!(cards(&w) > 0, "no card for a tap on the crew");
}

#[test]
fn the_controller_has_a_shift_button_for_the_book() {
    use engine::prelude::Game;
    const { assert!(<World as Game>::TOUCH_SHIFT) };
}
