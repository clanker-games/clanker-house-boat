//! Right speeds the world up to 2, 4 and 8 steps a frame and left slows it
//! down again, outside build mode; building goes at the plain pace, and the
//! keys leave watching be.
use engine::prelude::*;
use house_boat::{MAX_SPEED, Tuning, World};

fn tap(w: &mut World, input: Input) {
    let mut events = Vec::new();
    w.step(&input, &mut events);
    w.step(&Input::default(), &mut events);
}

fn right() -> Input {
    Input {
        right: true,
        ..Input::default()
    }
}

fn left() -> Input {
    Input {
        left: true,
        ..Input::default()
    }
}

#[test]
fn right_speeds_up_and_left_slows_down() {
    let mut w = World::new(1, Tuning::default());
    let mut events = Vec::new();
    assert_eq!(w.speed, 1);
    let t = w.tick;
    w.step(&Input::default(), &mut events);
    assert_eq!(w.tick, t + 1);
    tap(&mut w, right());
    assert_eq!(w.speed, 2);
    tap(&mut w, right());
    assert_eq!(w.speed, 4);
    let t = w.tick;
    w.step(&Input::default(), &mut events);
    assert_eq!(w.tick, t + 4, "four steps a frame");
    let mut d = DrawList::default();
    w.draw(&mut d);
    assert!(
        d.tagged("speed")
            .any(|c| matches!(&c.op, Op::Text { text, .. } if text.contains("X4")))
    );
    for _ in 0..5 {
        tap(&mut w, right());
    }
    assert_eq!(w.speed, MAX_SPEED);
    for _ in 0..5 {
        tap(&mut w, left());
    }
    assert_eq!(w.speed, 1);
    let mut d = DrawList::default();
    w.draw(&mut d);
    assert_eq!(d.tagged("speed").count(), 0, "no mark at the plain pace");
}

#[test]
fn building_goes_at_the_plain_pace() {
    let mut w = World::new(2, Tuning::default());
    tap(&mut w, right());
    tap(&mut w, right());
    assert_eq!(w.speed, 4);
    tap(
        &mut w,
        Input {
            start: true,
            ..Input::default()
        },
    );
    assert!(w.build.open);
    let t = w.tick;
    let mut events = Vec::new();
    w.step(&Input::default(), &mut events);
    assert_eq!(w.tick, t + 1);
    tap(&mut w, right());
    assert_eq!(w.speed, 4, "right moves the build cursor instead");
}

#[test]
fn the_pace_keys_leave_watching_be() {
    let mut w = World::new(3, Tuning::default());
    let mut events = Vec::new();
    for _ in 0..2000 {
        w.step(&Input::default(), &mut events);
    }
    let idle = w.idle;
    tap(&mut w, right());
    assert!(w.idle > idle, "still idle after speeding up");
}

#[test]
fn a_sped_up_voyage_stays_sound() {
    let mut w = World::new(4, Tuning::default());
    for _ in 0..3 {
        tap(&mut w, right());
    }
    let mut events = Vec::new();
    for _ in 0..3000 {
        w.step(&Input::default(), &mut events);
    }
    assert!(w.tick >= 24000);
    assert!(w.mile() > 3.0, "mile {}", w.mile());
    assert!(!w.crew.is_empty());
}
