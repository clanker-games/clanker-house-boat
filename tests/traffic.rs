//! The paddle steamer: it comes up behind now and then, passes on the far side
//! without touching the houseboat, and goes on out of sight.

use engine::prelude::*;
use house_boat::{Event, Tuning, World, traffic};

#[test]
fn steamers_overtake_on_the_far_side_and_go() {
    for seed in [1u64, 3, 6, 8] {
        // No stops at the bank, so the miles come and the steamers with them.
        let mut t = Tuning::default();
        t.shore.auto = false;
        let mut w = World::new(seed, t);
        let mut events = Vec::new();
        let mut came = 0;
        let mut passed = 0;
        let mut was = false;
        for step in 0..140_000u32 {
            w.step(&Input::default(), &mut events);
            passed += events
                .iter()
                .filter(|e| matches!(e, Event::Steamer { .. }))
                .count();
            events.clear();
            if let Some(s) = &w.steamer {
                if !was {
                    came += 1;
                }
                let r = s.rect();
                let hull = w.boat.hull_rect();
                let overlap = r.x < hull.right()
                    && r.right() > hull.x
                    && r.y < hull.bottom()
                    && r.bottom() > hull.y;
                assert!(
                    !overlap,
                    "seed {seed}: the steamer ran into the boat at step {step}"
                );
                assert!(
                    w.river.in_water(r.center()),
                    "seed {seed}: the steamer left the water at step {step}"
                );
                if step % 30 == 0 {
                    let mut d = DrawList::default();
                    w.draw(&mut d);
                    assert!(d.tagged("steamer").next().is_some());
                }
            }
            was = w.steamer.is_some();
        }
        println!(
            "seed {seed}: {came} came, {passed} passed by mile {:.1}",
            w.mile()
        );
        assert!(came >= 2, "seed {seed}: only {came} steamers");
        assert!(passed + 1 >= came);
    }
}

#[test]
fn the_next_steamer_is_six_to_ten_miles_on() {
    for m in 0..200 {
        let next = traffic::next_mile(7, m);
        assert!((m + 6..=m + 10).contains(&next));
    }
}
