//! The seasons: they turn every few days, summer first, and winter brings snow
//! in place of rain and bare trees.

use engine::prelude::*;
use house_boat::weather::Season;
use house_boat::{Tuning, World};

#[test]
fn the_seasons_turn_in_order() {
    let order: Vec<Season> = (1..=17).map(|d| Season::of_day(d, 4)).collect();
    assert_eq!(order[0], Season::Summer);
    assert_eq!(order[3], Season::Summer);
    assert_eq!(order[4], Season::Autumn);
    assert_eq!(order[8], Season::Winter);
    assert_eq!(order[12], Season::Spring);
    assert_eq!(order[16], Season::Summer);
}

#[test]
fn winter_snows_where_summer_rains() {
    let mut t = Tuning::default();
    t.day.weather = "rain".into();
    t.day.season_days = 1;
    let mut w = World::new(1, t);
    let mut events = Vec::new();
    w.step(&Input::default(), &mut events);
    assert_eq!(w.season(), Season::Summer);
    let mut d = DrawList::default();
    w.draw(&mut d);
    assert!(d.tagged("rain").next().is_some());
    assert!(d.tagged("snow").next().is_none());
    // Two days on: winter.
    let steps = 2 * w.tuning.day.length;
    for _ in 0..steps {
        w.step(&Input::default(), &mut events);
        events.clear();
    }
    assert_eq!(w.season(), Season::Winter);
    let mut d = DrawList::default();
    w.draw(&mut d);
    assert!(d.tagged("snow").next().is_some());
    assert!(d.tagged("rain").next().is_none());
}
