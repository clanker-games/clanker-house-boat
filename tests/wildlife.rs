//! Life along the river: over a voyage left alone, ducks, deer, sheep, a
//! jumping fish, birds overhead, fireflies and the moon on the water each show
//! on screen at some point.

use engine::prelude::*;
use house_boat::{Tuning, World};

#[test]
fn a_voyage_shows_ducks_deer_sheep_fish_birds_fireflies_and_the_moon() {
    let mut w = World::new(3, Tuning::default());
    let mut events = Vec::new();
    let kinds = [
        "duck",
        "deer",
        "sheep",
        "fish_jump",
        "fish_ring",
        "bird",
        "firefly",
        "moon_glint",
    ];
    let mut seen = [0u32; 8];
    for step in 0..40_000u32 {
        w.step(&Input::default(), &mut events);
        events.clear();
        if step % 30 == 0 {
            let mut d = DrawList::default();
            w.draw(&mut d);
            for (k, kind) in kinds.iter().enumerate() {
                if d.tagged(kind).next().is_some() {
                    seen[k] += 1;
                }
            }
        }
    }
    for (k, kind) in kinds.iter().enumerate() {
        assert!(
            seen[k] > 0,
            "no {kind} was drawn in a 40,000-step voyage: {seen:?}"
        );
    }
    println!(
        "frames with each: {:?}",
        kinds.iter().zip(seen).collect::<Vec<_>>()
    );
}
