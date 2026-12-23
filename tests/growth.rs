//! The crew grow: practice brings levels, levels make them quicker, whoever is
//! best at a thing tends to do it, and time together makes friends.
use engine::prelude::*;
use house_boat::boat::Room;
use house_boat::chores::{self, Pastime};
use house_boat::crew::Job;
use house_boat::growth::{self, Bond, Close, LEVELS, Skill, Skills, TOP};
use house_boat::{BookPage, Event, Tuning, World};

fn world(seed: u64, start: &str) -> World {
    let mut t = Tuning::default();
    t.day.weather = "clear".into();
    t.start = start.into();
    World::new(seed, t)
}

fn run(w: &mut World, steps: u32) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..steps {
        w.step(&Input::NONE, &mut events);
    }
    events
}

#[test]
fn practice_brings_levels_one_after_another_to_the_top() {
    let mut s = Skills::default();
    assert!(s.none());
    assert_eq!(s.level(Skill::Fishing), 0);
    assert_eq!(s.best(), None);
    for (k, &need) in LEVELS.iter().enumerate() {
        s.0[Skill::Fishing as usize] = need - 1;
        assert_eq!(usize::from(s.level(Skill::Fishing)), k);
        assert!(s.along(Skill::Fishing) < 1.0);
        s.0[Skill::Fishing as usize] = need;
        assert_eq!(usize::from(s.level(Skill::Fishing)), k + 1);
    }
    assert_eq!(s.level(Skill::Fishing), TOP);
    assert_eq!(s.along(Skill::Fishing), 1.0);
    assert_eq!(s.best(), Some((Skill::Fishing, TOP)));
}

#[test]
fn an_idle_afternoon_teaches_the_crew_something_and_the_log_says_so() {
    let mut w = world(3, "homestead");
    let events = run(&mut w, 14_400 * 2);
    let grew = events
        .iter()
        .filter(|e| matches!(e, Event::Grew { .. }))
        .count();
    assert!(grew >= 3, "{grew} levels in two days");
    assert!(w.crew.iter().any(|m| !m.skills.none()));
}

#[test]
fn a_good_fisher_catches_more_in_the_same_time() {
    let caught = |practice: u32| {
        let mut w = world(4, "homestead");
        w.tuning.shore.auto = false;
        let mut fish = 0;
        for _ in 0..12_000 {
            w.stores.food = 10;
            for m in &mut w.crew {
                m.skills.0[Skill::Fishing as usize] = practice;
                m.food = 1.0;
                m.water = 1.0;
                m.rest = 0.9;
            }
            let mut events = Vec::new();
            w.step(&Input::NONE, &mut events);
            fish += events
                .iter()
                .filter(|e| matches!(e, Event::Fish { .. }))
                .count();
        }
        fish
    };
    let (new, old) = (caught(0), caught(LEVELS[4]));
    assert!(old > new, "a master caught {old}, a beginner {new}");
}

#[test]
fn whoever_is_best_at_the_rods_is_the_one_mostly_found_there() {
    let mut w = world(5, "homestead");
    w.tuning.shore.auto = false;
    let best = w.crew[1].id;
    w.crew[1].skills.0[Skill::Fishing as usize] = LEVELS[2];
    let mut steps = std::collections::BTreeMap::new();
    let mut events = Vec::new();
    for _ in 0..14_400 * 2 {
        w.stores.food = w.stores.food.min(15);
        w.step(&Input::NONE, &mut events);
        for m in w.crew.iter().filter(|m| m.job == Job::Fish) {
            *steps.entry(m.id).or_insert(0) += 1;
        }
    }
    let mine = steps.get(&best).copied().unwrap_or(0);
    assert!(
        steps.iter().all(|(&id, &n)| id == best || n < mine),
        "{best} is best but {steps:?}"
    );
}

#[test]
fn time_together_makes_friends_and_the_log_tells_it_once() {
    let mut w = world(6, "homestead");
    let mut told = 0;
    for _ in 0..12 {
        for e in run(&mut w, 14_400) {
            if let Event::Friends { a, b } = e {
                told += 1;
                assert!(a < b);
                assert!(growth::close(&w.growth.bonds, a, b) >= Close::Friends);
            }
        }
    }
    assert!(told >= 1, "nobody made friends in twelve days");
    let pairs = w
        .growth
        .bonds
        .iter()
        .filter(|b| b.close() >= Close::Friends)
        .count();
    assert!(told >= pairs);
    // Each pair is kept once.
    for (i, a) in w.growth.bonds.iter().enumerate() {
        assert!(a.a < a.b);
        assert!(
            w.growth.bonds[i + 1..]
                .iter()
                .all(|b| (a.a, a.b) != (b.a, b.b))
        );
    }
}

#[test]
fn they_sit_down_to_talk_and_the_bubbles_show_over_their_heads() {
    let (mut talks, mut bubbles) = (0, 0);
    for seed in 1..5 {
        let mut w = world(seed, "homestead");
        let mut events = Vec::new();
        for _ in 0..14_400 {
            w.stores.food = 20;
            w.step(&Input::NONE, &mut events);
            let talking = w
                .crew
                .iter()
                .any(|m| chores::listener(m, w.aboard()).is_some());
            if talking {
                talks += 1;
                if talks % 40 == 1 {
                    let mut d = DrawList::default();
                    w.draw(&mut d);
                    bubbles += usize::from(d.tagged("talk").next().is_some());
                }
            }
        }
    }
    assert!(talks > 600, "talked for {talks} steps");
    assert!(bubbles > 0);
    assert_eq!(Job::Pastime(Pastime::Chat).verb(), "having a chat");
}

#[test]
fn friends_work_faster_side_by_side() {
    let w = world(7, "homestead");
    let (mut a, mut b) = (w.crew[0].clone(), w.crew[1].clone());
    a.job = Job::Build;
    b.job = Job::Build;
    a.site = 3;
    b.site = 3;
    let friends = [Bond {
        a: a.id.min(b.id),
        b: a.id.max(b.id),
        points: 1_000_000,
    }];
    let others = [b];
    assert_eq!(growth::company(&a, &others, &[]), 0);
    assert!(growth::company(&a, &others, &friends) > 0);
    a.site = 4;
    assert_eq!(growth::company(&a, &others, &friends), 0);
}

#[test]
fn the_two_who_are_closest_are_the_ones_wed() {
    let mut w = world(8, "homestead");
    while w.crew.len() < 6 {
        w.add_crew();
    }
    let (a, b) = (w.crew[2].id, w.crew[4].id);
    w.growth.bonds.push(Bond {
        a,
        b,
        points: 1_000_000,
    });
    run(&mut w, 14_400);
    let wed = w.wedding.as_ref().expect("a wedding on a fine evening");
    let names = [w.crew[2].name(), w.crew[4].name()];
    assert!(names.contains(&wed.names.0.as_str()) && names.contains(&wed.names.1.as_str()));
}

#[test]
fn the_crew_page_shows_everyone_and_fits() {
    let mut w = world(9, "homestead");
    while w.crew.len() < 8 {
        w.add_crew();
    }
    for (k, m) in w.crew.iter_mut().enumerate() {
        m.skills.0 = [LEVELS[k % 5]; 7];
    }
    w.journal = true;
    w.page = BookPage::Crew;
    let mut d = DrawList::default();
    w.draw(&mut d);
    let p = house_boat::growth_draw::panel(&w);
    assert!(p.y >= 0.0 && p.bottom() <= 360.0, "{p:?}");
    assert!(d.tagged("crew_page").count() >= 16);
    assert!(d.tagged("crew_pip").count() >= 8 * 7 * 5);
}

#[test]
fn a_save_keeps_what_they_know_and_who_their_friends_are() {
    let mut w = world(10, "homestead");
    run(&mut w, 14_400 * 2);
    assert!(w.boat.count(Room::Fishing) > 0);
    let save = w.save().expect("a save");
    let back = World::load(10, w.tuning.clone(), &save).expect("it loads");
    assert_eq!(back.growth.bonds, w.growth.bonds);
    for (a, b) in back.crew.iter().zip(&w.crew) {
        assert_eq!(a.skills, b.skills);
    }
}

#[test]
fn everyone_has_a_bent_and_a_crew_of_seven_a_different_one_each() {
    let mut w = world(11, "homestead");
    while w.crew.len() < 7 {
        w.add_crew();
    }
    // As in a save from before there was such a thing.
    for m in &mut w.crew {
        m.knack = None;
    }
    run(&mut w, 60);
    let mut all: Vec<u8> = w.crew.iter().map(|m| growth::knack(m) as u8).collect();
    all.sort_unstable();
    all.dedup();
    assert_eq!(all.len(), 7);
}
