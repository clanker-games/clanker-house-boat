//! Winter ice: floes come down the river in winter and not in summer; one that
//! touches the hull springs one leak and is shoved aside; the helm steers round
//! them; out of winter they melt.
use engine::prelude::*;
use house_boat::ice::Floe;
use house_boat::weather::Season;
use house_boat::{Event, Tuning, World};

fn world(seed: u64, winter: bool) -> World {
    let mut t = Tuning::default();
    t.day.weather = "clear".into();
    // The boat keeps drifting, so new floes come into view.
    t.shore.auto = false;
    if winter {
        // Day 9, eight in the morning.
        t.day.start_hour = 8.0 * 24.0 + 8.0;
    }
    World::new(seed, t)
}

fn leaks(w: &World) -> u32 {
    w.boat.hull().map(|c| u32::from(c.leak)).sum()
}

#[test]
fn floes_come_down_in_winter_only() {
    for seed in 1..=3 {
        let mut w = world(seed, true);
        assert_eq!(w.season(), Season::Winter);
        let mut s = world(seed, false);
        let mut events = Vec::new();
        let mut seen = 0;
        for k in 0..6000u32 {
            w.step(&Input::default(), &mut events);
            s.step(&Input::default(), &mut events);
            events.clear();
            assert!(s.ice.floes.is_empty(), "ice in summer");
            if k.is_multiple_of(60) {
                let mut d = DrawList::default();
                w.draw(&mut d);
                seen += d.tagged("ice").count();
            }
        }
        assert!(seen > 0, "seed {seed}: no ice drawn in winter");
    }
}

#[test]
fn a_floe_in_the_way_springs_one_leak() {
    let mut w = world(2, true);
    w.ice.floes.clear();
    let hull = w.boat.hull_rect();
    let at = vec2(hull.right() + 24.0, hull.center().y);
    w.ice.floes.push(Floe {
        id: 9999,
        pos: at,
        r: 10.0,
        struck: false,
    });
    let before = leaks(&w);
    let mut events = Vec::new();
    let mut iced = 0;
    // Held still at the helm: the player steers nowhere, and is not idle long
    // enough for the autopilot.
    for _ in 0..300 {
        w.step(&Input::default(), &mut events);
        iced += events
            .drain(..)
            .filter(|e| matches!(e, Event::Iced { .. }))
            .count();
    }
    assert_eq!(iced, 1, "one strike");
    assert!(leaks(&w) > before, "no leak");
    assert!(w.log.iter().any(|l| l.text.contains("Ice grinds")));
}

#[test]
fn the_helm_steers_round_a_floe() {
    let mut missed = 0;
    for seed in 1..=6 {
        let mut w = world(seed, true);
        // Left alone long enough that the helm is the autopilot's.
        w.idle = 100_000;
        let mut events = Vec::new();
        for _ in 0..60 {
            w.step(&Input::default(), &mut events);
        }
        w.ice.floes.clear();
        let hull = w.boat.hull_rect();
        let at = vec2(hull.right() + 200.0, hull.center().y);
        let r = 8.0;
        let y =
            at.y.clamp(w.river.top(at.x) + r + 2.0, w.river.bottom(at.x) - r - 2.0);
        w.ice.floes.push(Floe {
            id: 9999,
            pos: vec2(at.x, y),
            r,
            struck: false,
        });
        // Long enough to pass it: the boat overtakes the ice slowly.
        for _ in 0..2000 {
            w.step(&Input::default(), &mut events);
            events.clear();
            let gone = w.ice.floes.iter().all(|f| f.id != 9999);
            let past = w
                .ice
                .floes
                .iter()
                .any(|f| f.id == 9999 && f.pos.x < w.boat.hull_rect().x - 20.0);
            if gone || past {
                break;
            }
        }
        let struck = w.ice.floes.iter().any(|f| f.id == 9999 && f.struck);
        if !struck {
            missed += 1;
        }
    }
    assert!(missed >= 5, "the helm got round only {missed} of 6");
}

#[test]
fn floes_melt_out_of_winter() {
    let mut w = world(3, false);
    let hull = w.boat.hull_rect();
    let at = vec2(
        hull.right() + 120.0,
        w.river.top(hull.right() + 120.0) + 14.0,
    );
    w.ice.floes.push(Floe {
        id: 9999,
        pos: at,
        r: 9.0,
        struck: false,
    });
    let mut events = Vec::new();
    for _ in 0..800 {
        w.step(&Input::default(), &mut events);
        events.clear();
    }
    assert!(w.ice.floes.is_empty(), "the floe should have melted");
}
