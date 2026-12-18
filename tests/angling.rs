//! The angling match at the floating market: every fish caught aboard is
//! weighed against the market's best, and beating it wins a prize.

use engine::prelude::*;
use house_boat::angling;
use house_boat::fish::Kind;
use house_boat::stores::Good;
use house_boat::{Event, Tuning, World};

fn near_market() -> World {
    let mut t = Tuning::default();
    t.day.weather = "clear".into();
    t.start = "near2".into();
    World::new(4, t)
}

/// Steps with no input until `done` says so or `most` steps go by.
fn run(w: &mut World, most: u32, mut done: impl FnMut(&World, &[Event]) -> bool) -> Vec<Event> {
    let mut all = Vec::new();
    let mut events = Vec::new();
    for _ in 0..most {
        w.step(&Input::default(), &mut events);
        let stop = done(w, &events);
        all.append(&mut events);
        if stop {
            break;
        }
    }
    all
}

#[test]
fn the_market_opens_a_match_and_the_bell_ends_it_with_the_crew_fishing() {
    let mut w = near_market();
    run(&mut w, 30_000, |w, _| w.angling.is_some());
    let m = w.angling.clone().expect("no match at the market");
    assert!(m.rival.lb > 0.0 && m.rival.kind != Kind::Boot);
    assert!(
        w.log
            .iter()
            .any(|l| l.text.starts_with("An angling match is on")),
        "nothing in the log about the match"
    );
    let left = m.left(w.tick);
    let day = w.tuning.day.length as u64;
    assert!(left > day / 8 && left <= day / 4, "{left} steps of match");
    let events = run(&mut w, left as u32 + 10, |w, _| w.angling.is_none());
    assert!(w.angling.is_none(), "the match never ended");
    let over = events
        .iter()
        .filter(|e| matches!(e, Event::MatchOver { .. }))
        .count();
    assert_eq!(over, 1);
    assert!(
        w.log.iter().any(|l| l.text.starts_with("The market bell")),
        "no result in the log"
    );
}

#[test]
fn a_fish_heavier_than_the_rivals_wins_first_prize() {
    let mut w = near_market();
    run(&mut w, 30_000, |w, _| w.angling.is_some());
    let mut m = w.angling.clone().unwrap();
    // No luck from the crew in this test: only what is weighed here counts.
    m.ends = w.tick + 5;
    m.best = None;
    w.angling = Some(m.clone());
    *w.stores.get_mut(Good::Cloth) = 0;
    *w.stores.get_mut(Good::Scrap) = 0;
    angling::weigh(&mut w, Kind::Pike, m.rival.lb + 1.0, "");
    assert!(w.angling.as_ref().unwrap().winning());
    assert!(
        w.log.last().unwrap().text.starts_with("Your "),
        "{}",
        w.log.last().unwrap().text
    );
    // A smaller one after does not take its place.
    angling::weigh(&mut w, Kind::Perch, 0.1, "Mae");
    assert_eq!(
        w.angling.as_ref().unwrap().best.as_ref().unwrap().kind,
        Kind::Pike
    );
    let events = run(&mut w, 20, |w, _| w.angling.is_none());
    assert!(events.contains(&Event::MatchOver { won: true }));
    assert!(w.stores.get(Good::Cloth) >= 6, "no sailcloth");
    assert!(w.stores.get(Good::Scrap) >= 4, "no tools");
    assert_eq!(w.matches_won, 1);
}

#[test]
fn a_lighter_fish_comes_second_and_junk_is_not_weighed() {
    let mut w = near_market();
    run(&mut w, 30_000, |w, _| w.angling.is_some());
    let mut m = w.angling.clone().unwrap();
    m.ends = w.tick + 5;
    m.best = None;
    w.angling = Some(m.clone());
    angling::weigh(&mut w, Kind::Boot, 99.0, "");
    assert!(
        w.angling.as_ref().unwrap().best.is_none(),
        "a boot was weighed"
    );
    angling::weigh(&mut w, Kind::Minnow, m.rival.lb * 0.5, "Mae");
    assert!(!w.angling.as_ref().unwrap().winning());
    let cloth = w.stores.get(Good::Cloth);
    let events = run(&mut w, 20, |w, _| w.angling.is_none());
    assert!(events.contains(&Event::MatchOver { won: false }));
    assert!(
        w.log
            .iter()
            .any(|l| l.text.contains("Mae's") && l.text.contains("comes second")),
        "no second place for Mae"
    );
    assert!(w.stores.get(Good::Cloth) <= cloth);
    assert_eq!(w.matches_won, 0);
}

#[test]
fn a_match_and_the_forks_picked_are_kept_in_a_save() {
    let mut w = near_market();
    run(&mut w, 30_000, |w, _| w.angling.is_some());
    w.picks.push((3, 1));
    w.fork_found = 2;
    w.matches_won = 2;
    let save = Game::save(&w).expect("a save");
    let back = <World as Game>::load(4, w.tuning.clone(), &save).unwrap();
    assert_eq!(back.angling, w.angling);
    assert_eq!(back.picks, w.picks);
    assert_eq!(back.fork_found, 2);
    assert_eq!(back.matches_won, 2);
}
