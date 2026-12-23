//! Passengers and parcels: who waits on the quays, coming aboard with a bunk
//! or a crate for them, living aboard, and paying at their town; and that no
//! trip is ever lost.
use engine::prelude::*;
use house_boat::boat::Room;
use house_boat::fares::{self, Parcel, Place, Stage, Trade, What};
use house_boat::{BookPage, Event, Tuning, World, towns};

fn tuning(start: &str) -> Tuning {
    let mut t = Tuning::default();
    t.day.weather = "clear".into();
    t.start = start.into();
    t
}

fn world(seed: u64, start: &str) -> World {
    World::new(seed, tuning(start))
}

/// Steps with nobody at the helm until `done`, at most `most` steps.
fn until(
    w: &mut World,
    events: &mut Vec<Event>,
    most: u32,
    mut done: impl FnMut(&World) -> bool,
) -> bool {
    for _ in 0..most {
        if done(w) {
            return true;
        }
        w.step(&Input::NONE, events);
    }
    done(w)
}

fn boarded(w: &World) -> bool {
    w.fares.riders.iter().any(|r| r.stage == Stage::Aboard)
}

#[test]
fn no_two_who_wait_within_sixty_miles_share_a_name() {
    for seed in 1..40 {
        for first in (0..40).step_by(2) {
            let mut names = Vec::new();
            for n in (first..first + 32).step_by(2) {
                for o in fares::offers(seed, n) {
                    if let What::Rider { name, .. } = o.what {
                        assert!(!names.contains(&name), "seed {seed}, town {n}: twice");
                        names.push(name);
                    }
                }
            }
        }
    }
}

#[test]
fn every_quay_has_someone_and_something_waiting_for_towns_further_down() {
    for seed in 1..40 {
        let mut ids = Vec::new();
        for n in (0..60).step_by(2) {
            let here = towns::of(seed, n).expect("a town");
            let all = fares::offers(seed, n);
            assert!(all.iter().any(|o| o.is_rider()));
            assert!(all.iter().any(|o| !o.is_rider()));
            for o in &all {
                let there = towns::of(seed, o.to).expect("a town to go to");
                assert!(there.x > here.x, "a fare upstream");
                assert!((8..=90).contains(&o.pays), "pays {}", o.pays);
                assert!(!ids.contains(&o.id));
                ids.push(o.id);
            }
            // Nobody stands on anybody.
            for (i, a) in all.iter().enumerate() {
                for b in &all[i + 1..] {
                    assert!((a.along - b.along).abs() >= 10.0);
                }
            }
        }
        assert!(
            fares::offers(seed, 1).is_empty(),
            "no town after an odd one"
        );
    }
}

#[test]
fn a_passenger_and_a_parcel_come_aboard_live_there_and_pay_at_their_town() {
    let mut w = world(1, "fares0");
    let mut events = Vec::new();
    assert!(until(&mut w, &mut events, 4000, boarded), "nobody boarded");
    assert!(
        until(&mut w, &mut events, 2500, |w| w.moor.is_none()),
        "the boat never cast off"
    );
    assert!(events.iter().any(|e| matches!(e, Event::Boarded { .. })));
    assert!(events.iter().any(|e| matches!(e, Event::Loaded { .. })));
    // The parcels end up on crates, nobody's arms.
    assert!(
        until(&mut w, &mut events, 1200, |w| w
            .fares
            .loads
            .iter()
            .all(|l| l.place == Place::Crate)),
        "a parcel never got to its crate: {:?}",
        w.fares.loads
    );
    assert!(!w.fares.loads.is_empty());
    for l in &w.fares.loads {
        let c = w.boat.cell(l.spot.0, l.spot.1, l.spot.2).unwrap();
        assert_eq!(c.room, Room::Crate);
    }
    let r = w.fares.riders[0].clone();
    let before = w.fares.earned;
    // They sleep in their bunk, and are there till their town.
    let mut slept = false;
    assert!(
        until(&mut w, &mut events, 90_000, |w| {
            slept |= w.fares.riders.iter().any(|r| {
                let (f, c, y) = r.m.cell();
                r.m.job == house_boat::crew::Job::Sleep
                    && r.m.path.is_empty()
                    && w.boat.cell(f, c, y).is_some_and(|c| c.room == Room::Bunk)
            });
            w.fares.riders.iter().all(|x| x.offer != r.offer)
        }),
        "{} never got off",
        r.m.name()
    );
    assert!(slept, "no passenger slept in a bunk");
    assert!(w.fares.carried >= 1);
    assert!(w.fares.earned >= before + r.fare);
    assert!(events.iter().any(|e| matches!(e, Event::SetDown { .. })));
    assert!(w.crew.iter().all(|m| !m.guest));
    // Off at the town they were for, not another.
    let x = w.boat.center().x;
    let to = towns::of(w.river.seed, r.to).unwrap();
    assert!((x - to.x).abs() < 500.0, "set down {} from {}", x, to.x);
}

#[test]
fn passengers_never_do_the_crews_work() {
    use house_boat::crew::Job;
    let mut w = world(2, "fares0");
    let mut events = Vec::new();
    for _ in 0..16_000 {
        w.step(&Input::NONE, &mut events);
        for r in &w.fares.riders {
            assert!(
                !matches!(
                    r.m.job,
                    Job::Repair
                        | Job::Haul
                        | Job::Build
                        | Job::Fish
                        | Job::Harvest
                        | Job::Chore(_)
                        | Job::Stow
                ),
                "{} {}",
                r.m.name(),
                r.m.job.verb()
            );
        }
    }
    assert!(w.fares.carried + w.fares.riders.len() as u32 > 0);
}

#[test]
fn with_no_bunk_they_wait_and_the_crew_ask_for_one() {
    let mut w = world(1, "town0");
    let mut events = Vec::new();
    assert!(until(&mut w, &mut events, 4000, |w| w.moor.is_some()));
    assert!(until(&mut w, &mut events, 4000, |w| w.moor.is_none()));
    assert!(w.fares.riders.is_empty());
    assert!(w.log.iter().any(|l| l.text.contains("no guest bunk")));
    assert!(until(&mut w, &mut events, 5000, |w| w
        .asks
        .iter()
        .any(|a| a.why == house_boat::asks::Why::Guest)));
}

#[test]
fn told_to_leave_them_the_crew_do() {
    let mut w = world(1, "fares0");
    w.fares.no_riders = true;
    w.fares.no_loads = true;
    let mut events = Vec::new();
    for _ in 0..6000 {
        w.step(&Input::NONE, &mut events);
        assert!(w.fares.riders.is_empty() && w.fares.loads.is_empty());
    }
}

#[test]
fn a_town_drifted_past_is_the_next_one_on() {
    let mut w = world(1, "fares0");
    let mut events = Vec::new();
    assert!(until(&mut w, &mut events, 4000, boarded));
    assert!(until(&mut w, &mut events, 3000, |w| w.moor.is_none()));
    let to = w.fares.riders[0].to;
    let fare = w.fares.riders[0].fare;
    let town = towns::of(w.river.seed, to).unwrap();
    let x = town.quay().1 + 200.0;
    w.boat.pos.x += x - w.boat.center().x;
    w.boat.pos.y += w.river.center(x) - w.boat.center().y;
    w.step(&Input::NONE, &mut events);
    let r = &w.fares.riders[0];
    assert_eq!(r.to, to + 2);
    assert!(r.late);
    assert_eq!(r.fare, fare, "a late one still pays the fare");
    assert_eq!(r.tip(), 0);
    assert!(w.log.iter().any(|l| l.text.contains("has gone by")));
}

#[test]
fn a_taken_bunk_and_a_laden_crate_cannot_be_cleared() {
    let mut w = world(1, "fares0");
    let mut events = Vec::new();
    assert!(until(&mut w, &mut events, 4000, boarded));
    assert!(until(&mut w, &mut events, 3000, |w| {
        w.moor.is_none() && w.fares.loads.iter().all(|l| l.place == Place::Crate)
    }));
    let s = w.fares.loads[0].spot;
    assert!(w.fares.keeps(s));
    assert!(w.fares.on_crate(s).is_some());
    let n = w.boat.count(Room::Crate);
    w.build.floor = s.0;
    w.try_clear(s.1, s.2, &mut events);
    assert_eq!(w.boat.count(Room::Crate), n);
}

#[test]
fn a_trade_and_a_parcel_help_while_they_are_aboard() {
    let mut w = world(1, "fares0");
    let plain = w.help();
    let mut events = Vec::new();
    assert!(until(&mut w, &mut events, 4000, boarded));
    let k = w
        .fares
        .riders
        .iter()
        .position(|r| r.stage == Stage::Aboard)
        .unwrap();
    let mut with = |t: Trade| {
        w.fares.riders[k].trade = t;
        (
            w.help(),
            fares::green(&w),
            fares::haggle(&w, &w.crew[0], 20),
        )
    };
    assert!(with(Trade::Angler).0.fish > plain.fish);
    assert!(with(Trade::Carpenter).0.craft > plain.craft);
    assert!(with(Trade::Doctor).0.sleep > plain.sleep);
    assert!(with(Trade::Painter).0.awake > plain.awake);
    assert!(with(Trade::Fiddler).0.tune > plain.tune);
    assert!(with(Trade::Cook).0.meal > plain.meal);
    let (_, green, coins) = with(Trade::Gardener);
    assert!(green > 100);
    assert_eq!(coins, 20);
    assert_eq!(with(Trade::Merchant).2, 22);
}

#[test]
fn hens_lay_an_egg_each_morning() {
    let mut w = world(1, "fares0");
    let spot = fares::free_crates(&w)[0];
    w.fares.loads.push(fares::Load {
        offer: 9999,
        kind: Parcel::Hens,
        from: 0,
        to: 40,
        pays: 10,
        place: Place::Crate,
        spot,
        who: 0,
        late: false,
    });
    w.fares.no_loads = true;
    let mut events = Vec::new();
    for _ in 0..w.tuning.day.length * 2 {
        w.stores.food = w.stores.food.min(5);
        w.step(&Input::NONE, &mut events);
    }
    let eggs = events
        .iter()
        .filter(|e| matches!(e, Event::Egg { .. }))
        .count();
    assert_eq!(eggs, 2);
}

#[test]
fn a_save_keeps_them_and_an_old_one_loads_without() {
    let mut w = world(1, "fares0");
    let mut events = Vec::new();
    assert!(until(&mut w, &mut events, 4000, boarded));
    assert!(until(&mut w, &mut events, 3000, |w| w.moor.is_none()));
    let save = w.save().expect("a save");
    let back = World::load(1, w.tuning.clone(), &save).expect("it loads");
    assert_eq!(back.fares.loads.len(), w.fares.loads.len());
    assert_eq!(back.fares.riders.len(), w.fares.riders.len());
    assert_eq!(back.fares.earned, w.fares.earned);
}

#[test]
fn the_page_lists_them_and_its_choices_answer_a_tap() {
    let mut w = world(1, "fares0");
    let mut events = Vec::new();
    w.journal = true;
    w.page = BookPage::Fares;
    let mut d = DrawList::default();
    w.draw(&mut d);
    let waiting = fares::waiting(&w, 0).len();
    assert!(d.tagged("fares_line").count() >= waiting + 3);
    let screen = Rect::new(0.0, 0.0, 640.0, 360.0);
    let p = house_boat::fares_draw::panel(&w);
    assert!(screen.contains(p.center()) && p.y >= 0.0 && p.bottom() <= 360.0);
    for i in 0..2 {
        let at = house_boat::fares_draw::choice_rect(&w, i).center();
        let tap = Input {
            mouse_left: true,
            pointer: Some((at.x as i32, at.y as i32)),
            ..Input::NONE
        };
        w.step(&tap, &mut events);
        w.step(&Input::NONE, &mut events);
    }
    assert!(w.fares.no_riders && w.fares.no_loads);
    assert!(w.journal, "a tap on the page shut the book");
}

#[test]
fn names_and_trades_on_a_quay_differ() {
    for seed in 1..30 {
        for n in (0..40).step_by(2) {
            let riders: Vec<_> = fares::offers(seed, n)
                .into_iter()
                .filter_map(|o| match o.what {
                    What::Rider { trade, name, .. } => Some((trade, name)),
                    What::Parcel(_) => None,
                })
                .collect();
            for (i, a) in riders.iter().enumerate() {
                for b in &riders[i + 1..] {
                    assert!(a.0 != b.0 && a.1 != b.1);
                }
            }
        }
    }
}

#[test]
fn in_after_dark_the_boat_lies_at_the_quay_till_morning() {
    let mut w = world(1, "fares0");
    // Late in the evening, with a passenger and a parcel for the town ahead.
    let day = u64::from(w.tuning.day.length);
    w.tick += day * 14 / 24;
    let spot = fares::free_crates(&w)[0];
    w.fares.loads.push(fares::Load {
        offer: 9999,
        kind: Parcel::Clock,
        from: 0,
        to: 0,
        pays: 10,
        place: Place::Crate,
        spot,
        who: 0,
        late: false,
    });
    let mut events = Vec::new();
    assert!(until(&mut w, &mut events, 4000, |w| w.moor.is_some()));
    assert!(w.night() || w.clock().1 > 20.0, "{:?}", w.clock());
    assert!(until(&mut w, &mut events, 9000, |w| w.clock().1 >= 6.0
        && w.clock().1 < 12.0));
    assert!(w.moor.is_some(), "cast off in the night");
    assert!(until(&mut w, &mut events, 4000, |w| w.fares.delivered == 1));
    assert!(w.fares.loads.iter().all(|l| l.offer != 9999));
    // And it goes on its way.
    assert!(until(&mut w, &mut events, 8000, |w| w.moor.is_none()));
}

#[test]
fn a_night_slept_through_does_the_passengers_good_and_the_hens_lay() {
    let mut w = world(1, "fares0");
    let mut events = Vec::new();
    assert!(until(&mut w, &mut events, 4000, boarded));
    let (joy, laid) = (w.fares.riders[0].joy, w.fares.laid);
    w.fares.riders[0].m.rest = 0.1;
    let day = u64::from(w.tuning.day.length);
    w.tick += day * 14 / 24;
    w.sleep_till_dawn(&mut events);
    assert_eq!(w.fares.riders[0].m.rest, 1.0);
    assert!(w.fares.riders[0].joy > joy);
    w.step(&Input::NONE, &mut events);
    assert!(w.fares.laid > laid);
}

#[test]
fn a_full_boat_fits_the_page() {
    let mut w = world(1, "fares0");
    let mut events = Vec::new();
    assert!(until(&mut w, &mut events, 4000, boarded));
    assert!(until(&mut w, &mut events, 3000, |w| !w
        .fares
        .loads
        .is_empty()));
    let (r, l) = (w.fares.riders[0].clone(), w.fares.loads[0]);
    w.fares.riders = vec![r; 6];
    w.fares.loads = vec![l; 6];
    let p = house_boat::fares_draw::panel(&w);
    assert!(p.y >= 0.0 && p.bottom() <= 360.0, "{p:?}");
}

#[test]
fn a_goat_strays_about_the_deck_and_lies_down_at_night() {
    let mut w = world(1, "fares0");
    let spot = fares::free_crates(&w)[0];
    w.fares.loads.push(fares::Load {
        offer: 9999,
        kind: Parcel::Goat,
        from: 0,
        to: 8,
        pays: 10,
        place: Place::Crate,
        spot,
        who: 0,
        late: false,
    });
    let mut events = Vec::new();
    let mut spots = std::collections::BTreeSet::new();
    let mut lines = 0;
    for k in 0..14_400 {
        w.step(&Input::NONE, &mut events);
        lines += (w.log.iter())
            .filter(|l| l.tick == w.tick && l.text.contains("goat"))
            .filter(|l| !l.text.contains("takes on"))
            .count();
        if k % 400 == 0 {
            let mut d = DrawList::default();
            w.draw(&mut d);
            let at: Vec<Vec2> = (d.tagged("goat"))
                .filter_map(|c| match c.op {
                    Op::Sprite { pos, .. } => Some(pos + w.camera - w.boat.pos),
                    _ => None,
                })
                .collect();
            assert_eq!(at.len(), 1, "{k}");
            spots.insert((at[0].x as i32 / 8, at[0].y as i32 / 8));
            assert!(d.tagged("hay").count() > 0);
        }
    }
    assert!(spots.len() >= 4, "{spots:?}");
    assert_eq!(lines, 1, "one line a morning");
}

#[test]
fn left_alone_no_two_towns_in_a_row_are_missed_winter_or_not() {
    // Seeds that once went by three on end, with ice about and round a bend.
    let runs: Vec<_> = [3u64, 9]
        .into_iter()
        .map(|seed| {
            std::thread::spawn(move || {
                let mut w = World::new(
                    seed,
                    Tuning {
                        start: "fares0".into(),
                        ..Tuning::default()
                    },
                );
                let mut events = Vec::new();
                let mut stops = Vec::new();
                for _ in 0..240_000 {
                    events.clear();
                    w.step(&Input::NONE, &mut events);
                    let tied = events
                        .iter()
                        .any(|e| matches!(e, Event::Moored { tied: true, .. }));
                    if tied {
                        stops.extend(w.moor.and_then(|m| m.town));
                    }
                }
                (seed, stops)
            })
        })
        .collect();
    for r in runs {
        let (seed, stops) = r.join().unwrap();
        assert!(stops.len() >= 6, "seed {seed}: {stops:?}");
        for two in stops.windows(2) {
            assert!(two[1] - two[0] <= 4, "seed {seed}: {stops:?}");
        }
    }
}

#[test]
fn a_bunk_marked_out_at_the_quay_is_built_there_for_one_who_waits() {
    use house_boat::build::Tool;
    use house_boat::plans::Plan;
    for seed in [1, 2, 3, 7] {
        let mut w = world(seed, "town0");
        let mut events = Vec::new();
        assert!(
            until(&mut w, &mut events, 9000, |w| w.moor.is_some()),
            "seed {seed}: no stop"
        );
        assert_eq!(fares::free_bunks(&w), 0);
        let tool = Tool::Room(Room::Bunk);
        let free = (w.boat.cells.iter())
            .find(|c| c.floor == 0 && c.room == Room::Deck)
            .map(|c| c.spot())
            .expect("bare deck");
        w.stores.wood = 20;
        w.stores.scrap = 20;
        w.stores.cloth = 5;
        w.plan_ids += 1;
        let plan = Plan::new(w.plan_ids, tool, free, false, &w.tuning.build);
        w.plans.push(plan);
        let sailed = |w: &World| w.moor.is_none();
        let most = house_boat::moor::LONGEST + 600;
        assert!(
            until(&mut w, &mut events, most, |w| boarded(w) || sailed(w)),
            "seed {seed}: still at the quay"
        );
        assert!(boarded(&w), "seed {seed}: cast off without the passenger");
    }
}

#[test]
fn a_stop_begun_just_before_dark_goes_on_in_the_morning() {
    use house_boat::build::Tool;
    use house_boat::plans::Plan;
    for seed in [1, 2, 7] {
        let mut t = tuning("town0");
        t.day.start_hour = 19.3;
        let mut w = World::new(seed, t);
        let mut events = Vec::new();
        assert!(
            until(&mut w, &mut events, 3000, |w| w.moor.is_some()),
            "seed {seed}: no stop"
        );
        let free = (w.boat.cells.iter())
            .find(|c| c.floor == 0 && c.room == Room::Deck)
            .map(|c| c.spot())
            .expect("bare deck");
        w.stores.wood = 20;
        w.stores.scrap = 20;
        w.stores.cloth = 5;
        w.plan_ids += 1;
        let tool = Tool::Room(Room::Bunk);
        let plan = Plan::new(w.plan_ids, tool, free, false, &w.tuning.build);
        w.plans.push(plan);
        let sailed = |w: &World| w.moor.is_none();
        assert!(
            until(&mut w, &mut events, 16_000, |w| boarded(w) || sailed(w)),
            "seed {seed}: still at the quay"
        );
        assert!(boarded(&w), "seed {seed}: cast off without the passenger");
    }
}
