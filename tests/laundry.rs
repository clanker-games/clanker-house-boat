//! Washing on a line across the odd deck cell: the crew hang it out of a
//! morning and take it in before the evening, and only on fine days.

use engine::prelude::*;
use house_boat::chores::Chore;
use house_boat::{Event, Tuning, World};

/// A run from `start_hour` for `steps`: the most washing seen in a frame, what
/// is out at the end, and the chores done.
fn laundry_seen(start_hour: f32, weather: &str, steps: u32) -> (usize, usize, Vec<Chore>) {
    let mut t = Tuning {
        start: "homestead".into(),
        ..Tuning::default()
    };
    t.day.start_hour = start_hour;
    t.day.weather = weather.into();
    t.shore.auto = false;
    let mut w = World::new(3, t);
    let mut events = Vec::new();
    let (mut most, mut last) = (0, 0);
    for i in 0..=steps {
        w.step(&Input::NONE, &mut events);
        if i % 60 == 0 {
            let mut d = DrawList::default();
            w.draw(&mut d);
            last = d.tagged("laundry").count();
            most = most.max(last);
        }
    }
    let done = events
        .iter()
        .filter_map(|e| match e {
            Event::Chore { chore, .. } => Some(*chore),
            _ => None,
        })
        .collect();
    (most, last, done)
}

#[test]
fn washing_goes_out_on_a_fine_morning_and_comes_in_before_the_evening() {
    // Seven in the morning till six in the evening.
    let (most, last, done) = laundry_seen(7.0, "clear", 6600);
    assert!(most > 0, "no washing on a fine day");
    assert!(done.contains(&Chore::HangOut), "{done:?}");
    assert!(done.contains(&Chore::TakeIn), "{done:?}");
    assert_eq!(last, 0, "washing still out of an evening");
}

#[test]
fn washing_stays_in_at_night_in_rain_and_in_winter() {
    for (hour, weather) in [(21.0, "clear"), (7.0, "rain"), (8.0 * 24.0 + 7.0, "clear")] {
        let (most, _, done) = laundry_seen(hour, weather, 3000);
        assert_eq!(most, 0, "washing out at {hour} in {weather}");
        assert!(!done.contains(&Chore::HangOut), "hung at {hour}");
    }
}
