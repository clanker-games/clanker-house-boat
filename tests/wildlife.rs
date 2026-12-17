//! Life along the river: over a voyage left alone, ducks, deer, sheep, a
//! jumping fish, birds overhead, fireflies, the moon on the water, and folk on
//! the banks (anglers, people waving, children running along) each show on
//! screen at some point.

use engine::prelude::*;
use house_boat::{Tuning, World};

#[test]
fn a_voyage_shows_ducks_deer_sheep_fish_birds_fireflies_the_moon_and_folk() {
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
        "angler",
        "waver",
        "child",
    ];
    let mut seen = [0u32; 11];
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

/// Children on a town bank run along beside the boat as it passes, so they are
/// drawn further downstream from one look to the next.
#[test]
fn children_run_along_the_bank_beside_the_boat() {
    let mut ran = false;
    for seed in 1..=4 {
        let mut w = World::new(seed, Tuning::default());
        let mut events = Vec::new();
        let mut last: Option<f32> = None;
        for step in 0..45_000u32 {
            w.step(&Input::default(), &mut events);
            events.clear();
            if step % 20 != 0 {
                continue;
            }
            let mut d = DrawList::default();
            w.draw(&mut d);
            let xs: Vec<f32> = d
                .tagged("child")
                .filter_map(|c| match c.op {
                    Op::Circle { center, .. } => Some(center.x),
                    _ => None,
                })
                .collect();
            let lead = xs.iter().copied().fold(f32::MIN, f32::max);
            if xs.is_empty() {
                last = None;
                continue;
            }
            if let Some(before) = last
                && lead > before + 3.0
            {
                ran = true;
            }
            last = Some(lead);
        }
        if ran {
            break;
        }
    }
    assert!(ran, "no children ran along the bank");
}
