//! Sleeping the night through: at night, at anchor, {sleep} or its button
//! moves the clock on to dawn with the boat held where it was.

use engine::prelude::*;
use house_boat::{Event, SLEEP, Tuning, World};

fn go(w: &mut World, steps: u32, events: &mut Vec<Event>) {
    for _ in 0..steps {
        w.step(&Input::default(), events);
    }
}

fn tap(w: &mut World, input: Input, events: &mut Vec<Event>) {
    w.step(&input, events);
    w.step(&Input::default(), events);
}

fn press_b(w: &mut World, events: &mut Vec<Event>) {
    tap(
        w,
        Input {
            b: true,
            ..Input::default()
        },
        events,
    );
}

/// A boat clear of the bank at `hour` of day 1.
fn at_hour(hour: f32) -> (World, Vec<Event>) {
    let mut tuning = Tuning::default();
    tuning.shore.auto = false;
    tuning.day.start_hour = hour;
    let mut w = World::new(4, tuning);
    let mut events = Vec::new();
    go(&mut w, 10, &mut events);
    while house_boat::moor::spot(&w).is_some() {
        w.step(&Input::default(), &mut events);
    }
    events.clear();
    (w, events)
}

#[test]
fn at_anchor_by_night_sleep_wakes_at_dawn_where_the_boat_was() {
    let (mut w, mut events) = at_hour(21.0);
    assert!(w.night());
    // Not at anchor: nothing.
    assert!(!w.can_sleep());
    let day = w.clock().0;
    tap(&mut w, Input::default().holding(SLEEP), &mut events);
    assert_eq!(w.clock().0, day, "slept without the anchor down");
    press_b(&mut w, &mut events);
    assert!(w.anchor.down);
    assert!(w.can_sleep());
    for m in &mut w.crew {
        m.rest = 0.3;
    }
    let x = w.boat.center().x;
    let tick = w.tick;
    tap(&mut w, Input::default().holding(SLEEP), &mut events);
    let (d, hour) = w.clock();
    assert_eq!(d, day + 1);
    assert!((6.0..6.2).contains(&hour), "woke at {hour}");
    assert!(!w.night());
    assert!(w.tick > tick + 1000, "the clock did not move on");
    assert!(w.anchor.down, "the anchor came up in the night");
    assert!((w.boat.center().x - x).abs() < 1.0, "the boat drifted");
    assert!(w.crew.iter().all(|m| m.rest > 0.9), "the crew woke tired");
    assert!(events.contains(&Event::Slept));
    assert!(events.iter().any(|e| matches!(e, Event::Dawn { .. })));
    // The dark lifts, and then the day goes on.
    assert!(w.woke > 0);
    go(&mut w, house_boat::WAKE_STEPS, &mut events);
    assert_eq!(w.woke, 0);
    assert!(!w.can_sleep(), "it is day");
    w.check_invariants().unwrap();
}

#[test]
fn by_day_there_is_no_sleeping_through() {
    let (mut w, mut events) = at_hour(12.0);
    press_b(&mut w, &mut events);
    assert!(w.anchor.down);
    assert!(!w.can_sleep());
    let tick = w.tick;
    tap(&mut w, Input::default().holding(SLEEP), &mut events);
    assert_eq!(w.tick, tick + 2);
    assert!(!events.contains(&Event::Slept));
}

#[test]
fn the_sleep_button_shows_only_when_it_can_be_used_and_a_click_sleeps() {
    let (mut w, mut events) = at_hour(22.0);
    let mut d = DrawList::default();
    w.draw(&mut d);
    assert_eq!(d.tagged("sleep_button").count(), 0);
    press_b(&mut w, &mut events);
    let mut d = DrawList::default();
    w.draw(&mut d);
    assert!(d.tagged("sleep_button").count() > 0, "no SLEEP button");
    let c = house_boat::sleep_rect().center();
    let at = Some((c.x as i32, c.y as i32));
    w.step(
        &Input {
            pointer: at,
            ..Input::default()
        },
        &mut events,
    );
    tap(
        &mut w,
        Input {
            mouse_left: true,
            pointer: at,
            ..Input::default()
        },
        &mut events,
    );
    assert!(events.contains(&Event::Slept));
    assert!(!w.night());
}
