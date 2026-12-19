//! The landmarks: they come in order along the river, each does its thing, and
//! the river runs straight where a landmark needs it.

use engine::prelude::*;
use house_boat::landmarks::{self, Landmark};
use house_boat::river::{ReachKind, River};
use house_boat::{Event, Tuning, World};

fn run(start: &str, steps: u32, seed: u64) -> (World, Vec<Event>) {
    let script = Script::parse_inline(&format!("wait:{steps}")).unwrap();
    let mut tuning = Tuning {
        start: start.into(),
        ..Tuning::default()
    };
    // No stops at the bank on the way, so the landmark comes in time.
    tuning.shore.auto = false;
    let run = Run::<World>::new(seed, tuning, script);
    let mut runner = run.runner();
    for i in 0..steps {
        runner.step();
        if i % 600 == 0 {
            runner.state().check_invariants().unwrap();
        }
    }
    let events = runner.events().iter().map(|e| e.event.clone()).collect();
    (runner.into_state(), events)
}

#[test]
fn landmarks_come_in_order_and_each_lap_is_wider() {
    let mut last = 0.0;
    for n in 0..30 {
        let (kind, x) = landmarks::at(n);
        assert!(x > last, "landmark {n} at {x} after {last}");
        assert_eq!(kind, Landmark::ALL[(n % landmarks::COUNT) as usize]);
        last = x;
    }
    let lap0 = landmarks::at(10).1 - landmarks::at(0).1;
    let lap1 = landmarks::at(20).1 - landmarks::at(10).1;
    assert!(lap1 > lap0);
}

#[test]
fn the_river_runs_straight_at_the_lock_the_bridge_and_the_ferry() {
    for seed in [1, 2, 3, 4] {
        let river = River::new(seed, 118.0, 120.0);
        for n in [3, 4, 8, 13, 14, 18] {
            let (kind, x) = landmarks::at(n);
            for dx in [-200.0, 0.0, 200.0] {
                assert_eq!(
                    river.reach_at(x + dx),
                    ReachKind::Straight,
                    "{} on seed {seed}",
                    kind.name()
                );
            }
        }
    }
}

#[test]
fn a_long_voyage_passes_every_landmark_in_order_and_each_does_its_thing() {
    let (w, events) = run("auto", 95_000, 3);
    let reached: Vec<u32> = events
        .iter()
        .filter_map(|e| {
            if let Event::Landmark { n, .. } = e {
                Some(*n)
            } else {
                None
            }
        })
        .collect();
    assert!(
        reached.len() >= 7,
        "reached only {reached:?} by mile {:.1}",
        w.mile()
    );
    assert_eq!(reached[..7], [0, 1, 2, 3, 4, 5, 6]);
    assert!(
        events.iter().any(|e| matches!(e, Event::Joined { .. })),
        "the fisher came aboard"
    );
    assert!(w.crew.len() >= 2);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::LockOpened { n: 3 })),
        "the lock opened"
    );
    assert!(
        events.iter().any(|e| matches!(e, Event::Gift)),
        "the keeper's gift"
    );
    assert!(
        w.boat.center().x > landmarks::gate_x(landmarks::at(3).1),
        "past the lock"
    );
}

#[test]
fn the_market_trades_spare_for_short() {
    // With the crew's own building off, so the wood they would put into
    // crates on the way stays spare for the market.
    let mut tuning = Tuning {
        start: "near2".into(),
        ..Tuning::default()
    };
    tuning.build.auto = false;
    let run = Run::<World>::new(1, tuning, Script::parse_inline("wait:2400").unwrap());
    let mut runner = run.runner();
    runner.run_to(run.end());
    let events: Vec<Event> = runner.events().iter().map(|e| e.event.clone()).collect();
    let trades: Vec<_> = events
        .iter()
        .filter(|e| matches!(e, Event::Traded { .. }))
        .collect();
    assert!(!trades.is_empty(), "no trades at the market");
    for t in trades {
        if let Event::Traded { gave, got } = t {
            assert_ne!(gave, got);
        }
    }
}

#[test]
fn the_low_bridge_folds_the_upper_floors_and_they_come_back() {
    let mut tuning = Tuning {
        start: "near4".into(),
        ..Tuning::default()
    };
    // No stops at the bank on the way, so the bridge comes in time.
    tuning.shore.auto = false;
    let run = Run::<World>::new(1, tuning, Script::parse_inline("wait:3000").unwrap());
    let mut runner = run.runner();
    let mut folded = false;
    let mut after = false;
    for _ in 0..3000 {
        runner.step();
        let w = runner.state();
        if w.folded() {
            folded = true;
            assert_eq!(w.shown_floor(), 0);
        } else if folded {
            after = w.shown_floor() > 0;
        }
    }
    assert!(folded && after, "folded {folded}, back after {after}");
}

#[test]
fn the_lock_holds_the_boat_until_it_fills() {
    let (w, events) = run("near3", 2600, 1);
    let opened = events
        .iter()
        .position(|e| matches!(e, Event::LockOpened { .. }));
    assert!(opened.is_some(), "the lock never opened");
    assert!(w.boat.center().x > landmarks::gate_x(landmarks::at(3).1));
}

#[test]
fn the_mill_swaps_wood_for_flour() {
    let (w0, _) = run("near7", 1, 1);
    let (w, events) = run("near7", 1500, 1);
    assert!(
        events.iter().any(|e| matches!(
            e,
            Event::Traded {
                gave: house_boat::stores::Good::Wood,
                got: house_boat::stores::Good::Food
            }
        )),
        "no trade at the mill"
    );
    assert_eq!(w.landmarks.next, 8);
    assert!(w0.stores.get(house_boat::stores::Good::Wood) > 0);
}

#[test]
fn the_ferry_holds_the_boat_while_it_crosses() {
    let (w, events) = run("near8", 2600, 1);
    let crossed = events
        .iter()
        .position(|e| matches!(e, Event::FerryCrossed { n: 8 }));
    assert!(crossed.is_some(), "the ferry never crossed");
    assert!(w.boat.center().x > landmarks::at(8).1);
    assert!(w.landmarks.passed(8));
}

#[test]
fn the_lantern_festival_cheers_the_crew_and_lights_the_water() {
    let (w, events) = run("near9", 1500, 1);
    assert!(events.iter().any(|e| matches!(e, Event::Festival)));
    let mut d = DrawList::default();
    w.draw(&mut d);
    assert!(d.tagged("lantern").count() > 0, "no lanterns in view");
}

#[test]
fn later_laps_bring_small_changes() {
    // The second festival has blue and silver lanterns.
    let (w, events) = run("near19", 1500, 1);
    assert!(events.iter().any(|e| matches!(e, Event::Festival)));
    assert!(w.log.iter().any(|l| l.text.contains("blue and silver")));
    let mut d = DrawList::default();
    w.draw(&mut d);
    let blue = d
        .tagged("lantern")
        .filter(|c| matches!(c.op, Op::Rect { color, .. } if color == house_boat::colors::SNOW2))
        .count();
    assert!(blue > 0, "no blue and silver lanterns in view");
    // The keeper's second parcel is bigger, and says so.
    let (w, events) = run("near16", 1500, 1);
    assert!(events.iter().any(|e| matches!(e, Event::Gift)));
    assert!(w.log.iter().any(|l| l.text.contains("bigger parcel")));
}
