//! Forks in the river: after every other landmark the river splits round an
//! island, each way bringing more of one good. The helm takes the way picked
//! on the map, or else the one bringing what the boat has least of.

use engine::prelude::*;
use house_boat::forks::{self, Way};
use house_boat::stores::{Good, caps};
use house_boat::{Event, Tuning, World, map};

fn at_fork(n: u32) -> World {
    let mut t = Tuning::default();
    t.day.weather = "clear".into();
    t.start = format!("fork{n}");
    World::new(4, t)
}

/// Steps the world with no input until the boat's middle is past `x`, or
/// `most` steps go by.
fn run_to(w: &mut World, x: f32, most: u32) -> Vec<Event> {
    let mut events = Vec::new();
    let mut all = Vec::new();
    for _ in 0..most {
        w.step(&Input::default(), &mut events);
        all.append(&mut events);
        if w.boat.center().x > x {
            break;
        }
    }
    all
}

/// Which side of the island the boat is on, -1 above or 1 below.
fn side_of(w: &World) -> i8 {
    let c = w.boat.center();
    if c.y < w.river.center(c.x) { -1 } else { 1 }
}

#[test]
fn a_fork_follows_every_other_landmark_with_two_ways_that_differ() {
    for seed in [1u32, 7, 99] {
        let mut count = 0;
        for n in 0..20 {
            let f = forks::of(seed, n);
            assert_eq!(f.is_some(), n % 2 == 1, "landmark {n}");
            if let Some(f) = f {
                assert_ne!(f.up, f.down, "both ways of fork {n} are the same");
                assert!(f.x1 > f.x0);
                count += 1;
            }
        }
        assert_eq!(count, 10, "five forks a lap");
    }
    // The first one is the plain one to learn on.
    let first = forks::of(5, 1).unwrap();
    assert_eq!((first.up, first.down), (Way::Timber, Way::Orchard));
}

#[test]
fn the_island_is_land_and_both_ways_round_it_are_water() {
    let w = at_fork(1);
    let f = forks::of(w.river.seed, 1).unwrap();
    let mid = (f.x0 + f.x1) * 0.5;
    assert!(w.river.island_half(mid) > 20.0, "no island at its middle");
    assert!(!w.river.in_water(vec2(mid, w.river.center(mid))));
    for side in [-1, 1] {
        let (a, b) = w.river.lane(mid, side);
        assert!(b - a > 60.0, "way {side} is too narrow for a boat");
        assert!(w.river.in_water(vec2(mid, (a + b) * 0.5)));
    }
    // No island before the fork's stretch or after it.
    let (a, b) = f.span();
    assert_eq!(w.river.island_half(a - 50.0), 0.0);
    assert_eq!(w.river.island_half(b + 50.0), 0.0);
    // The river widens round it, so each way is near a whole river wide.
    let plain = w.river.half_width(a - 400.0);
    assert!(w.river.half_width(mid) > plain * 1.5);
}

#[test]
fn the_helm_takes_the_way_picked_on_the_map_and_passes_without_running_aground() {
    for side in [-1i8, 1] {
        let mut w = at_fork(1);
        let f = forks::of(w.river.seed, 1).unwrap();
        assert!(map::pick(&mut w, side), "no fork to pick");
        let mid = (f.x0 + f.x1) * 0.5;
        // The log keeps a few lines, so it is read as the boat goes.
        let name = f.way(side).name();
        let mut named = false;
        let mut events = Vec::new();
        for _ in 0..20_000 {
            w.step(&Input::default(), &mut events);
            named |= w
                .log
                .iter()
                .any(|l| l.text.to_lowercase().starts_with(name));
            if w.boat.center().x > mid {
                break;
            }
        }
        assert!(w.boat.center().x > mid, "the boat never reached the island");
        assert_eq!(side_of(&w), side, "the helm went the other way");
        // On past the island: the hull never sat on land.
        let mut grounded = 0;
        let mut events2 = Vec::new();
        for _ in 0..20_000 {
            w.step(&Input::default(), &mut events2);
            named |= w
                .log
                .iter()
                .any(|l| l.text.to_lowercase().starts_with(name));
            let hull = w.boat.hull_rect();
            for p in [
                vec2(hull.x, hull.y),
                vec2(hull.right(), hull.y),
                vec2(hull.x, hull.bottom()),
                vec2(hull.right(), hull.bottom()),
            ] {
                if !w.river.in_water(p) {
                    grounded += 1;
                }
            }
            if hull.x > f.x1 + 200.0 {
                break;
            }
        }
        assert!(w.boat.hull_rect().x > f.x1, "the boat stuck at the island");
        assert!(
            grounded < 40,
            "{grounded} hull corners on land going {side}"
        );
        assert!(named, "nothing in the log about {name}");
    }
}

#[test]
fn left_alone_the_helm_takes_the_way_to_what_the_boat_has_least_of() {
    let w0 = at_fork(1);
    let f = forks::of(w0.river.seed, 1).unwrap();
    let cap = caps(&w0.boat);
    // Short of wood: the timber run, above.
    let mut w = w0.clone();
    *w.stores.get_mut(Good::Wood) = 0;
    *w.stores.get_mut(Good::Food) = cap.get(Good::Food);
    assert_eq!(w.auto_side(&f), -1);
    // Short of food: the orchard reach, below.
    *w.stores.get_mut(Good::Wood) = cap.get(Good::Wood);
    *w.stores.get_mut(Good::Food) = 0;
    assert_eq!(w.auto_side(&f), 1);
}

#[test]
fn once_the_helm_has_said_which_way_it_keeps_to_it() {
    let mut w = at_fork(1);
    let f = forks::of(w.river.seed, 1).unwrap();
    let cap = caps(&w.boat);
    *w.stores.get_mut(Good::Wood) = 0;
    *w.stores.get_mut(Good::Food) = cap.get(Good::Food);
    run_to(&mut w, f.x0 - 900.0, 20_000);
    assert!(
        w.log.iter().any(|l| l.text.contains("The river forks")),
        "the fork was not told of"
    );
    let told = w.way_side(&f);
    // The stores turn round on the way in; the helm does not.
    *w.stores.get_mut(Good::Wood) = cap.get(Good::Wood);
    *w.stores.get_mut(Good::Food) = 0;
    assert_eq!(w.way_side(&f), told);
    // A pick on the map still changes it.
    assert!(map::pick(&mut w, -told));
    assert_eq!(w.way_side(&f), -told);
}

#[test]
fn up_and_down_on_the_map_pick_the_way_and_a_tap_on_a_way_does_too() {
    let mut w = at_fork(1);
    let f = map::pickable(&w).expect("a fork to pick");
    let mut events = Vec::new();
    let tap = |w: &mut World, input: Input, events: &mut Vec<Event>| {
        w.step(&input, events);
        w.step(
            &Input {
                pointer: input.pointer,
                ..Input::default()
            },
            events,
        );
    };
    tap(
        &mut w,
        Input {
            shift: true,
            ..Input::default()
        },
        &mut events,
    );
    assert!(w.journal);
    tap(
        &mut w,
        Input {
            up: true,
            ..Input::default()
        },
        &mut events,
    );
    assert_eq!(w.way_side(&f), -1);
    tap(
        &mut w,
        Input {
            down: true,
            ..Input::default()
        },
        &mut events,
    );
    assert_eq!(w.way_side(&f), 1);
    let p = map::way_rect(&w, &f, -1).center();
    tap(
        &mut w,
        Input {
            mouse_left: true,
            pointer: Some((p.x as i32, p.y as i32)),
            ..Input::default()
        },
        &mut events,
    );
    assert_eq!(w.way_side(&f), -1);
    assert!(w.journal, "a tap on a way shut the map");
    assert!(w.log.iter().any(|l| l.text.contains("timber run")));
}

#[test]
fn a_way_brings_more_of_its_own_good_floating_down_it_and_none_washes_up() {
    // Count what floats beside the island over several voyages' first fork.
    let mut own = 0;
    let mut all = 0;
    for seed in [1u64, 2, 3] {
        let mut t = Tuning::default();
        t.day.weather = "clear".into();
        t.start = "fork1".into();
        let mut w = World::new(seed, t);
        let f = forks::of(w.river.seed, 1).unwrap();
        assert!(map::pick(&mut w, 1));
        let mut seen = std::collections::BTreeSet::new();
        let mut events = Vec::new();
        for _ in 0..20_000 {
            w.step(&Input::default(), &mut events);
            events.clear();
            for item in &w.flotsam.items {
                assert!(
                    item.hooked || w.river.in_water(item.pos),
                    "a {:?} washed up at {:?}",
                    item.kind,
                    item.pos
                );
                if item.pos.x > f.x0
                    && item.pos.x < f.x1
                    && item.pos.y > w.river.center(item.pos.x)
                    && seen.insert(item.id)
                {
                    all += 1;
                    if Some(item.kind) == f.down.kind() {
                        own += 1;
                    }
                }
            }
            if w.boat.hull_rect().x > f.x1 {
                break;
            }
        }
    }
    assert!(all >= 6, "only {all} things floated by the island");
    assert!(
        own * 2 >= all,
        "only {own} of {all} were baskets in the orchard reach"
    );
}

#[test]
fn a_fork_runs_the_same_every_time() {
    let mut a = at_fork(1);
    let f = forks::of(a.river.seed, 1).unwrap();
    map::pick(&mut a, -1);
    run_to(&mut a, f.x0 + 300.0, 20_000);
    let mut b = a.clone();
    let mut ea = Vec::new();
    let mut eb = Vec::new();
    for _ in 0..600 {
        a.step(&Input::default(), &mut ea);
        b.step(&Input::default(), &mut eb);
    }
    assert_eq!(a.boat.pos, b.boat.pos);
    assert_eq!(side_of(&a), -1);
}

#[test]
fn halfway_down_a_way_its_find_comes_aboard_once() {
    for side in [-1i8, 1] {
        let mut w = at_fork(1);
        let f = forks::of(w.river.seed, 1).unwrap();
        let way = f.way(side);
        let (line, good, n) = way.find(0);
        *w.stores.get_mut(good) = 0;
        assert!(map::pick(&mut w, side), "no fork to pick");
        let found = run_to(&mut w, forks::find_x(&f) + 20.0, 20_000)
            .into_iter()
            .filter(|e| matches!(e, Event::Found { way: x } if *x == way))
            .count();
        assert_eq!(
            found,
            1,
            "the {} find came aboard {found} times",
            way.name()
        );
        assert!(
            w.log.iter().any(|l| l.text == line),
            "nothing in the log about the {} find",
            way.name()
        );
        assert!(
            w.stores.get(good) >= n / 2,
            "only {} {good:?} aboard after the find",
            w.stores.get(good)
        );
        // On past the island, nothing more is found.
        let again = run_to(&mut w, f.x1 + 300.0, 20_000)
            .into_iter()
            .filter(|e| matches!(e, Event::Found { .. }))
            .count();
        assert_eq!(again, 0, "found twice going {side}");
    }
}
