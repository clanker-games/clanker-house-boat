//! More to buy at the towns: the shipwright's fittings in three grades, a
//! supper from the cookshop and boxes of fireworks that go up from the deck
//! the next fine night. The watched crew buy them too, one of each a town.

use engine::prelude::*;
use house_boat::stores::caps;
use house_boat::towns::{self, Fitting, NoSale, Ware};
use house_boat::{BookPage, Event, Tuning, World};

fn at_town(n: u32) -> World {
    let mut t = Tuning::default();
    t.day.weather = "clear".into();
    t.start = format!("town{n}");
    World::new(4, t)
}

fn run(w: &mut World, most: u32, mut done: impl FnMut(&World) -> bool) -> Vec<Event> {
    let mut all = Vec::new();
    let mut events = Vec::new();
    for _ in 0..most {
        w.step(&Input::default(), &mut events);
        all.append(&mut events);
        if done(w) {
            break;
        }
    }
    all
}

fn at_quay(n: u32) -> World {
    let mut w = at_town(n);
    run(&mut w, 4000, |w| towns::here(w).is_some());
    assert!(towns::here(&w).is_some(), "the boat reached the quay");
    w
}

fn press(w: &mut World, input: Input) -> Vec<Event> {
    let mut events = Vec::new();
    w.step(&input, &mut events);
    w.step(
        &Input {
            pointer: input.pointer,
            ..Input::default()
        },
        &mut events,
    );
    events
}

#[test]
fn every_town_has_two_fittings_a_supper_and_fireworks() {
    let mut seen = Vec::new();
    for seed in [1u32, 4, 7, 99] {
        for n in (0..40).step_by(2) {
            let t = towns::of(seed, n).unwrap();
            assert_ne!(t.fits[0], t.fits[1], "town {n} of seed {seed}");
            let wares = t.wares();
            assert_eq!(wares.len(), house_boat::towns_draw::ROWS);
            assert!(wares.contains(&Ware::Supper) && wares.contains(&Ware::Fireworks));
            seen.extend(t.fits);
        }
    }
    for f in Fitting::ALL {
        assert!(seen.contains(&f), "{f:?} is sold somewhere");
        assert!(f.price(1) < f.price(2) && f.price(2) < f.price(3));
    }
}

#[test]
fn a_fitting_goes_in_grade_by_grade_dearer_each_time() {
    let mut w = at_quay(2);
    let t = towns::here(&w).unwrap();
    let f = t.fits[0];
    let mut events = Vec::new();
    w.purse.coins = f.price(1) - 1;
    assert_eq!(
        towns::buy_ware(&mut w, Ware::Fit(f), &mut events),
        Err(NoSale::Short)
    );
    w.purse.coins = 5000;
    for g in 1..=towns::TOP_GRADE {
        let before = w.purse.coins;
        assert_eq!(towns::buy_ware(&mut w, Ware::Fit(f), &mut events), Ok(()));
        assert_eq!(w.purse.grade(f), g);
        assert_eq!(before - w.purse.coins, f.price(g));
    }
    assert_eq!(
        towns::buy_ware(&mut w, Ware::Fit(f), &mut events),
        Err(NoSale::Owned),
        "no fourth grade"
    );
    let other = Fitting::ALL
        .into_iter()
        .find(|x| !t.fits.contains(x))
        .unwrap();
    assert_eq!(
        towns::buy_ware(&mut w, Ware::Fit(other), &mut events),
        Err(NoSale::NotStocked)
    );
    assert_eq!(w.purse.spent, 5000 - w.purse.coins);
    assert!(events.contains(&Event::Bought));
}

#[test]
fn longer_ropes_reach_further() {
    let mut w = at_town(2);
    let plain = w.reach();
    w.purse.fitted = vec![Fitting::Ropes];
    let one = w.reach();
    w.purse.fitted = vec![Fitting::Ropes; 3];
    let three = w.reach();
    assert!(plain < one && one < three, "{plain} {one} {three}");
    assert!((three / plain - 1.45).abs() < 0.01);
}

/// The leaks a storm springs in a crewless hull over `steps`, with `copper`.
fn storm_leaks(copper: u8) -> u32 {
    let mut t = Tuning::default();
    t.day.weather = "storm".into();
    t.day.storm_every = 40;
    t.start = "homestead".into();
    let mut w = World::new(4, t);
    w.crew.clear();
    w.purse.fitted = vec![Fitting::Copper; usize::from(copper)];
    let mut leaks = 0;
    let mut events = Vec::new();
    for _ in 0..1600 {
        let before = w.boat.leaks();
        w.step(&Input::default(), &mut events);
        leaks += w.boat.leaks().saturating_sub(before);
        // Mend at once, so no cell runs up to its most.
        for c in &mut w.boat.cells {
            c.leak = 0;
        }
    }
    leaks
}

#[test]
fn copper_keeps_most_storm_waves_from_springing_a_leak() {
    let plain = storm_leaks(0);
    let full = storm_leaks(3);
    assert!(plain >= 30, "a storm sprang {plain} leaks");
    assert!(full * 2 < plain, "copper: {full} leaks to {plain}");
}

/// The water rain puts in the barrels of the homestead over `steps`, with canvas.
fn rain_water(canvas: u8) -> u32 {
    let mut t = Tuning::default();
    t.day.weather = "rain".into();
    t.start = "homestead".into();
    let mut w = World::new(4, t);
    w.crew.clear();
    w.stores.water = 0;
    w.purse.fitted = vec![Fitting::Canvas; usize::from(canvas)];
    let mut got = 0;
    let mut events = Vec::new();
    for _ in 0..3000 {
        let before = w.stores.water;
        w.step(&Input::default(), &mut events);
        got += w.stores.water.saturating_sub(before);
        w.stores.water = 0;
    }
    got
}

#[test]
fn rain_canvas_fills_the_barrels_faster() {
    let plain = rain_water(0);
    let full = rain_water(3);
    assert!(plain > 0);
    assert!(full >= plain * 15 / 10, "canvas: {full} to {plain}");
}

/// The fish the crew catch in `steps` with `tackle`, food kept low so they fish.
fn crew_catch(tackle: u8) -> u32 {
    let mut t = Tuning::default();
    t.day.weather = "clear".into();
    t.start = "homestead".into();
    let mut w = World::new(4, t);
    w.purse.fitted = vec![Fitting::Tackle; usize::from(tackle)];
    let mut fish = 0;
    let mut events = Vec::new();
    for _ in 0..12000 {
        w.step(&Input::default(), &mut events);
        fish += events
            .drain(..)
            .filter(|e| matches!(e, Event::Fish { .. }))
            .count() as u32;
        w.stores.food = 2;
    }
    fish
}

#[test]
fn better_tackle_brings_the_crew_more_fish() {
    let plain = crew_catch(0);
    let full = crew_catch(3);
    assert!(plain > 0, "the crew fished");
    assert!(full * 10 >= plain * 15, "tackle: {full} fish to {plain}");
}

#[test]
fn a_supper_feeds_and_rests_the_crew_once_a_town() {
    let mut w = at_quay(2);
    for m in &mut w.crew {
        m.food = 0.2;
        m.water = 0.3;
        m.rest = 0.4;
    }
    let price = towns::supper_price(w.crew.len());
    w.purse.coins = price * 3;
    let mut events = Vec::new();
    assert_eq!(towns::buy_ware(&mut w, Ware::Supper, &mut events), Ok(()));
    assert_eq!(w.purse.coins, price * 2);
    for m in &w.crew {
        assert_eq!((m.food, m.water), (1.0, 1.0));
        assert!(m.rest > 0.55);
    }
    assert_eq!(
        towns::buy_ware(&mut w, Ware::Supper, &mut events),
        Err(NoSale::Owned),
        "one supper a town"
    );
    assert!(w.log.iter().any(|l| l.text.contains("cookshop")));
}

#[test]
fn fireworks_go_up_from_the_deck_on_the_next_fine_night() {
    let mut w = at_quay(2);
    w.purse.coins = 1000;
    let mut events = Vec::new();
    assert_eq!(
        towns::buy_ware(&mut w, Ware::Fireworks, &mut events),
        Ok(())
    );
    assert_eq!(w.purse.boxes, 1);
    assert_eq!(
        towns::buy_ware(&mut w, Ware::Fireworks, &mut events),
        Err(NoSale::Owned),
        "one box a town"
    );
    // Not by day.
    run(&mut w, 300, |_| false);
    assert_eq!(w.purse.boxes, 1);
    assert!(w.purse.show.is_none());

    let mut t = Tuning::default();
    t.day.weather = "clear".into();
    t.day.start_hour = 21.5;
    t.start = "homestead".into();
    let mut w = World::new(4, t);
    w.purse.boxes = 1;
    let events = run(&mut w, 5, |_| false);
    assert!(events.contains(&Event::Fireworks));
    assert_eq!((w.purse.boxes, w.purse.shows), (0, 1));
    let mut seen = 0;
    for i in 0..towns::SHOW as u32 + 20 {
        run(&mut w, 1, |_| false);
        if i % 15 == 0 {
            let mut d = DrawList::default();
            w.draw(&mut d);
            seen += d.tagged("deck_firework").count();
        }
    }
    assert!(seen > 30, "only {seen} sparks");
    assert!(w.purse.show.is_none(), "the show ends after an hour");

    // In the rain the box waits.
    let mut t = Tuning::default();
    t.day.weather = "rain".into();
    t.day.start_hour = 21.5;
    t.start = "homestead".into();
    let mut w = World::new(4, t);
    w.purse.boxes = 1;
    run(&mut w, 200, |_| false);
    assert_eq!(w.purse.boxes, 1, "no fireworks in the rain");
}

#[test]
fn while_watched_the_crew_buy_one_of_each_kind_a_town() {
    let mut w = at_town(2);
    let t = towns::of(w.river.seed, 2).unwrap();
    w.purse.coins = 3000;
    w.idle = w.tuning.camera.watch_after;
    let events = run(&mut w, 8000, |w| w.boat.center().x > t.quay().1 + 10.0);
    assert!(w.boat.center().x > t.quay().1);
    assert_eq!(w.purse.looks.len(), 1, "a look");
    assert_eq!(w.purse.fitted.len(), 1, "a fitting");
    assert_eq!(w.purse.supper_at, 3, "a supper");
    assert_eq!(w.purse.boxes, 1, "a box of fireworks");
    let bought = events.iter().filter(|e| **e == Event::Bought).count();
    assert_eq!(bought, 4);
    // The fitting was the cheaper of the shipwright's two.
    let cheap = t.fits.iter().map(|f| f.price(1)).min().unwrap();
    assert_eq!(w.purse.fitted[0].price(1), cheap);
}

#[test]
fn the_crew_keep_coins_back_before_a_treat() {
    let mut w = at_town(2);
    let t = towns::of(w.river.seed, 2).unwrap();
    // Every look and fitting on board already, and a few coins.
    w.purse.looks = towns::Look::ALL.to_vec();
    w.purse.fitted = Fitting::ALL.into_iter().flat_map(|f| [f; 3]).collect();
    w.purse.coins = towns::TREAT_BACK + 10;
    // Stores half full, so nothing is sold.
    let c = caps(&w.boat);
    for g in house_boat::stores::Good::ALL {
        *w.stores.get_mut(g) = c.get(g) / 3;
    }
    w.idle = w.tuning.camera.watch_after;
    let mut events = Vec::new();
    let mut treats = 0;
    while w.boat.center().x < t.quay().1 + 10.0 {
        w.step(&Input::default(), &mut events);
        for e in events.drain(..) {
            if e == Event::Bought {
                treats += 1;
                assert!(
                    w.purse.coins >= towns::TREAT_BACK,
                    "a treat left {} coins",
                    w.purse.coins
                );
            }
        }
    }
    assert_eq!(w.purse.boxes, 0, "fireworks want twice their price spare");
    assert!(treats <= 1);
}

#[test]
fn the_town_page_lists_seven_wares_and_a_tap_on_a_fitting_buys_it() {
    let mut w = at_quay(2);
    let t = towns::here(&w).unwrap();
    w.purse.coins = 2000;
    press(
        &mut w,
        Input {
            shift: true,
            ..Input::default()
        },
    );
    w.page = BookPage::Town;
    let mut d = DrawList::default();
    w.draw(&mut d);
    let mut rows: Vec<u32> = d
        .tagged("shop_price")
        .filter_map(|c| c.tag.map(|t| t.id))
        .collect();
    rows.dedup();
    assert_eq!(rows, (0..7).collect::<Vec<u32>>());
    let c = house_boat::towns_draw::row_rect(3).center();
    let p = Some((c.x as i32, c.y as i32));
    press(
        &mut w,
        Input {
            pointer: p,
            ..Input::default()
        },
    );
    press(
        &mut w,
        Input {
            mouse_left: true,
            pointer: p,
            ..Input::default()
        },
    );
    assert_eq!(w.purse.grade(t.fits[0]), 1, "the first fitting went in");
    // Up from the top row goes round to the fireworks at the bottom.
    w.purse.pick = 0;
    press(
        &mut w,
        Input {
            up: true,
            ..Input::default()
        },
    );
    assert_eq!(usize::from(w.purse.pick), house_boat::towns_draw::ROWS - 1);
}

#[test]
fn copper_shows_on_the_hull_and_a_save_keeps_the_fittings_and_boxes() {
    let mut w = at_town(2);
    let mut d = DrawList::default();
    w.draw(&mut d);
    assert_eq!(d.tagged("copper").count(), 0);
    w.purse.fitted = vec![Fitting::Copper, Fitting::Tackle, Fitting::Copper];
    w.purse.boxes = 2;
    w.purse.supper_at = 3;
    w.purse.spent = 777;
    let mut d = DrawList::default();
    w.draw(&mut d);
    assert!(d.tagged("copper").count() > 4);
    let save = w.save().expect("a save");
    let loaded = World::load(4, w.tuning.clone(), &save).expect("it loads");
    assert_eq!(loaded.purse, w.purse);
}
