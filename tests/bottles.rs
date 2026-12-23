//! Now and then a bottle floats by with a note in it; the notes come in order,
//! from a boat that went down the river before.
use engine::prelude::*;
use house_boat::flotsam::{Kind, NOTES};
use house_boat::{Tuning, World};

#[test]
fn bottles_float_by_now_and_then() {
    let mut found = 0;
    for seed in 1..=12 {
        let mut w = World::new(seed, Tuning::default());
        let mut events = Vec::new();
        let mut seen = Vec::new();
        for _ in 0..20_000 {
            w.step(&Input::default(), &mut events);
            events.clear();
            for i in &w.flotsam.items {
                if i.kind == Kind::Bottle && !seen.contains(&i.id) {
                    seen.push(i.id);
                }
            }
        }
        let miles = w.mile();
        println!("seed {seed}: {} bottles over {miles:.1} miles", seen.len());
        assert!(
            seen.len() as f32 <= miles / 1.5 + 1.0,
            "bottles closer than a mile and a half"
        );
        found += seen.len();
    }
    assert!(found > 0, "no bottles in twelve voyages");
}

#[test]
fn the_notes_come_in_order_and_then_other_things() {
    let mut w = World::new(5, Tuning::default());
    let mut events = Vec::new();
    let coins = w.purse.coins;
    for n in 0..NOTES.len() + 9 {
        let at = w.boat.center();
        w.flotsam.put(Kind::Bottle, at, n as u32);
        w.step(&Input::default(), &mut events);
        let last = &w
            .log
            .iter()
            .rev()
            .find(|l| !l.text.starts_with("Milestone"))
            .expect("nothing in the log")
            .text;
        if let Some(note) = NOTES.get(n) {
            assert!(last.starts_with("A note in a bottle"), "{last}");
            assert!(last.contains(note));
        } else {
            assert!(last.contains("bottle"), "{last}");
            assert!(last.len() <= 78, "too long: {last}");
        }
    }
    assert_eq!(w.notes as usize, NOTES.len() + 9);
    assert!(w.purse.coins > coins, "one has coins in it");
}

#[test]
fn a_bottle_is_drawn_and_named() {
    let mut w = World::new(6, Tuning::default());
    let at = w.boat.center() + vec2(60.0, 0.0);
    w.flotsam.put(Kind::Bottle, at, 0);
    let mut d = DrawList::default();
    w.draw(&mut d);
    assert!(d.tagged("item").count() > 0);
    assert_eq!(Kind::Bottle.name(), "bottle");
}
