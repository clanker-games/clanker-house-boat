//! Tolls: the lock keeper, the bridge keeper, the ferryman and a keeper on one
//! way round most forks take dues priced by the hull's size. A toll never
//! holds the boat: a short purse is waved through.

use engine::prelude::*;
use house_boat::forks;
use house_boat::landmarks;
use house_boat::tolls::{self, Toll};
use house_boat::{Event, Tuning, World, map};

fn world(start: &str, seed: u64, coins: u32) -> World {
    let mut t = Tuning::default();
    t.day.weather = "clear".into();
    t.start = start.into();
    // No stops at the bank on the way, so each keeper comes in time.
    t.shore.auto = false;
    let mut w = World::new(seed, t);
    w.purse.coins = coins;
    w
}

/// Steps with no input, collecting each event with the step it came on.
fn run(w: &mut World, steps: u32) -> Vec<(u32, Event)> {
    let mut events = Vec::new();
    let mut all = Vec::new();
    for i in 0..steps {
        w.step(&Input::default(), &mut events);
        all.extend(events.drain(..).map(|e| (i, e)));
    }
    all
}

fn tolls_in(events: &[(u32, Event)]) -> Vec<bool> {
    events
        .iter()
        .filter_map(|(_, e)| match e {
            Event::Toll { paid } => Some(*paid),
            _ => None,
        })
        .collect()
}

#[test]
fn tolls_grow_with_the_hull_and_never_fall_below_the_least() {
    assert_eq!(tolls::price_for(Toll::Lock, 1), tolls::LEAST);
    assert_eq!(tolls::price_for(Toll::Lock, 100), 100);
    assert_eq!(tolls::price_for(Toll::Bridge, 100), 50);
    assert_eq!(tolls::price_for(Toll::Ferry, 15), 8);
    assert_eq!(tolls::price_for(Toll::Way, 100), 150);
    for kind in [Toll::Lock, Toll::Bridge, Toll::Ferry, Toll::Way] {
        assert!(tolls::price_for(kind, 120) > tolls::price_for(kind, 60));
    }
    let w = world("near3", 1, 0);
    assert_eq!(
        tolls::price(&w, Toll::Lock),
        tolls::price_for(Toll::Lock, w.boat.hull().count())
    );
}

#[test]
fn one_way_round_most_forks_has_a_keeper_but_not_the_first() {
    for seed in [1u32, 5, 99] {
        let mut sides = Vec::new();
        for n in 0..40 {
            let Some(f) = forks::of(seed, n) else {
                assert!(n % 2 == 0);
                continue;
            };
            let side = tolls::toll_side(seed, &f);
            if n == 1 {
                assert_eq!(side, None, "the first fork is free");
            } else {
                sides.push(side.expect("a toll way"));
            }
        }
        assert!(sides.contains(&-1) && sides.contains(&1), "seed {seed}");
    }
}

#[test]
fn the_lock_keeper_takes_dues_as_the_gates_open() {
    let mut w = world("near3", 1, 1000);
    let price = tolls::price(&w, Toll::Lock);
    let events = run(&mut w, 2600);
    assert!(
        events
            .iter()
            .any(|(_, e)| matches!(e, Event::LockOpened { n: 3 }))
    );
    assert_eq!(tolls_in(&events), vec![true]);
    assert_eq!(w.purse.coins, 1000 - price);
    assert_eq!(w.purse.tolls, price);
    assert_eq!(w.purse.spent, price);
    // The "-N" rises from the boat as it is paid.
    let mut w = world("near3", 1, 1000);
    let mut events = Vec::new();
    for _ in 0..2600 {
        w.step(&Input::default(), &mut events);
        if events.iter().any(|e| matches!(e, Event::Toll { .. })) {
            break;
        }
        events.clear();
    }
    assert!(w.purse.pops.iter().any(|p| p.paid && p.amount == price));
    let mut d = DrawList::default();
    w.draw(&mut d);
    assert!(d.tagged("coin_pop").count() > 0);
}

#[test]
fn a_short_purse_is_waved_through_and_the_boat_is_not_held() {
    let opened = |coins| {
        let mut w = world("near3", 1, coins);
        let events = run(&mut w, 2600);
        let at = events
            .iter()
            .find(|(_, e)| matches!(e, Event::LockOpened { n: 3 }))
            .map(|(i, _)| *i)
            .expect("the lock opened");
        (w, at, tolls_in(&events))
    };
    let (rich, rich_at, _) = opened(1000);
    let (poor, poor_at, paid) = opened(3);
    assert_eq!(poor_at, rich_at, "the toll held the boat");
    assert_eq!(paid, vec![false]);
    assert_eq!(poor.purse.coins, 3);
    assert_eq!(poor.purse.waived, 1);
    assert_eq!(poor.purse.tolls, 0);
    assert!((poor.boat.center().x - rich.boat.center().x).abs() < 1.0);
}

#[test]
fn the_bridge_keeper_and_the_ferryman_take_their_dues() {
    let mut w = world("near4", 1, 500);
    let price = tolls::price(&w, Toll::Bridge);
    let events = run(&mut w, 3000);
    assert_eq!(tolls_in(&events), vec![true], "the bridge");
    assert_eq!(w.purse.tolls, price);

    let mut w = world("near8", 1, 500);
    let price = tolls::price(&w, Toll::Ferry);
    let events = run(&mut w, 2600);
    assert!(
        events
            .iter()
            .any(|(_, e)| matches!(e, Event::FerryCrossed { n: 8 }))
    );
    assert_eq!(tolls_in(&events), vec![true], "the ferry");
    assert_eq!(w.purse.tolls, price);
}

/// Runs a fork's way picked on the map, returning the coins paid in tolls.
fn down_the_fork(n: u32, side: i8) -> (World, Vec<bool>) {
    let mut w = world(&format!("fork{n}"), 4, 1000);
    assert!(map::pick(&mut w, side), "no fork to pick");
    let f = forks::of(w.river.seed, n).unwrap();
    let mut events = Vec::new();
    let mut paid = Vec::new();
    for _ in 0..12000 {
        w.step(&Input::default(), &mut events);
        for e in events.drain(..) {
            if let Event::Toll { paid: p } = e {
                paid.push(p);
            }
        }
        if w.boat.center().x > f.x1 {
            break;
        }
    }
    assert!(w.boat.center().x > f.x1, "never got past the island");
    (w, paid)
}

#[test]
fn the_toll_way_round_a_fork_takes_a_toll_and_the_other_does_not() {
    let n = 3;
    let w = world(&format!("fork{n}"), 4, 0);
    let f = forks::of(w.river.seed, n).unwrap();
    let toll = tolls::toll_side(w.river.seed, &f).expect("a toll way");
    let price = tolls::price(&w, Toll::Way);

    let (w, paid) = down_the_fork(n, toll);
    assert_eq!(paid, vec![true]);
    assert_eq!(w.purse.tolls, price);
    assert_eq!(w.purse.way_toll, n + 1);

    let (w, paid) = down_the_fork(n, -toll);
    assert!(paid.is_empty(), "the free way took a toll");
    assert_eq!(w.purse.tolls, 0);
    assert!(landmarks::lap(n) == 0);
}

#[test]
fn the_save_keeps_the_tolls() {
    let mut w = world("near3", 1, 1000);
    run(&mut w, 2600);
    w.purse.waived = 2;
    let save = w.save().expect("a save");
    let back = World::load(1, w.tuning.clone(), &save).expect("it loads");
    assert_eq!(back.purse.tolls, w.purse.tolls);
    assert_eq!(back.purse.waived, 2);
    assert_eq!(back.purse.way_toll, w.purse.way_toll);
}
