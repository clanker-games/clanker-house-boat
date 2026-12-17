//! Storms out of winter bring lightning: a flash over the screen, then thunder,
//! soon after for a near strike and later for a far one.
use engine::prelude::*;
use house_boat::{Event, Tuning, World};

#[test]
fn a_storm_flashes_and_thunders() {
    let mut tuning = Tuning::default();
    tuning.day.weather = "storm".into();
    let mut w = World::new(5, tuning);
    let mut events = Vec::new();
    let (mut flashes, mut near, mut far) = (0, 0, 0);
    let mut was_lit = false;
    for _ in 0..30_000u32 {
        w.step(&Input::default(), &mut events);
        for e in events.drain(..) {
            match e {
                Event::Thunder { near: true } => near += 1,
                Event::Thunder { near: false } => far += 1,
                _ => {}
            }
        }
        let lit = w.lightning_age() == Some(0);
        if lit && !was_lit {
            flashes += 1;
            let mut d = DrawList::default();
            w.draw(&mut d);
            assert_eq!(d.tagged("flash").count(), 1, "no flash drawn");
        }
        was_lit = lit;
    }
    println!("{flashes} flashes, {near} near, {far} far");
    assert!(flashes >= 5, "only {flashes} flashes in a storm");
    assert!(near > 0 && far > 0, "{near} near and {far} far thunder");
    // Every flash but those at the very end has its thunder.
    assert!(near + far + 2 >= flashes && near + far <= flashes);
}

#[test]
fn no_lightning_in_a_clear_sky() {
    let mut tuning = Tuning::default();
    tuning.day.weather = "clear".into();
    let mut w = World::new(5, tuning);
    let mut events = Vec::new();
    for _ in 0..20_000u32 {
        w.step(&Input::default(), &mut events);
        assert!(!events.iter().any(|e| matches!(e, Event::Thunder { .. })));
        assert!(w.lightning_age().is_none());
        events.clear();
    }
}
