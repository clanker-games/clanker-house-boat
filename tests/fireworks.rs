//! Fireworks go up over the lantern festival after dark, and never by day.
use engine::prelude::*;
use house_boat::{Tuning, World};

fn fireworks_seen(start_hour: f32) -> usize {
    let mut t = Tuning {
        start: "near9".into(),
        ..Tuning::default()
    };
    t.day.start_hour = start_hour;
    t.day.weather = "clear".into();
    let mut w = World::new(5, t);
    let mut events = Vec::new();
    let mut seen = 0;
    for i in 0..1200 {
        w.step(&Input::NONE, &mut events);
        if i % 20 == 0 {
            let mut d = DrawList::default();
            w.draw(&mut d);
            seen += d.tagged("firework").count();
        }
    }
    seen
}

#[test]
fn fireworks_over_the_lantern_festival_at_night_only() {
    assert!(
        fireworks_seen(22.0) > 20,
        "no fireworks at the festival at night"
    );
    assert_eq!(fireworks_seen(12.0), 0, "fireworks at the festival by day");
}
