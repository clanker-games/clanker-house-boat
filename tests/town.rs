//! Town chimneys smoke in the mornings and evenings, and not at midday.
use engine::prelude::*;
use house_boat::{Tuning, World, river::Region};

#[test]
fn chimneys_smoke_at_supper_and_not_at_noon() {
    let mut w = World::new(1, Tuning::default());
    let mut ev = Vec::new();
    let (mut supper, mut noon) = (0usize, 0usize);
    for _ in 0..60_000u32 {
        w.step(&Input::default(), &mut ev);
        ev.clear();
        if w.river.region(w.camera.x + 640.0) != Region::Town || w.tick % 60 != 0 {
            continue;
        }
        let (_, hour) = w.clock();
        let mut d = DrawList::default();
        w.draw(&mut d);
        let n = d.tagged("chimney_smoke").count();
        if (18.0..22.0).contains(&hour) {
            supper = supper.max(n);
        }
        if (11.0..15.0).contains(&hour)
            && !matches!(w.season(), house_boat::weather::Season::Winter)
        {
            noon = noon.max(n);
        }
    }
    assert!(supper >= 5, "no smoke at supper in town ({supper})");
    assert_eq!(noon, 0, "smoke at noon in summer");
}
