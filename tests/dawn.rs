//! Each dawn line says how far the river carried the boat the day before.
use engine::prelude::*;
use house_boat::{Tuning, World};

#[test]
fn dawn_says_how_many_miles_came_yesterday() {
    let mut t = Tuning::default();
    t.day.start_hour = 23.5;
    t.day.weather = "clear".into();
    let mut w = World::new(3, t);
    let mut events = Vec::new();
    // Past midnight into day 2, then on through day 2 into day 3.
    let mut lines = Vec::new();
    for _ in 0..(14400 + 600) {
        w.step(&Input::NONE, &mut events);
        events.clear();
    }
    let mut d = DrawList::default();
    w.draw(&mut d);
    for c in d.tagged("log") {
        if let Op::Text { text, .. } = &c.op {
            lines.push(text.clone());
        }
    }
    let all = lines.join(" ");
    assert!(all.contains("Day 3"), "no dawn line for day 3 in: {all}");
    assert!(
        all.contains("miles yesterday"),
        "no miles for yesterday in: {all}"
    );
}
