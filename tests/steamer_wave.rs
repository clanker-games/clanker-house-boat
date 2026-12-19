//! The crew wave to a paddle steamer going by close alongside, and not otherwise.
use engine::prelude::*;
use house_boat::{Tuning, World};

#[test]
fn the_crew_wave_as_a_steamer_goes_by() {
    let mut t = Tuning {
        start: "homestead".into(),
        ..Tuning::default()
    };
    t.day.weather = "clear".into();
    // No stops at the bank, so the steamer comes by day as it always has.
    t.shore.auto = false;
    let mut w = World::new(3, t);
    let mut events = Vec::new();
    let (mut waved, mut stray) = (0, 0);
    for i in 0..120_000 {
        w.step(&Input::NONE, &mut events);
        events.clear();
        if i % 10 != 0 {
            continue;
        }
        let near = w
            .steamer
            .is_some_and(|s| (s.pos.x - w.boat.center().x).abs() < 110.0);
        let mut d = DrawList::default();
        w.draw(&mut d);
        let n = d.tagged("crew_wave").count();
        if near {
            waved += n;
        } else {
            stray += n;
        }
        if waved > 0 && i > 20_000 {
            break;
        }
    }
    assert!(waved > 0, "nobody waved to the steamer");
    assert_eq!(stray, 0, "waving with no steamer alongside");
}
