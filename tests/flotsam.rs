//! Floating things: a hook brings one aboard, the hull picks up what it touches,
//! the stores never pass their caps, and what drifts behind is dropped.

use engine::prelude::*;
use house_boat::boat::Boat;
use house_boat::flotsam::{Flotsam, Item, Kind};
use house_boat::stores::{self, Stores};
use house_boat::{Tuning, World};

fn boat() -> Boat {
    Boat::starter(vec2(100.0, 100.0))
}

#[test]
fn a_hook_thrown_at_a_crate_brings_it_aboard() {
    let t = Tuning::default().flotsam;
    let b = boat();
    let mut f = Flotsam::new(0.0);
    let at = b.center() + vec2(60.0, 50.0);
    f.items.push(Item {
        id: 7,
        kind: Kind::Crate,
        pos: at,
        roll: 0,
        hooked: false,
    });
    assert_eq!(f.throw_at(&b, at + vec2(3.0, 0.0), 1, &t), Some(7));
    assert_eq!(f.throw_at(&b, at, 1, &t), None, "one hook at a time");
    let mut s = Stores::default();
    let caps = stores::caps(&b);
    let mut landed = 0;
    for _ in 0..(t.throw + t.reel + 5) {
        landed += f.haul(&b, &mut s, &caps, &t).len();
    }
    assert_eq!(landed, 1);
    assert_eq!(s, Kind::Crate.yield_of(0));
    assert!(f.items.is_empty() && f.hooks.is_empty());
}

#[test]
fn a_hook_does_not_reach_far_things() {
    let t = Tuning::default().flotsam;
    let b = boat();
    let mut f = Flotsam::new(0.0);
    let at = b.center() + vec2(t.reach + 20.0, 0.0);
    f.items.push(Item {
        id: 1,
        kind: Kind::Barrel,
        pos: at,
        roll: 0,
        hooked: false,
    });
    assert_eq!(f.throw_at(&b, at, 1, &t), None);
}

#[test]
fn the_hull_picks_up_what_it_touches_and_stores_stop_at_their_caps() {
    let t = Tuning::default().flotsam;
    let b = boat();
    let caps = stores::caps(&b);
    let mut s = Stores::new(caps.wood - 1, 0, 0, 0, 0);
    let mut f = Flotsam::new(0.0);
    let on_hull = b.cell_rect(8, 4).center();
    f.items.push(Item {
        id: 1,
        kind: Kind::Driftwood,
        pos: on_hull,
        roll: 2,
        hooked: false,
    });
    let landed = f.haul(&b, &mut s, &caps, &t);
    assert_eq!(landed.len(), 1);
    assert_eq!(s.wood, caps.wood, "only one more wood fits");
}

#[test]
fn a_long_watch_keeps_few_things_afloat_and_stores_under_caps() {
    let script = Script::parse_inline("wait:20000").unwrap();
    let tuning = Tuning {
        start: "auto".into(),
        ..Tuning::default()
    };
    let run = Run::<World>::new(4, tuning, script);
    let mut runner = run.runner();
    for i in 0..20000 {
        runner.step();
        if i % 500 == 0 {
            let w = runner.state();
            assert!(
                w.flotsam.items.len() < 40,
                "{} things afloat at step {i}",
                w.flotsam.items.len()
            );
            w.check_invariants().unwrap();
        }
    }
    let landed = runner
        .events()
        .iter()
        .filter(|e| matches!(e.event, house_boat::Event::Landed { .. }))
        .count();
    assert!(
        landed > 10,
        "the autopilot hooked only {landed} things in five minutes"
    );
}

#[test]
fn hauls_close_together_make_one_thump_not_a_pile() {
    let tuning = Tuning {
        start: "auto".into(),
        ..Tuning::default()
    };
    let mut w = World::new(4, tuning);
    let mut events = Vec::new();
    let mut sounded: Vec<u64> = Vec::new();
    for _ in 0..20000 {
        events.clear();
        w.step(&Input::NONE, &mut events);
        for e in &events {
            if let house_boat::Event::Landed { quiet: q, .. } = e {
                if *q {
                    let last = *sounded.last().expect("a sound before a quiet haul");
                    assert!(w.tick < last + house_boat::LANDED_GAP);
                    assert_eq!(World::sound(e), None);
                } else {
                    sounded.push(w.tick);
                    assert_eq!(World::sound(e), Some("landed"));
                }
            }
        }
    }
    assert!(sounded.len() > 10);
    for pair in sounded.windows(2) {
        assert!(pair[1] - pair[0] >= house_boat::LANDED_GAP);
    }
}
