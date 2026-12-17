//! Berry bushes and reed beds at the water's edge: the helm steers close along
//! the bank for them when nothing is floating by, and the crew pick each once.

use engine::prelude::*;
use house_boat::{Event, Tuning, World};

#[test]
fn a_boat_left_alone_picks_along_the_banks() {
    // How much a boat picks is down to what else floats by, so count over
    // several voyages.
    let mut total = 0;
    for seed in [1u64, 2, 3, 4, 5, 6, 7, 8, 9, 10] {
        let mut w = World::new(seed, Tuning::default());
        let mut events = Vec::new();
        let mut picked = Vec::new();
        let mut knocks = 0;
        for _ in 0..72_000u32 {
            w.step(&Input::default(), &mut events);
            for e in &events {
                match e {
                    Event::Picked { x, .. } => picked.push(*x),
                    Event::Knocked { .. } => knocks += 1,
                    _ => {}
                }
            }
            events.clear();
        }
        println!(
            "seed {seed}: {} picked, {knocks} knocks by mile {:.1}",
            picked.len(),
            w.mile()
        );
        total += picked.len();
        let mut sorted = picked.clone();
        sorted.dedup();
        assert_eq!(sorted.len(), picked.len(), "a patch was picked twice");
        let mut d = DrawList::default();
        w.draw(&mut d);
    }
    assert!(total >= 30, "only {total} picked over ten voyages");
}
