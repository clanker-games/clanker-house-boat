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

fn tags(w: &World, tag: &str) -> usize {
    let mut d = DrawList::default();
    w.draw(&mut d);
    d.tagged(tag).count()
}

#[test]
fn the_crew_build_a_snowman_when_winter_comes_and_it_melts_in_spring() {
    let mut t = Tuning {
        start: "homestead".into(),
        ..Tuning::default()
    };
    t.day.weather = "clear".into();
    // Day 8, an hour before midnight: the last of autumn.
    t.day.start_hour = 7.0 * 24.0 + 23.0;
    let mut w = World::new(3, t);
    let mut events = Vec::new();
    assert_eq!(w.season(), Season::Autumn);
    assert_eq!(tags(&w, "snowman"), 0);
    for _ in 0..1200 {
        w.step(&Input::default(), &mut events);
    }
    assert_eq!(w.season(), Season::Winter);
    assert!(tags(&w, "snowman") > 0);
    assert!(w.log.iter().any(|l| l.text.contains("snowman")));
    // Into spring.
    for _ in 0..4 * 14400 {
        w.step(&Input::default(), &mut events);
        events.clear();
    }
    assert_eq!(w.season(), Season::Spring);
    assert_eq!(tags(&w, "snowman"), 0);
}

#[test]
fn autumn_birds_are_geese_in_bigger_flocks() {
    let flock = |start_hour: f32| {
        let mut t = Tuning::default();
        t.day.weather = "clear".into();
        t.day.start_hour = start_hour;
        let mut w = World::new(2, t);
        let mut events = Vec::new();
        let mut most = 0;
        for _ in 0..12000 {
            w.step(&Input::default(), &mut events);
            if w.tick.is_multiple_of(50) {
                most = most.max(tags(&w, "bird") / 3);
            }
        }
        most
    };
    let summer = flock(8.0);
    let autumn = flock(4.0 * 24.0 + 8.0);
    assert!(
        summer > 0 && autumn > summer,
        "summer {summer}, autumn {autumn}"
    );
}

#[test]
fn spring_rain_floods_the_river_high_fast_and_brown() {
    let run = |weather: &str| {
        let mut t = Tuning::default();
        t.day.weather = weather.into();
        // Day 13, eight in the morning: spring.
        t.day.start_hour = 12.0 * 24.0 + 8.0;
        let mut w = World::new(6, t);
        let start = w.boat.center().x;
        let mut events = Vec::new();
        for _ in 0..3000 {
            w.step(&Input::default(), &mut events);
        }
        (w.boat.center().x - start, w)
    };
    let (wet, w) = run("rain");
    let (dry, d) = run("clear");
    assert_eq!(w.season(), Season::Spring);
    assert!(w.flood() && !d.flood());
    assert!(wet > dry * 1.15, "flood {wet:.0} px, clear {dry:.0} px");
    assert!(tags(&w, "flood") > 0);
    assert_eq!(tags(&d, "flood"), 0);
    // Summer rain is no flood.
    let mut t = Tuning::default();
    t.day.weather = "rain".into();
    assert!(!World::new(6, t).flood());
}
