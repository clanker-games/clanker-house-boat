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

/// How many frames over `steps` show a balloon, looked at every 60 steps.
fn balloon_frames(seed: u64, start_hour: f32, weather: &str, steps: u32) -> u32 {
    let mut t = Tuning::default();
    t.day.weather = weather.into();
    t.day.start_hour = start_hour;
    let mut w = World::new(seed, t);
    let mut events = Vec::new();
    let mut seen = 0;
    for i in 0..steps {
        w.step(&Input::default(), &mut events);
        if i % 60 == 0 {
            let mut d = DrawList::default();
            w.draw(&mut d);
            if d.tagged("balloon").count() > 0 {
                assert!(d.tagged("balloon_shadow").count() > 0);
                seen += 1;
            }
        }
    }
    seen
}

#[test]
fn a_balloon_drifts_over_on_some_fine_days_and_never_at_night_or_in_winter() {
    let summer: u32 = (1..=6).map(|s| balloon_frames(s, 8.0, "clear", 6000)).sum();
    assert!(summer > 0, "no balloon over six fine mornings");
    let night: u32 = (1..=3)
        .map(|s| balloon_frames(s, 20.0, "clear", 4000))
        .sum();
    assert_eq!(night, 0);
    let winter: u32 = (1..=3)
        .map(|s| balloon_frames(s, 8.0 * 24.0 + 8.0, "clear", 6000))
        .sum();
    assert_eq!(winter, 0);
    let rain: u32 = (1..=3).map(|s| balloon_frames(s, 8.0, "rain", 6000)).sum();
    assert_eq!(rain, 0);
}
