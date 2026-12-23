//! What each of the crew would love, and how it comes true.

use engine::prelude::*;
use house_boat::boat::Room;
use house_boat::fish::Kind;
use house_boat::growth::{self, Skill};
use house_boat::wishes::{self, Open, Wish};
use house_boat::{BookPage, Event, Tuning, World};

fn world(seed: u64, start: &str) -> World {
    World::new(
        seed,
        Tuning {
            start: start.into(),
            ..Tuning::default()
        },
    )
}

fn run(w: &mut World, steps: u32) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..steps {
        w.step(&Input::NONE, &mut events);
    }
    events
}

/// Gives the first of the crew this wish, and nobody any other.
fn wishing(w: &mut World, wish: Wish) -> u32 {
    let who = w.crew[0].id;
    let day = w.clock().0;
    w.wishes.open = vec![Open { who, wish, day }];
    w.wishes.made = 1000;
    who
}

#[test]
fn a_wish_a_day_and_one_each() {
    let mut w = world(2, "homestead");
    let mut most = 0;
    for _ in 0..8 {
        let had = w.wishes.open.len() as u32 + w.wishes.granted;
        run(&mut w, 14_400);
        let now = w.wishes.open.len() as u32 + w.wishes.granted;
        assert!(now <= had + 1);
        let mut who: Vec<u32> = w.wishes.open.iter().map(|o| o.who).collect();
        who.dedup();
        assert_eq!(who.len(), w.wishes.open.len());
        most = most.max(who.len());
    }
    assert!(most >= 2, "{most} at once");
}

#[test]
fn a_piece_wished_for_grants_it_once_it_stands() {
    let mut w = world(1, "homestead");
    let who = wishing(&mut w, Wish::Piece(Room::Flowers));
    run(&mut w, 100);
    assert_eq!(w.wishes.granted, 0);
    let s = (w.boat.cells.iter())
        .find(|c| c.floor == 0 && c.room == Room::Deck)
        .unwrap()
        .spot();
    let slow = growth::pace(w.member(who).unwrap(), Skill::Trading);
    w.boat.set_room(s.0, s.1, s.2, Room::Flowers);
    let events = run(&mut w, 40);
    assert!(events.contains(&Event::Wished { who }));
    assert_eq!(w.wishes.granted, 1);
    assert_eq!(w.wishes.of(who), None);
    let m = w.member(who).unwrap();
    assert!(m.glad > 0);
    assert!(growth::pace(m, Skill::Trading) >= slow + wishes::SPRING);
    assert!(w.log.iter().any(|l| l.text.contains("wish has come true")));
    // And it wears off.
    w.crew[0].glad = 60;
    run(&mut w, 100);
    assert_eq!(w.crew[0].glad, 0);
}

#[test]
fn only_their_own_fish_will_do() {
    let mut w = world(1, "homestead");
    let who = wishing(&mut w, Wish::Fish(Kind::Pike));
    let other = w.crew[1].id;
    let mut events = Vec::new();
    wishes::caught(&mut w, other, Kind::Pike, &mut events);
    wishes::caught(&mut w, who, Kind::Perch, &mut events);
    assert_eq!(w.wishes.granted, 0);
    wishes::caught(&mut w, who, Kind::Pike, &mut events);
    assert_eq!(w.wishes.granted, 1);
}

#[test]
fn a_wish_shows_over_them_and_on_the_crews_page() {
    let mut w = world(1, "homestead");
    wishing(&mut w, Wish::Piece(Room::Tub));
    let mut thought = false;
    for _ in 0..14_400 {
        w.step(&Input::NONE, &mut Vec::new());
        if w.tick.is_multiple_of(100) {
            let mut d = DrawList::default();
            w.draw(&mut d);
            thought |= d.tagged("wish").count() > 5;
        }
    }
    assert!(thought);
    w.journal = true;
    w.page = BookPage::Crew;
    while w.crew.len() < 8 {
        w.add_crew();
    }
    let mut d = DrawList::default();
    w.draw(&mut d);
    let line = d.tagged("crew_wish").find_map(|c| match &c.op {
        Op::Text { text, .. } if !text.is_empty() => Some(text.to_string()),
        _ => None,
    });
    assert_eq!(line.as_deref(), Some("would love a bath aboard"));
    let p = house_boat::growth_draw::panel(&w);
    assert!(p.y >= 0.0 && p.bottom() <= 360.0);
}

#[test]
fn every_wish_fits_the_page_and_a_save_keeps_them() {
    let mut w = world(1, "homestead");
    let mut all = vec![
        Wish::Quiet,
        Wish::Upstairs,
        Wish::Guest,
        Wish::Fireworks,
        Wish::Paint,
    ];
    all.extend(house_boat::cooking::Dish::ALL.map(Wish::Dish));
    all.extend(Skill::ALL.map(|s| Wish::Skill(s, 1)));
    all.extend(Room::BUILDABLE.map(Wish::Piece));
    for wish in all {
        let words = wish.words(&w);
        assert!(words.len() <= 38, "{words}");
    }
    wishing(&mut w, Wish::Quiet);
    let save = w.save().unwrap();
    let back = World::load(1, w.tuning.clone(), &save).unwrap();
    assert_eq!(back.wishes, w.wishes);
}

#[test]
fn milestones_fit_the_bits_they_are_kept_in() {
    assert!(house_boat::milestones::ALL.len() <= 32);
}
