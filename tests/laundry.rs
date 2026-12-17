//! Washing on a line across the odd deck cell, out only on fine days.

use engine::prelude::*;
use house_boat::{Tuning, World};

fn laundry_seen(start_hour: f32, weather: &str) -> usize {
    let mut t = Tuning {
        start: "homestead".into(),
        ..Tuning::default()
    };
    t.day.start_hour = start_hour;
    t.day.weather = weather.into();
    let mut w = World::new(3, t);
    let mut events = Vec::new();
    for _ in 0..60 {
        w.step(&Input::NONE, &mut events);
    }
    let mut d = DrawList::default();
    w.draw(&mut d);
    d.tagged("laundry").count()
}

#[test]
fn washing_hangs_out_on_fine_days_but_not_at_night_in_rain_or_winter() {
    assert!(laundry_seen(11.0, "clear") > 0, "no washing on a fine day");
    assert_eq!(laundry_seen(22.0, "clear"), 0, "washing out at night");
    assert_eq!(laundry_seen(11.0, "rain"), 0, "washing out in the rain");
    assert_eq!(
        laundry_seen(8.0 * 24.0 + 11.0, "clear"),
        0,
        "washing out in winter"
    );
}
