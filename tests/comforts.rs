//! The pieces built from plans: bought at a town, then built like any other;
//! the hens lay, the books teach, a bath rests, and flowers cheer.

use engine::prelude::*;
use house_boat::boat::Room;
use house_boat::build::{BAR, Refusal, Tool};
use house_boat::chores::{Chore, Pastime};
use house_boat::comforts::{self, PLANS};
use house_boat::crew::Job;
use house_boat::towns::{self, NoSale, Ware};
use house_boat::{Event, Tuning, World};

fn world(seed: u64, start: &str) -> World {
    World::new(
        seed,
        Tuning {
            start: start.into(),
            ..Tuning::default()
        },
    )
}

fn day(w: &mut World, days: f32, mut each: impl FnMut(&World, &[Event])) {
    let mut events = Vec::new();
    for _ in 0..(days * 14_400.0) as u32 {
        events.clear();
        w.step(&Input::NONE, &mut events);
        each(w, &events);
    }
}

#[test]
fn four_towns_in_a_row_sell_all_four_plans() {
    for seed in 1..40 {
        let mut had: Vec<Room> = (0..4).map(|k| comforts::at_town(seed, 2 * k)).collect();
        had.sort_by_key(|&r| r as u32);
        had.dedup();
        assert_eq!(had.len(), PLANS.len(), "seed {seed}: {had:?}");
    }
}

#[test]
fn a_piece_waits_for_its_plans_and_a_town_sells_them() {
    let mut w = world(1, "town0");
    let mut events = Vec::new();
    let plans = towns::of(w.river.seed, 0).unwrap().plans;
    let price = comforts::price(plans).unwrap();
    w.build.open = true;
    w.build.tool = BAR.iter().position(|&t| t == Tool::Room(plans)).unwrap();
    // Every free cell of deck refuses it, for want of the plans.
    let press = Input {
        a: true,
        ..Input::NONE
    };
    w.step(&press, &mut events);
    assert_eq!(w.build.refused.map(|r| r.0), Some(Refusal::Plans));
    assert!(w.plans.is_empty());
    w.build.open = false;
    for _ in 0..4000 {
        w.step(&Input::NONE, &mut events);
        if w.moor.is_some() {
            break;
        }
    }
    w.purse.coins = price - 1;
    let ware = Ware::Plans(plans);
    assert_eq!(
        towns::buy_ware(&mut w, ware, &mut events),
        Err(NoSale::Short)
    );
    w.purse.coins = price;
    assert_eq!(towns::buy_ware(&mut w, ware, &mut events), Ok(()));
    assert_eq!(w.purse.coins, 0);
    assert!(comforts::known(&w, plans));
    assert_eq!(
        towns::buy_ware(&mut w, ware, &mut events),
        Err(NoSale::Owned)
    );
    // Now it can be marked out.
    let spot = house_boat::build::best_spot(&w.boat, &w.river, Tool::Room(plans)).unwrap();
    w.build.open = true;
    w.build.floor = spot.0;
    w.build.cursor = (spot.1, spot.2);
    w.step(&Input::NONE, &mut events);
    w.step(&press, &mut events);
    assert_eq!(w.plans.len(), 1, "{:?}", w.build.refused);
    let save = w.save().unwrap();
    let back = World::load(1, w.tuning.clone(), &save).unwrap();
    assert!(comforts::known(&back, plans));
}

#[test]
fn the_hens_lay_and_someone_fetches_the_eggs() {
    let mut w = world(3, "comforts");
    let (mut fetched, mut eggs, mut out) = (0, 0, false);
    day(&mut w, 3.0, |w, events| {
        for e in events {
            fetched += u32::from(matches!(
                e,
                Event::Chore {
                    chore: Chore::Eggs,
                    ..
                }
            ));
            eggs += u32::from(matches!(e, Event::Egg { .. }));
        }
        if w.tick.is_multiple_of(900) {
            let mut d = DrawList::default();
            w.draw(&mut d);
            out |= d.tagged("hen").count() == 2;
        }
    });
    assert!(fetched >= 2 && eggs >= 1, "{fetched} fetched, {eggs} eggs");
    assert!(out, "no hens about the deck");
}

#[test]
fn a_soak_rests_them_and_shows() {
    let mut w = world(4, "comforts");
    let (mut soaked, mut rose, mut shown) = (0, 0.0, false);
    let mut before = [0.0f32; 64];
    day(&mut w, 4.0, |w, _| {
        for m in &w.crew {
            let k = m.id as usize % 64;
            if m.job == Job::Pastime(Pastime::Bath) && m.path.is_empty() {
                soaked += 1;
                rose += (m.rest - before[k]).max(0.0);
                if m.work == 200 {
                    let mut d = DrawList::default();
                    w.draw(&mut d);
                    shown |= d.tagged("bath").count() == 1 && d.tagged("steam").count() > 0;
                }
                let on = w.boat.cell(m.target.0, m.target.1, m.target.2);
                assert_eq!(on.unwrap().room, Room::Tub);
            }
            before[k] = m.rest;
        }
    });
    assert!(soaked > 600, "{soaked} steps in the bath");
    assert!(rose > 0.05, "rested by {rose}");
    assert!(shown);
}

#[test]
fn they_read_by_the_shelf_and_learn_from_it() {
    let mut w = world(5, "comforts");
    let (mut read, mut elsewhere) = (0, 0);
    day(&mut w, 4.0, |w, _| {
        for m in &w.crew {
            if m.job == Job::Pastime(Pastime::Read) && m.path.is_empty() {
                if comforts::shelf_by(&w.boat, m.cell()).is_some() {
                    read += 1;
                } else {
                    elsewhere += 1;
                }
            }
        }
    });
    assert!(
        read > 300,
        "{read} steps of reading by the shelf, {elsewhere} elsewhere"
    );
    // The lantern is by the shelf.
    assert_eq!(comforts::shelf_by(&w.boat, (0, 13, 4)), Some(true));
}

#[test]
fn flowers_lighten_the_day_but_only_so_far() {
    let mut w = world(1, "homestead");
    let none = w.help().awake;
    let deck: Vec<_> = (w.boat.cells.iter())
        .filter(|c| c.floor == 0 && c.room == Room::Deck)
        .map(|c| c.spot())
        .collect();
    let mut last = none;
    for (k, s) in deck.iter().take(5).enumerate() {
        w.boat.set_room(s.0, s.1, s.2, Room::Flowers);
        let now = w.help().awake;
        assert_eq!(now > last, k < 3, "box {k}");
        last = now;
    }
}

#[test]
fn the_foot_of_the_shop_page_fits_its_panel() {
    let mut w = world(1, "town0");
    let mut events = Vec::new();
    w.journal = true;
    w.page = house_boat::BookPage::Town;
    for pick in 0..house_boat::towns_draw::ROWS as u8 {
        w.purse.pick = pick;
        w.step(&Input::NONE, &mut events);
        let last = house_boat::towns_draw::row_rect(house_boat::towns_draw::ROWS - 1);
        let p = house_boat::towns_draw::panel();
        assert!(last.bottom() <= p.bottom() - 14.0);
        let mut d = DrawList::default();
        w.draw(&mut d);
        for c in d.tagged("town_foot") {
            if let Op::Text { text, .. } = &c.op {
                assert!(text.len() as f32 * 8.0 <= p.w - 12.0, "{text}");
            }
        }
    }
}
