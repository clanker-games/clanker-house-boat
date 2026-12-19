//! Towns along the river: one after every other landmark, between the forks.
//! Each pays three times the going rate for two goods, one of them brought by
//! a way round the island before it. The crew sell as the boat drifts by the
//! quay, and the coins buy looks for the boat at the town's chandler.

use engine::prelude::*;
use house_boat::stores::{Good, caps};
use house_boat::towns::{self, Look, NoSale};
use house_boat::{BookPage, Event, Tuning, World, forks, landmarks};

fn at_town(n: u32) -> World {
    let mut t = Tuning::default();
    t.day.weather = "clear".into();
    t.start = format!("town{n}");
    // No stops at the bank on the way in, so the stores tell of the town.
    t.shore.auto = false;
    World::new(4, t)
}

/// Steps with no input until `done`, or `most` steps go by.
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
fn a_town_follows_every_other_landmark_between_the_forks() {
    for seed in [1u32, 7, 99] {
        for n in 0..30 {
            let t = towns::of(seed, n);
            assert_eq!(t.is_some(), n % 2 == 0, "landmark {n}");
            let Some(t) = t else { continue };
            let (_, a) = landmarks::at(n);
            let (_, b) = landmarks::at(n + 1);
            let (q0, q1) = t.quay();
            assert!(
                q0 > a && q1 < b,
                "town {n}'s quay lies between its landmarks"
            );
            assert!(
                forks::of(seed, n).is_none()
                    && n.checked_sub(1)
                        .and_then(|m| forks::of(seed, m))
                        .is_none_or(|f| f.span().1 < q0),
                "no island by town {n}'s quay"
            );
            assert_ne!(t.wants[0], t.wants[1]);
            assert!(
                t.stock[0] != t.stock[1] && t.stock[1] != t.stock[2] && t.stock[0] != t.stock[2]
            );
        }
        let names: Vec<&str> = (0..16)
            .filter_map(|k| towns::of(seed, k * 2))
            .map(|t| t.name)
            .collect();
        for (i, a) in names.iter().enumerate() {
            assert!(
                !names[i + 1..].contains(a),
                "{a} comes round again too soon"
            );
        }
    }
}

#[test]
fn one_good_a_town_wants_comes_down_a_way_round_the_island_before_it() {
    for seed in [1u32, 7, 99] {
        for n in (2..40).step_by(2) {
            let t = towns::of(seed, n).unwrap();
            let f = forks::of(seed, n - 1).unwrap();
            assert!(
                [f.up.good(), f.down.good()].contains(&t.wants[0]),
                "town {n} wants {:?}, fork brings {:?} and {:?}",
                t.wants[0],
                f.up,
                f.down
            );
        }
    }
}

#[test]
fn a_town_pays_three_times_the_going_rate_for_what_it_wants() {
    let t = towns::of(3, 4).unwrap();
    for g in Good::ALL {
        let rate = towns::price(g);
        if t.wants(g) {
            assert_eq!(t.pays(g), rate * 3);
            assert_eq!(t.sells(g), None, "it sells none of what it wants");
        } else {
            assert_eq!(t.pays(g), rate);
            assert_eq!(t.sells(g), Some(rate * 2));
        }
    }
}

#[test]
fn drifting_past_a_quay_the_crew_sell_what_it_wants_for_coins() {
    let mut w = at_town(2);
    let t = towns::of(w.river.seed, 2).unwrap();
    let c = caps(&w.boat);
    // Plenty of what the town wants, and the rest half full.
    for g in Good::ALL {
        *w.stores.get_mut(g) = if t.wants(g) { c.get(g) } else { c.get(g) / 2 };
    }
    let coins = w.purse.coins;
    // The crew fish and pick the planters as they go, so the stores fill
    // again: what tells of a sale of what the town wants is the log.
    let mut dear = false;
    let events = run(&mut w, 8000, |w| {
        dear |= w.log.iter().any(|l| l.text.ends_with("a good price."));
        w.boat.center().x > t.quay().1 + 10.0
    });
    assert!(
        w.boat.center().x > t.quay().1,
        "the boat drifted past the quay"
    );
    assert!(events.iter().any(|e| matches!(e, Event::Town { n: 2, .. })));
    let sold: u32 = events
        .iter()
        .filter_map(|e| match e {
            Event::Sold { coins } => Some(*coins),
            _ => None,
        })
        .sum();
    assert!(sold >= 30, "sold for {sold} coins");
    assert_eq!(
        w.purse.coins + w.purse.spent,
        coins + sold,
        "the coins are in the purse, less what the crew bought"
    );
    assert!(dear, "what the town wants went ashore");
    assert!(
        w.log
            .iter()
            .any(|l| l.text.starts_with("Sold ") && l.text.contains(t.name)),
        "the log says what was sold where"
    );
    // The boat came in close on the town's side.
    assert!(w.purse.seen > 2);
}

#[test]
fn the_crew_keep_back_what_they_need() {
    let mut w = at_town(2);
    let t = towns::of(w.river.seed, 2).unwrap();
    let c = caps(&w.boat);
    for g in Good::ALL {
        *w.stores.get_mut(g) = c.get(g) / 5;
    }
    let low = w.stores;
    run(&mut w, 8000, |w| w.boat.center().x > t.quay().1 + 10.0);
    // The stove and the repairs may use some up on the way; none is sold.
    for g in [Good::Wood, Good::Scrap, Good::Cloth] {
        assert!(
            !w.log
                .iter()
                .any(|l| l.text.starts_with("Sold ") && l.text.contains(&format!(" {} ", g.name()))),
            "{} sold below a fifth (had {})",
            g.name(),
            low.get(g)
        );
    }
}

#[test]
fn running_low_on_water_the_crew_buy_some_at_the_quay() {
    // A town that sells water: one that does not want it.
    let seed = at_town(0).river.seed;
    let n = (0..20)
        .step_by(2)
        .find(|&n| !towns::of(seed, n).unwrap().wants(Good::Water))
        .unwrap();
    let mut w = at_town(n);
    // Nothing floating down to fill the barrels before the quay.
    w.tuning.flotsam.gap = 1.0e9;
    w.flotsam.items.clear();
    let t = towns::of(w.river.seed, n).unwrap();
    *w.stores.get_mut(Good::Water) = 0;
    *w.stores.get_mut(Good::Food) = caps(&w.boat).get(Good::Food) / 2;
    w.purse.coins = 30;
    // The crew fish and pick the planters as they go, so the stores fill
    // again: what tells of a sale of what the town wants is the log.
    let mut dear = false;
    let events = run(&mut w, 8000, |w| {
        dear |= w.log.iter().any(|l| l.text.ends_with("a good price."));
        w.boat.center().x > t.quay().1 + 10.0
    });
    assert!(w.stores.get(Good::Water) > 0, "water came aboard");
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Restocked { good: Good::Water, n } if *n >= 2)),
        "water was bought at the quay"
    );
}

#[test]
fn a_look_is_bought_only_at_the_quay_and_only_with_the_coins() {
    let mut w = at_town(2);
    let t = towns::of(w.river.seed, 2).unwrap();
    let look = t.stock[0];
    let mut events = Vec::new();
    assert_eq!(towns::buy(&mut w, look, &mut events), Err(NoSale::NoTown));
    run(&mut w, 4000, |w| towns::here(w).is_some());
    w.purse.coins = look.price() - 1;
    assert_eq!(towns::buy(&mut w, look, &mut events), Err(NoSale::Short));
    w.purse.coins = look.price() + 5;
    assert_eq!(towns::buy(&mut w, look, &mut events), Ok(()));
    assert_eq!(w.purse.coins, 5);
    assert!(w.purse.has(look));
    assert_eq!(towns::buy(&mut w, look, &mut events), Err(NoSale::Owned));
    let not_here = Look::ALL
        .into_iter()
        .find(|l| !t.stock.contains(l))
        .unwrap();
    assert_eq!(
        towns::buy(&mut w, not_here, &mut events),
        Err(NoSale::NotStocked)
    );
    assert!(events.contains(&Event::Bought));
}

#[test]
fn the_last_paint_bought_is_the_one_on_and_an_old_one_goes_back_on_free() {
    let mut w = at_town(2);
    w.purse.looks = vec![Look::BluePaint, Look::Bell, Look::RedPaint];
    assert_eq!(w.purse.paint(), Some(Look::RedPaint));
    w.purse.looks.retain(|&l| l != Look::BluePaint);
    w.purse.looks.push(Look::BluePaint);
    assert_eq!(w.purse.paint(), Some(Look::BluePaint));
}

#[test]
fn on_the_town_page_a_press_of_a_buys_the_look_picked() {
    let mut w = at_town(2);
    let t = towns::of(w.river.seed, 2).unwrap();
    run(&mut w, 4000, |w| towns::here(w).is_some());
    w.purse.coins = 1000;
    press(
        &mut w,
        Input {
            shift: true,
            ..Input::default()
        },
    );
    assert!(w.journal);
    w.page = BookPage::Town;
    press(
        &mut w,
        Input {
            down: true,
            ..Input::default()
        },
    );
    assert_eq!(w.purse.pick, 1);
    let events = press(
        &mut w,
        Input {
            a: true,
            ..Input::default()
        },
    );
    assert!(w.journal, "a buy leaves the book open");
    assert!(w.purse.has(t.stock[1]), "the second look was bought");
    assert_eq!(w.purse.coins, 1000 - t.stock[1].price());
    assert!(events.contains(&Event::Bought));
    // A tap on the third row buys that one.
    let mut d = DrawList::default();
    w.draw(&mut d);
    assert!(
        d.tagged("shop_row").count() > 0,
        "the page shows the chandler's"
    );
    let c = house_boat::towns_draw::row_rect(2).center();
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
    assert!(w.purse.has(t.stock[2]));
}

#[test]
fn while_watched_the_crew_buy_one_look_a_town_and_keep_coins_back() {
    let mut w = at_town(2);
    let t = towns::of(w.river.seed, 2).unwrap();
    let cheapest = t.stock.iter().map(|l| l.price()).min().unwrap();
    w.purse.coins = cheapest + towns::KEEP_BACK + 100;
    w.idle = w.tuning.camera.watch_after;
    run(&mut w, 8000, |w| w.boat.center().x > t.quay().1 + 10.0);
    assert_eq!(w.purse.looks.len(), 1, "one look at one town");
    assert!(w.purse.coins >= towns::KEEP_BACK);
}

#[test]
fn the_crew_buy_a_look_even_when_there_is_always_something_to_sell() {
    let mut w = at_town(2);
    let t = towns::of(w.river.seed, 2).unwrap();
    let c = caps(&w.boat);
    for g in Good::ALL {
        *w.stores.get_mut(g) = c.get(g);
    }
    let dearest = t.stock.iter().map(|l| l.price()).max().unwrap();
    w.purse.coins = dearest + towns::KEEP_BACK;
    w.idle = w.tuning.camera.watch_after;
    run(&mut w, 8000, |w| w.boat.center().x > t.quay().1 + 10.0);
    assert_eq!(w.purse.looks.len(), 1, "a look was bought with full stores");
}

#[test]
fn the_looks_show_on_the_boat_and_the_coins_in_the_bar() {
    let mut w = at_town(2);
    w.purse.looks = vec![
        Look::Bell,
        Look::Vane,
        Look::Lanterns,
        Look::Swan,
        Look::GoldPaint,
    ];
    w.purse.coins = 42;
    let mut d = DrawList::default();
    w.draw(&mut d);
    for tag in ["bell", "vane", "paper_lantern", "swan", "trim", "hud_coins"] {
        assert!(d.tagged(tag).count() > 0, "no {tag} drawn");
    }
    let mut bare = at_town(2);
    bare.purse.coins = 0;
    let mut d = DrawList::default();
    bare.draw(&mut d);
    for tag in ["bell", "vane", "paper_lantern", "swan", "trim"] {
        assert_eq!(d.tagged(tag).count(), 0, "{tag} drawn before it was bought");
    }
}

#[test]
fn the_map_shows_the_towns_and_what_they_want() {
    let mut w = at_town(2);
    press(
        &mut w,
        Input {
            shift: true,
            ..Input::default()
        },
    );
    w.page = BookPage::Map;
    let mut d = DrawList::default();
    w.draw(&mut d);
    let t = towns::of(w.river.seed, 2).unwrap();
    let texts: Vec<String> = d
        .tagged("map_town")
        .filter_map(|c| match &c.op {
            Op::Text { text, .. } => Some(text.to_string()),
            _ => None,
        })
        .collect();
    assert!(
        texts.iter().any(|s| s == &t.name.to_uppercase()),
        "{texts:?}"
    );
}

#[test]
fn the_purse_and_the_looks_are_kept_in_a_save() {
    let mut w = at_town(2);
    w.purse.coins = 77;
    w.purse.looks = vec![Look::Swan, Look::GreenPaint];
    w.purse.seen = 3;
    let save = w.save().unwrap();
    let loaded = World::load(4, w.tuning.clone(), &save).expect("it loads");
    assert_eq!(loaded.purse.coins, 77);
    assert_eq!(loaded.purse.looks, vec![Look::Swan, Look::GreenPaint]);
    assert_eq!(loaded.purse.seen, 3);
}
