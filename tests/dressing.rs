//! When the stores are full to spare, the crew dress the boat at dawn: bunting,
//! then flower boxes, then a painted stripe, and nothing when stores are short.
use engine::prelude::*;
use house_boat::stores;
use house_boat::{Tuning, World};

fn world(seed: u64) -> World {
    let mut t = Tuning {
        start: "homestead".into(),
        ..Tuning::default()
    };
    t.day.weather = "clear".into();
    t.day.start_hour = 23.5;
    World::new(seed, t)
}

/// Steps until the next dawn, filling the stores first when asked.
fn to_dawn(w: &mut World, fill: bool) {
    let day = w.day;
    let mut events = Vec::new();
    for _ in 0..15000 {
        if fill {
            w.stores = stores::caps(&w.boat);
        }
        w.step(&Input::default(), &mut events);
        if w.day != day {
            return;
        }
    }
    panic!("no dawn");
}

fn count(w: &World, tag: &str) -> usize {
    let mut d = DrawList::default();
    w.draw(&mut d);
    d.tagged(tag).count()
}

#[test]
fn full_stores_dress_the_boat_a_step_each_dawn() {
    for seed in 1..=3 {
        let mut w = world(seed);
        assert_eq!(w.dressed, 0);
        assert_eq!(count(&w, "bunting"), 0);
        to_dawn(&mut w, true);
        assert_eq!(w.dressed, 1, "seed {seed}");
        assert!(
            w.stores.cloth < stores::caps(&w.boat).cloth,
            "the bunting costs cloth"
        );
        assert!(count(&w, "bunting") > 0);
        assert!(w.log.iter().any(|l| l.text.contains("bunting")));
        to_dawn(&mut w, true);
        assert_eq!(w.dressed, 2);
        assert!(count(&w, "flower_box") > 0);
        to_dawn(&mut w, true);
        assert_eq!(w.dressed, 3);
        assert!(count(&w, "paint") > 0);
        to_dawn(&mut w, true);
        assert_eq!(w.dressed, 4);
        assert!(count(&w, "rowboat") > 0);
        to_dawn(&mut w, true);
        assert_eq!(w.dressed, 5);
        assert!(count(&w, "flag") > 0);
        to_dawn(&mut w, true);
        assert_eq!(w.dressed, 6);
        assert!(count(&w, "fairy_light") > 0);
        assert!(w.log.iter().any(|l| l.text.contains("string of lights")));
        to_dawn(&mut w, true);
        assert_eq!(w.dressed, house_boat::DRESSINGS, "six steps and done");
    }
}

#[test]
fn short_stores_leave_the_boat_plain() {
    let mut w = world(4);
    w.stores.cloth = 2;
    to_dawn(&mut w, false);
    assert_eq!(w.dressed, 0);
    assert_eq!(count(&w, "bunting"), 0);
}
