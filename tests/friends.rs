//! Old passengers: a letter after a good trip, read out by the lantern, another
//! ride later on, and a bed for one who would sooner stay.

use engine::prelude::*;
use house_boat::crew::Job;
use house_boat::fares::{self, Rider, Stage, Trade, What};
use house_boat::friends::{self, FOND};
use house_boat::towns;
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

fn until(
    w: &mut World,
    events: &mut Vec<Event>,
    steps: u32,
    done: impl Fn(&World) -> bool,
) -> bool {
    for _ in 0..steps {
        if done(w) {
            return true;
        }
        w.step(&Input::NONE, events);
    }
    done(w)
}

/// A passenger aboard for town `to`, who has had a trip `joy` good.
fn rider(w: &World, to: u32, joy: f32, trade: Trade) -> Rider {
    let mut m = house_boat::crew::new_member(fares::FIRST_ID + 9000, 3, 77, &w.boat);
    m.guest = true;
    Rider {
        offer: 9000,
        trade,
        from: 0,
        to,
        fare: 20,
        stage: Stage::Aboard,
        joy,
        late: false,
        m,
    }
}

#[test]
fn a_good_trip_is_remembered_and_a_poor_or_a_late_one_is_not() {
    let mut w = world(1, "fares0");
    let t = towns::of(w.river.seed, 2).unwrap();
    let mut r = rider(&w, 2, FOND - 0.1, Trade::Angler);
    friends::set_down(&mut w, &r, &t);
    assert!(w.friends.met.is_empty());
    r.joy = 0.9;
    r.late = true;
    friends::set_down(&mut w, &r, &t);
    assert!(w.friends.met.is_empty());
    r.late = false;
    friends::set_down(&mut w, &r, &t);
    let f = &w.friends.met[0];
    assert!(f.writes.is_some_and(|n| n > 2 && n % 2 == 0));
    // The letter comes before they do.
    assert!(f.again > f.writes);
    assert_eq!(f.trips, 1);
    friends::set_down(&mut w, &r, &t);
    assert_eq!(w.friends.met.len(), 1);
    assert_eq!(w.friends.met[0].trips, 2);
}

#[test]
fn a_letter_is_fetched_from_town_and_read_out_by_the_lantern() {
    let mut w = world(1, "fares0");
    let t = towns::of(w.river.seed, 0).unwrap();
    let r = rider(&w, 0, 0.9, Trade::Merchant);
    friends::set_down(&mut w, &r, &t);
    w.friends.met[0].writes = Some(0);
    w.friends.met[0].again = None;
    let mut events = Vec::new();
    assert!(until(&mut w, &mut events, 8000, |w| w.friends.came == 1));
    assert!(events.iter().any(|e| matches!(e, Event::Post { .. })));
    assert_eq!(w.friends.unread, 1);
    assert_eq!(w.friends.met[0].writes, None);
    assert!(until(&mut w, &mut events, 20_000, |w| w
        .friends
        .reader
        .is_some()));
    assert_eq!(w.friends.unread, 0);
    let (who, _) = w.friends.reader.unwrap();
    assert_eq!(w.member(who).unwrap().job, Job::Gather);
    let mut d = DrawList::default();
    w.draw(&mut d);
    assert!(d.tagged("letter").count() > 0);
    assert!(d.tagged("letter_sheet").count() > 2);
    // It is over after a while, and can be read again in the log.
    assert!(until(&mut w, &mut events, 2000, |w| w
        .friends
        .reader
        .is_none()));
    w.journal = true;
    w.page = BookPage::Log;
    let mut d = DrawList::default();
    w.draw(&mut d);
    let text = w.friends.letters[0].text.clone();
    assert!(text.len() > 20 && text.len() < 200, "{text}");
}

#[test]
fn an_old_passenger_waits_on_the_quay_again() {
    let mut w = world(1, "fares0");
    let t = towns::of(w.river.seed, 0).unwrap();
    let r = rider(&w, 0, 0.9, Trade::Doctor);
    friends::set_down(&mut w, &r, &t);
    w.friends.met[0].writes = None;
    assert!(
        fares::waiting(&w, 0)
            .iter()
            .all(|o| !matches!(o.what, What::Rider { look: 77, .. }))
    );
    w.friends.met[0].again = Some(0);
    let there = fares::waiting(&w, 0);
    assert!(matches!(
        there[0].what,
        What::Rider {
            look: 77,
            name: 3,
            trade: Trade::Doctor
        }
    ));
    let mut events = Vec::new();
    assert!(until(&mut w, &mut events, 6000, |w| w.friends.back == 1));
    assert!(w.log.iter().any(|l| l.text.contains("is back")));
    assert_eq!(w.friends.met[0].again, None);
    let r = w.fares.riders.iter().find(|r| r.m.look == 77).unwrap();
    assert!(r.joy >= 0.5);
}

#[test]
fn a_stranger_never_has_the_name_of_an_old_passenger() {
    let mut w = world(1, "fares0");
    let t = towns::of(w.river.seed, 0).unwrap();
    let names = |w: &World| -> Vec<u8> {
        (fares::waiting(w, 0).iter())
            .filter_map(|o| match o.what {
                What::Rider { name, .. } => Some(name),
                What::Parcel(_) => None,
            })
            .collect()
    };
    let first = names(&w)[0];
    let mut r = rider(&w, 0, 0.9, Trade::Doctor);
    r.m.name = first;
    friends::set_down(&mut w, &r, &t);
    assert_eq!(w.friends.met[0].name, first);
    assert!(!names(&w).contains(&first), "two of one name");
}

#[test]
fn one_who_came_back_stays_if_there_is_a_bed_and_only_then() {
    for beds in [false, true] {
        let mut w = world(1, "fares0");
        let t = towns::of(w.river.seed, 0).unwrap();
        let r = rider(&w, 0, 0.9, Trade::Cook);
        friends::set_down(&mut w, &r, &t);
        w.friends.met[0].writes = None;
        w.friends.met[0].again = None;
        w.fares.riders.push(r);
        while w.crew.len() < w.crew_room() {
            w.add_crew();
        }
        if beds {
            w.crew.pop();
        }
        let full = w.crew.len();
        let coins = w.purse.earned;
        let mut events = Vec::new();
        assert!(until(&mut w, &mut events, 6000, |w| w
            .fares
            .riders
            .iter()
            .all(|r| r.offer != 9000)));
        assert!(w.purse.earned >= coins + 20, "the fare is paid either way");
        if beds {
            assert_eq!(w.crew.len(), full + 1);
            let m = w.crew.last().unwrap();
            assert_eq!(m.name(), fares::GUESTS[3]);
            assert!(!m.guest);
            assert_eq!(
                house_boat::growth::knack(m),
                house_boat::growth::Skill::Cooking
            );
            assert!(m.skills.level(house_boat::growth::Skill::Cooking) >= 2);
            assert_eq!(w.friends.stayed, 1);
            assert!(w.friends.met.is_empty());
        } else {
            assert_eq!(w.crew.len(), full);
            assert_eq!(w.friends.stayed, 0);
            assert_eq!(w.friends.met[0].trips, 2);
        }
        for _ in 0..3000 {
            w.step(&Input::NONE, &mut events);
        }
        w.check_invariants().unwrap();
    }
}

#[test]
fn a_save_keeps_old_passengers_and_letters() {
    let mut w = world(1, "fares0");
    let t = towns::of(w.river.seed, 0).unwrap();
    let r = rider(&w, 0, 0.9, Trade::Teacher);
    friends::set_down(&mut w, &r, &t);
    let save = w.save().expect("a save");
    let back = World::load(1, w.tuning.clone(), &save).expect("it loads");
    assert_eq!(back.friends, w.friends);
}

#[test]
fn a_long_voyage_with_bunks_brings_letters() {
    let mut w = world(5, "fares0");
    let mut events = Vec::new();
    assert!(
        until(&mut w, &mut events, 240_000, |w| w.friends.came >= 2),
        "{} letters by mile {:.0}",
        w.friends.came,
        w.mile()
    );
}

#[test]
fn nobody_on_the_quay_turns_into_the_next_old_passenger() {
    // Two old passengers wait at once: once the first has come aboard, the
    // others on the quay are who they were.
    let names = |w: &World, n: u32| -> Vec<(u32, u8, u32)> {
        (fares::waiting(w, n).iter())
            .filter_map(|o| match o.what {
                What::Rider { name, look, .. } => Some((o.id, name, look)),
                What::Parcel(_) => None,
            })
            .collect()
    };
    let mut seen = 0;
    for seed in 1..30 {
        let mut w = world(seed, "fares0");
        if names(&w, 0).len() < 2 {
            continue;
        }
        let t = towns::of(w.river.seed, 0).unwrap();
        for (name, look) in [(40, 1), (41, 2)] {
            let mut r = rider(&w, 0, 0.9, Trade::Doctor);
            (r.m.name, r.m.look) = (name, look);
            friends::set_down(&mut w, &r, &t);
        }
        for f in &mut w.friends.met {
            f.again = Some(0);
        }
        let mut last = names(&w, 0);
        let mut events = Vec::new();
        for _ in 0..4000 {
            w.step(&Input::NONE, &mut events);
            let now = names(&w, 0);
            for (id, name, look) in &now {
                let was = last.iter().find(|l| l.0 == *id);
                assert_eq!(was, Some(&(*id, *name, *look)), "seed {seed}");
            }
            last = now;
        }
        seen += u32::from(w.friends.back > 0);
    }
    assert!(seen > 3, "only {seen} came back");
}
