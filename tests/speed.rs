//! The river has one pace: the world takes one step a frame, whatever is
//! pressed, and there is no fast-forward mark on the screen. Left and right
//! outside build mode and the book do nothing, and leave watching be.
use engine::prelude::*;
use house_boat::{Tuning, World};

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
fn right_and_left_never_speed_the_river_up() {
    let mut w = World::new(1, Tuning::default());
    let mut events = Vec::new();
    for _ in 0..8 {
        tap(&mut w, right());
    }
    let t = w.tick;
    w.step(&Input::default(), &mut events);
    assert_eq!(w.tick, t + 1, "one step a frame");
    for _ in 0..8 {
        tap(&mut w, left());
    }
    let t = w.tick;
    w.step(&right(), &mut events);
    assert_eq!(w.tick, t + 1, "one step a frame");
    let mut d = DrawList::default();
    w.draw(&mut d);
    assert_eq!(d.tagged("speed").count(), 0, "no pace mark");
    assert!(
        !d.commands()
            .iter()
            .any(|c| matches!(&c.op, Op::Text { text, .. } if text.starts_with(">>"))),
        "no fast-forward mark"
    );
}

#[test]
fn right_and_left_leave_watching_be() {
    let mut w = World::new(3, Tuning::default());
    let mut events = Vec::new();
    for _ in 0..2000 {
        w.step(&Input::default(), &mut events);
    }
    let idle = w.idle;
    tap(&mut w, right());
    assert!(w.idle > idle, "still idle after a press of right");
}
