//! Berry bushes, stands of trees and reed beds at the water's edge: the helm
//! steers along the bank for what the stores are short of and ties up, and the
//! crew pick each patch once.

use engine::prelude::*;
use house_boat::{Event, Tuning, World};

#[test]
fn a_boat_left_alone_stops_along_the_banks() {
    let mut total = 0;
    for seed in [1u64, 2, 3, 4, 5, 6] {
        let mut w = World::new(seed, Tuning::default());
        let mut events = Vec::new();
        let mut stops = Vec::new();
        let mut picked = 0;
        for _ in 0..36_000u32 {
            w.step(&Input::default(), &mut events);
            for e in &events {
                match e {
                    Event::Moored { tied: true, .. } => {
                        // A town is no patch.
                        stops.extend(w.moor.filter(|m| m.town.is_none()).map(|m| m.slot))
                    }
                    Event::Picked { .. } => picked += 1,
                    _ => {}
                }
            }
            events.clear();
        }
        println!(
            "seed {seed}: {} stops, {picked} picked by mile {:.1}",
            stops.len(),
            w.mile()
        );
        total += picked;
        let mut sorted = stops.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted.len(), stops.len(), "a patch was stopped at twice");
        let mut d = DrawList::default();
        w.draw(&mut d);
    }
    assert!(total >= 60, "only {total} picked over six voyages");
}

#[test]
fn stands_of_trees_grow_where_the_woods_are() {
    let river = house_boat::river::River::new(5, 90.0, 1.0);
    let mut trees = 0;
    for n in 2..4000 {
        if let Some(p) = house_boat::shore::patch(&river, n)
            && p.growth == house_boat::shore::Growth::Timber
        {
            trees += 1;
            for k in 0..house_boat::shore::TREES {
                let t = house_boat::moor::tree_at(p.pos, p.top, k);
                assert!(
                    !river.in_water(t),
                    "tree {k} of patch {n} stands in the water"
                );
            }
        }
    }
    assert!(trees > 150, "stands of trees are common: {trees}");
}
