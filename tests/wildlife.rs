//! Life along the river: over a voyage left alone, ducks, deer, sheep, a
//! jumping fish, birds overhead, fireflies, the moon on the water, and folk on
//! the banks (anglers, people waving, children running along) each show on
//! screen at some point.

use engine::prelude::*;
use house_boat::{Tuning, World};

#[test]
fn a_voyage_shows_ducks_deer_sheep_fish_birds_fireflies_the_moon_folk_otters_and_kingfishers() {
    // Clear skies, so the folk in town are out whichever day the boat gets
    // there.
    let mut t = Tuning::default();
    t.day.weather = "clear".into();
    let mut w = World::new(3, t);
    let mut events = Vec::new();
    let kinds = [
        "duck",
        "deer",
        "sheep",
        "fish_jump",
        "fish_ring",
        "bird",
        "firefly",
        "moon_glint",
        "angler",
        "waver",
        "child",
        "otter",
        "otter_rings",
        "kingfisher",
        "branch",
    ];
    let mut seen = [0u32; 15];
    for step in 0..50_000u32 {
        w.step(&Input::default(), &mut events);
        events.clear();
        if step % 30 == 0 {
            let mut d = DrawList::default();
            w.draw(&mut d);
            for (k, kind) in kinds.iter().enumerate() {
                if d.tagged(kind).next().is_some() {
                    seen[k] += 1;
                }
            }
        }
    }
    for (k, kind) in kinds.iter().enumerate() {
        assert!(
            seen[k] > 0,
            "no {kind} was drawn in a 50,000-step voyage: {seen:?}"
        );
    }
    println!(
        "frames with each: {:?}",
        kinds.iter().zip(seen).collect::<Vec<_>>()
    );
}

/// Children on a town bank run along beside the boat as it passes, so they are
/// drawn further downstream from one look to the next.
#[test]
fn children_run_along_the_bank_beside_the_boat() {
    let mut ran = false;
    for seed in 1..=4 {
        // No stops at the bank, so the town comes in time.
        let mut t = Tuning::default();
        t.shore.auto = false;
        let mut w = World::new(seed, t);
        let mut events = Vec::new();
        let mut last: Option<f32> = None;
        for step in 0..45_000u32 {
            w.step(&Input::default(), &mut events);
            events.clear();
            if step % 20 != 0 {
                continue;
            }
            let mut d = DrawList::default();
            w.draw(&mut d);
            let xs: Vec<f32> = d
                .tagged("child")
                .filter_map(|c| match c.op {
                    Op::Circle { center, .. } => Some(center.x),
                    _ => None,
                })
                .collect();
            let lead = xs.iter().copied().fold(f32::MIN, f32::max);
            if xs.is_empty() {
                last = None;
                continue;
            }
            if let Some(before) = last
                && lead > before + 3.0
            {
                ran = true;
            }
            last = Some(lead);
        }
        if ran {
            break;
        }
    }
    assert!(ran, "no children ran along the bank");
}

/// How many frames over `steps` show a balloon, looked at every 60 steps.
fn balloon_frames(seed: u64, start_hour: f32, weather: &str, steps: u32) -> u32 {
    let mut t = Tuning::default();
    t.day.weather = weather.into();
    t.day.start_hour = start_hour;
    let mut w = World::new(seed, t);
    let mut events = Vec::new();
    let mut seen = 0;
    for i in 0..steps {
        w.step(&Input::default(), &mut events);
        if i % 60 == 0 {
            let mut d = DrawList::default();
            w.draw(&mut d);
            if d.tagged("balloon").count() > 0 {
                assert!(d.tagged("balloon_shadow").count() > 0);
                seen += 1;
            }
        }
    }
    seen
}

#[test]
fn a_balloon_drifts_over_on_some_fine_days_and_never_at_night_or_in_winter() {
    let summer: u32 = (1..=6).map(|s| balloon_frames(s, 8.0, "clear", 6000)).sum();
    assert!(summer > 0, "no balloon over six fine mornings");
    let night: u32 = (1..=3)
        .map(|s| balloon_frames(s, 20.0, "clear", 4000))
        .sum();
    assert_eq!(night, 0);
    let winter: u32 = (1..=3)
        .map(|s| balloon_frames(s, 8.0 * 24.0 + 8.0, "clear", 6000))
        .sum();
    assert_eq!(winter, 0);
    let rain: u32 = (1..=3).map(|s| balloon_frames(s, 8.0, "rain", 6000)).sum();
    assert_eq!(rain, 0);
}

/// A world at 9 in the morning of `day`, its weather from the seed.
fn morning(seed: u64, day: u32) -> World {
    let mut t = Tuning::default();
    t.day.start_hour = (day - 1) as f32 * 24.0 + 9.0;
    World::new(seed, t)
}

#[test]
fn a_rainbow_stands_over_the_river_the_morning_after_rain() {
    use house_boat::weather::{Season, Weather, of_day};
    let mut found = 0;
    for seed in 1..40u64 {
        let w = World::new(seed, Tuning::default());
        let s = w.river.seed;
        for day in 2..13u32 {
            let m = morning(seed, day);
            let after_rain = of_day(s, day - 1).wet()
                && matches!(of_day(s, day), Weather::Clear | Weather::Cloudy)
                && m.season() != Season::Winter;
            let mut d = DrawList::default();
            m.draw(&mut d);
            let drawn = d.tagged("rainbow").count();
            if after_rain {
                found += 1;
                assert!(m.rainbow() > 0.5, "seed {seed} day {day}");
                assert_eq!(drawn, 6);
            } else {
                assert_eq!(m.rainbow(), 0.0, "seed {seed} day {day}");
                assert_eq!(drawn, 0);
            }
        }
    }
    assert!(found > 5, "only {found} rainbows");
}

#[test]
fn shooting_stars_cross_a_clear_night_now_and_then() {
    let mut t = Tuning::default();
    t.day.weather = "clear".into();
    t.day.start_hour = 23.0;
    let mut w = World::new(5, t);
    let mut events = Vec::new();
    let mut seen = Vec::new();
    for _ in 0..6000 {
        w.step(&Input::default(), &mut events);
        let mut d = DrawList::default();
        w.draw(&mut d);
        for id in d
            .tagged("shooting_star")
            .filter_map(|c| c.tag)
            .map(|t| t.id)
        {
            if !seen.contains(&id) {
                seen.push(id);
            }
        }
    }
    assert!((1..=8).contains(&seen.len()), "{} stars", seen.len());
}

#[test]
fn northern_lights_rise_on_some_clear_winter_nights_and_are_told_once() {
    let mut lit = 0;
    for seed in 1..=12 {
        let mut t = Tuning::default();
        t.day.start_hour = 200.0; // day 9, winter, 8 in the morning
        t.day.weather = "clear".into();
        let mut w = World::new(seed, t);
        let mut events = Vec::new();
        let mut seen = false;
        let mut told = 0;
        for _ in 0..9000 {
            w.step(&Input::NONE, &mut events);
            told += w
                .log
                .iter()
                .filter(|l| l.tick == w.tick && l.text.contains("northern sky"))
                .count();
            if w.aurora() > 0.0 {
                assert!(w.night(), "lights by day");
                seen = true;
            }
        }
        if seen {
            lit += 1;
            assert_eq!(told, 1, "seed {seed}");
            let mut d = DrawList::default();
            w.draw(&mut d);
            assert!(d.tagged("aurora").count() > 0);
        } else {
            assert_eq!(told, 0, "seed {seed}");
        }
    }
    assert!((2..=10).contains(&lit), "lights on {lit} of 12 nights");
}

#[test]
fn no_northern_lights_out_of_winter_or_under_cloud() {
    for (hour, weather) in [(22.0, "clear"), (214.0, "cloudy"), (214.0, "storm")] {
        for seed in 1..=8 {
            let mut t = Tuning::default();
            t.day.start_hour = hour;
            t.day.weather = weather.into();
            let w = World::new(seed, t);
            assert_eq!(w.aurora(), 0.0, "{hour} {weather} {seed}");
        }
    }
}

#[test]
fn a_regatta_races_past_on_some_fine_days_and_is_told_each_time() {
    let mut races = 0;
    for seed in 1..=6 {
        let mut t = Tuning::default();
        t.day.start_hour = 9.0;
        t.day.weather = "clear".into();
        let mut w = World::new(seed, t);
        let mut events = Vec::new();
        let mut seen = Vec::new();
        let mut drawn = false;
        let mut told = 0;
        for _ in 0..house_boat::REGATTA_EVERY * 2 {
            w.step(&Input::NONE, &mut events);
            if w.log
                .iter()
                .any(|l| l.tick == w.tick && l.text.starts_with("A regatta"))
            {
                told += 1;
            }
            if let Some((n, k)) = w.regatta() {
                let (_, hour) = w.clock();
                assert!((9.0..17.0).contains(&hour));
                if !seen.contains(&n) {
                    seen.push(n);
                }
                if !drawn && k > 0.4 {
                    let mut d = DrawList::default();
                    w.draw(&mut d);
                    drawn = d.tagged("regatta").count() > 0;
                }
            }
        }
        assert_eq!(told, seen.len(), "seed {seed}");
        assert_eq!(drawn, !seen.is_empty(), "seed {seed}");
        races += seen.len();
    }
    assert!(races > 0, "no regatta in six fine days");
}

#[test]
fn no_regatta_in_winter() {
    let mut t = Tuning::default();
    t.day.start_hour = 200.0;
    t.day.weather = "clear".into();
    let mut w = World::new(2, t);
    let mut events = Vec::new();
    for _ in 0..house_boat::REGATTA_EVERY {
        w.step(&Input::NONE, &mut events);
        assert!(w.regatta().is_none());
    }
}

#[test]
fn night_anglers_sit_by_the_banks_of_the_lowlands_at_night_only() {
    let mut nights = 0;
    for start in ["near2", "near3", "near8"] {
        for (hour, night) in [(22.0, true), (12.0, false)] {
            let mut t = Tuning {
                start: start.into(),
                ..Tuning::default()
            };
            t.day.start_hour = hour;
            t.day.weather = "clear".into();
            let mut w = World::new(3, t);
            let mut events = Vec::new();
            let mut seen = 0;
            for i in 0..3000 {
                w.step(&Input::NONE, &mut events);
                if i % 50 == 0 {
                    let mut d = DrawList::default();
                    w.draw(&mut d);
                    if d.tagged("night_angler").count() > 0 {
                        assert!(w.night(), "an angler by day");
                        seen += 1;
                    }
                }
            }
            if night && seen > 0 {
                nights += 1;
            }
        }
    }
    assert!(nights >= 1, "no night anglers");
}

fn frost_on(start_hour: f32) -> usize {
    let mut t = Tuning::default();
    t.day.start_hour = start_hour;
    t.day.weather = "clear".into();
    let mut w = World::new(4, t);
    let mut events = Vec::new();
    for _ in 0..60 {
        w.step(&Input::NONE, &mut events);
    }
    let mut d = DrawList::default();
    w.draw(&mut d);
    d.tagged("frost").count()
}

#[test]
fn snow_lies_on_the_open_deck_in_winter_only() {
    assert!(frost_on(200.0) > 0, "no snow on deck in winter");
    assert_eq!(frost_on(8.0), 0, "snow on deck in spring");
}

fn leaves_on(start_hour: f32) -> usize {
    let mut t = Tuning::default();
    t.day.start_hour = start_hour;
    t.day.weather = "clear".into();
    let mut w = World::new(3, t);
    let mut events = Vec::new();
    for _ in 0..60 {
        w.step(&Input::NONE, &mut events);
    }
    let mut d = DrawList::default();
    w.draw(&mut d);
    d.tagged("leaf").count()
}

#[test]
fn leaves_float_down_in_autumn_and_petals_in_spring() {
    let autumn = leaves_on(4.0 * 24.0 + 9.0);
    let spring = leaves_on(12.0 * 24.0 + 9.0);
    assert!(autumn > 20, "only {autumn} leaf pieces in autumn");
    assert!(spring > 3 && spring < autumn, "{spring} petals in spring");
    assert_eq!(leaves_on(9.0), 0, "leaves in summer");
    assert_eq!(leaves_on(8.0 * 24.0 + 9.0), 0, "leaves in winter");
}

fn dragonflies_at(start_hour: f32, weather: &str) -> usize {
    let mut t = Tuning::default();
    t.day.start_hour = start_hour;
    t.day.weather = weather.into();
    let mut w = World::new(3, t);
    let mut events = Vec::new();
    let mut most = 0;
    for i in 0..1800 {
        w.step(&Input::NONE, &mut events);
        if i % 300 == 0 {
            let mut d = DrawList::default();
            w.draw(&mut d);
            most = most.max(d.tagged("dragonfly").count());
        }
    }
    most
}

#[test]
fn dragonflies_dart_by_the_banks_on_summer_days_only() {
    assert!(
        dragonflies_at(10.0, "clear") > 0,
        "no dragonflies on a summer day"
    );
    assert_eq!(dragonflies_at(23.0, "clear"), 0, "dragonflies at night");
    assert_eq!(dragonflies_at(10.0, "rain"), 0, "dragonflies in rain");
    assert_eq!(
        dragonflies_at(4.0 * 24.0 + 10.0, "clear"),
        0,
        "dragonflies in autumn"
    );
}

fn breath_at(start_hour: f32) -> usize {
    let mut t = Tuning::default();
    t.day.start_hour = start_hour;
    t.day.weather = "clear".into();
    let mut w = World::new(5, t);
    let mut events = Vec::new();
    let mut seen = 0;
    for _ in 0..300 {
        w.step(&Input::NONE, &mut events);
        let mut d = DrawList::default();
        w.draw(&mut d);
        seen += d.tagged("breath").count();
    }
    seen
}

#[test]
fn breath_clouds_on_cold_winter_mornings_only() {
    assert!(
        breath_at(8.0 * 24.0 + 7.0) > 0,
        "no breath on a winter morning"
    );
    assert_eq!(breath_at(8.0 * 24.0 + 13.0), 0, "breath at winter noon");
    assert_eq!(breath_at(7.0), 0, "breath on a summer morning");
}

fn rings_in(start_hour: f32, weather: &str) -> usize {
    let mut t = Tuning::default();
    t.day.start_hour = start_hour;
    t.day.weather = weather.into();
    let mut w = World::new(3, t);
    let mut events = Vec::new();
    for _ in 0..60 {
        w.step(&Input::NONE, &mut events);
    }
    let mut d = DrawList::default();
    w.draw(&mut d);
    d.tagged("rain_ring").count()
}

#[test]
fn rain_rings_the_water_but_not_snow_or_sun() {
    let rain = rings_in(10.0, "rain");
    let storm = rings_in(10.0, "storm");
    assert!(rain > 10, "only {rain} rings in rain");
    assert!(storm > rain, "{storm} rings in a storm, {rain} in rain");
    assert_eq!(rings_in(10.0, "clear"), 0, "rings on a clear day");
    assert_eq!(
        rings_in(8.0 * 24.0 + 10.0, "rain"),
        0,
        "rings in winter snow"
    );
}

fn mist_at(start_hour: f32, weather: &str) -> usize {
    let mut t = Tuning::default();
    t.day.start_hour = start_hour;
    t.day.weather = weather.into();
    let mut w = World::new(3, t);
    let mut events = Vec::new();
    for _ in 0..60 {
        w.step(&Input::NONE, &mut events);
    }
    let mut d = DrawList::default();
    w.draw(&mut d);
    d.tagged("mist").count()
}

#[test]
fn mist_lies_on_the_water_on_still_spring_and_autumn_dawns() {
    let autumn = 4.0 * 24.0;
    let spring = 12.0 * 24.0;
    assert!(
        mist_at(autumn + 6.5, "clear") > 10,
        "no mist on an autumn dawn"
    );
    assert!(
        mist_at(spring + 6.5, "cloudy") > 10,
        "no mist on a spring dawn"
    );
    assert_eq!(mist_at(autumn + 12.0, "clear"), 0, "mist at noon");
    assert_eq!(mist_at(autumn + 6.5, "rain"), 0, "mist in the rain");
    assert_eq!(mist_at(6.5, "clear"), 0, "mist on a summer dawn");
}

fn scarves_at(start_hour: f32) -> usize {
    let mut t = Tuning::default();
    t.day.start_hour = start_hour;
    t.day.weather = "clear".into();
    let mut w = World::new(5, t);
    let mut events = Vec::new();
    for _ in 0..60 {
        w.step(&Input::NONE, &mut events);
    }
    let mut d = DrawList::default();
    w.draw(&mut d);
    d.tagged("scarf").count()
}

#[test]
fn the_crew_wrap_up_in_scarves_and_hats_in_winter() {
    assert!(scarves_at(8.0 * 24.0 + 12.0) > 0, "no scarves in winter");
    assert_eq!(scarves_at(12.0), 0, "scarves in summer");
}

fn kites_seen(start: &str, start_hour: f32, weather: &str) -> usize {
    let mut t = Tuning {
        start: start.into(),
        ..Tuning::default()
    };
    t.day.start_hour = start_hour;
    t.day.weather = weather.into();
    let mut w = World::new(3, t);
    let mut events = Vec::new();
    let mut seen = 0;
    for i in 0..4000 {
        w.step(&Input::NONE, &mut events);
        if i % 50 == 0 {
            let mut d = DrawList::default();
            w.draw(&mut d);
            seen += d.tagged("kite").count();
        }
    }
    seen
}

#[test]
fn kites_fly_over_the_farmland_on_fine_days() {
    let farm = (0..10)
        .map(|n| format!("near{n}"))
        .find(|s| kites_seen(s, 10.0, "clear") > 0);
    assert!(farm.is_some(), "no kite near any landmark on a fine day");
    let start = farm.unwrap();
    assert_eq!(kites_seen(&start, 10.0, "rain"), 0, "kites in the rain");
    assert_eq!(
        kites_seen(&start, 8.0 * 24.0 + 10.0, "clear"),
        0,
        "kites in winter"
    );
    println!("kites near {start}");
}

fn lambs_seen(start_hour: f32) -> (usize, usize) {
    let mut t = Tuning {
        start: "near2".into(),
        ..Tuning::default()
    };
    t.day.start_hour = start_hour;
    t.day.weather = "cloudy".into();
    let mut w = World::new(3, t);
    let mut events = Vec::new();
    let (mut sheep, mut lambs) = (0, 0);
    for i in 0..3000 {
        w.step(&Input::NONE, &mut events);
        if i % 50 == 0 {
            let mut d = DrawList::default();
            w.draw(&mut d);
            sheep += d.tagged("sheep").count();
            lambs += d.tagged("lamb").count();
        }
    }
    (sheep, lambs)
}

#[test]
fn lambs_follow_the_ewes_in_spring_only() {
    let (sheep, lambs) = lambs_seen(12.0 * 24.0 + 10.0);
    assert!(sheep > 0, "no sheep in the farmland to check");
    assert!(lambs > 0, "no lambs in spring");
    let (sheep, lambs) = lambs_seen(10.0);
    assert!(sheep > 0, "no sheep in summer");
    assert_eq!(lambs, 0, "lambs in summer");
}

fn swimmers_seen(start_hour: f32, weather: &str) -> usize {
    let mut t = Tuning {
        start: "near2".into(),
        ..Tuning::default()
    };
    t.day.start_hour = start_hour;
    t.day.weather = weather.into();
    let mut w = World::new(3, t);
    let mut events = Vec::new();
    let mut seen = 0;
    for i in 0..3000 {
        w.step(&Input::NONE, &mut events);
        if i % 50 == 0 {
            let mut d = DrawList::default();
            w.draw(&mut d);
            seen += d.tagged("swimmer").count();
        }
    }
    seen
}

#[test]
fn children_swim_by_the_bank_on_clear_summer_afternoons_only() {
    assert!(
        swimmers_seen(14.0, "clear") > 0,
        "nobody swimming on a summer afternoon"
    );
    assert_eq!(swimmers_seen(6.0, "clear"), 0, "swimming in the morning");
    assert_eq!(swimmers_seen(14.0, "rain"), 0, "swimming in the rain");
    assert_eq!(
        swimmers_seen(4.0 * 24.0 + 14.0, "clear"),
        0,
        "swimming in autumn"
    );
}

fn marsh_tags(start_hour: f32, tags: &[&str]) -> Vec<usize> {
    let mut t = Tuning {
        start: "near4".into(),
        ..Tuning::default()
    };
    t.day.start_hour = start_hour;
    let mut w = World::new(5, t);
    let mut events = Vec::new();
    let mut seen = vec![0; tags.len()];
    for i in 0..3000 {
        w.step(&Input::NONE, &mut events);
        if i % 5 == 0 {
            let mut d = DrawList::default();
            w.draw(&mut d);
            for (n, tag) in tags.iter().enumerate() {
                seen[n] += d.tagged(tag).count();
            }
        }
    }
    seen
}

#[test]
fn lily_pads_float_in_the_marsh_and_frogs_jump_off_as_the_boat_comes() {
    let summer = marsh_tags(11.0, &["lily", "frog", "frog_ring"]);
    assert!(summer[0] > 0, "no lily pads in the marsh");
    assert!(summer[1] > 0, "no frogs on the pads");
    assert!(summer[2] > 0, "no frog ever jumped off");
    let winter = marsh_tags(8.0 * 24.0 + 11.0, &["lily", "frog"]);
    assert_eq!(winter, vec![0, 0], "lily pads in winter");
}

fn skaters_seen(start_hour: f32) -> usize {
    let mut t = Tuning {
        start: "near2".into(),
        ..Tuning::default()
    };
    t.day.start_hour = start_hour;
    let mut w = World::new(3, t);
    let mut events = Vec::new();
    let mut seen = 0;
    for i in 0..3000 {
        w.step(&Input::NONE, &mut events);
        if i % 50 == 0 {
            let mut d = DrawList::default();
            w.draw(&mut d);
            seen += d.tagged("skater").count();
        }
    }
    seen
}

#[test]
fn skaters_go_round_frozen_ponds_on_winter_days_only() {
    assert!(skaters_seen(8.0 * 24.0 + 11.0) > 0, "no skaters in winter");
    assert_eq!(skaters_seen(8.0 * 24.0 + 20.0), 0, "skating after dark");
    assert_eq!(skaters_seen(11.0), 0, "skating in summer");
}

fn bats_seen(start_hour: f32, weather: &str) -> usize {
    let mut t = Tuning {
        start: "near2".into(),
        ..Tuning::default()
    };
    t.day.start_hour = start_hour;
    t.day.weather = weather.into();
    let mut w = World::new(3, t);
    let mut events = Vec::new();
    let mut seen = 0;
    for i in 0..1200 {
        w.step(&Input::NONE, &mut events);
        if i % 20 == 0 {
            let mut d = DrawList::default();
            w.draw(&mut d);
            seen += d.tagged("bat").count();
        }
    }
    seen
}

#[test]
fn bats_come_out_at_dusk_in_summer_and_autumn() {
    assert!(bats_seen(19.6, "clear") > 0, "no bats on a summer dusk");
    assert!(
        bats_seen(4.0 * 24.0 + 19.6, "clear") > 0,
        "no bats in autumn"
    );
    assert_eq!(bats_seen(12.0, "clear"), 0, "bats at noon");
    assert_eq!(bats_seen(19.6, "rain"), 0, "bats in the rain");
    assert_eq!(bats_seen(8.0 * 24.0 + 19.6, "clear"), 0, "bats in winter");
}

fn shoals_seen(start_hour: f32, weather: &str) -> usize {
    let mut t = Tuning {
        start: "near2".into(),
        ..Tuning::default()
    };
    t.day.start_hour = start_hour;
    t.day.weather = weather.into();
    let mut w = World::new(3, t);
    let mut events = Vec::new();
    let mut seen = 0;
    for i in 0..1500 {
        w.step(&Input::NONE, &mut events);
        if i % 50 == 0 {
            let mut d = DrawList::default();
            w.draw(&mut d);
            seen += d.tagged("shoal").count();
        }
    }
    seen
}

#[test]
fn shoals_of_fish_show_under_the_water_on_fine_days() {
    assert!(shoals_seen(11.0, "clear") > 0, "no fish on a clear day");
    assert_eq!(shoals_seen(23.0, "clear"), 0, "fish seen at night");
    assert_eq!(shoals_seen(11.0, "storm"), 0, "fish seen in a storm");
    assert_eq!(
        shoals_seen(8.0 * 24.0 + 11.0, "clear"),
        0,
        "fish seen in winter"
    );
}

fn cloud_shadows_seen(start_hour: f32, weather: &str) -> usize {
    let mut t = Tuning {
        start: "homestead".into(),
        ..Tuning::default()
    };
    t.day.start_hour = start_hour;
    t.day.weather = weather.into();
    let mut w = World::new(3, t);
    let mut events = Vec::new();
    let mut seen = 0;
    for i in 0..1200 {
        w.step(&Input::NONE, &mut events);
        if i % 50 == 0 {
            let mut d = DrawList::default();
            w.draw(&mut d);
            seen += d.tagged("cloud_shadow").count();
        }
    }
    seen
}

#[test]
fn cloud_shadows_slide_over_on_clear_days_only() {
    assert!(
        cloud_shadows_seen(11.0, "clear") > 0,
        "no cloud shadows on a clear day"
    );
    assert_eq!(
        cloud_shadows_seen(23.0, "clear"),
        0,
        "cloud shadows at night"
    );
    assert_eq!(
        cloud_shadows_seen(11.0, "cloudy"),
        0,
        "shadows under a grey sky"
    );
}

fn star_glints_seen(start_hour: f32, weather: &str) -> usize {
    let mut t = Tuning {
        start: "homestead".into(),
        ..Tuning::default()
    };
    t.day.start_hour = start_hour;
    t.day.weather = weather.into();
    let mut w = World::new(3, t);
    let mut events = Vec::new();
    for _ in 0..60 {
        w.step(&Input::NONE, &mut events);
    }
    let mut d = DrawList::default();
    w.draw(&mut d);
    d.tagged("star_glint").count()
}

#[test]
fn stars_glint_on_the_water_on_clear_nights() {
    assert!(
        star_glints_seen(23.0, "clear") > 0,
        "no stars on a clear night"
    );
    assert_eq!(star_glints_seen(12.0, "clear"), 0, "stars at noon");
    assert_eq!(star_glints_seen(23.0, "cloudy"), 0, "stars through cloud");
}

fn bonfires_seen(seed: u64, start_hour: f32, weather: &str) -> usize {
    let mut t = Tuning {
        start: "near2".into(),
        ..Tuning::default()
    };
    t.day.start_hour = start_hour;
    t.day.weather = weather.into();
    let mut w = World::new(seed, t);
    let mut events = Vec::new();
    let mut seen = 0;
    for i in 0..2000 {
        w.step(&Input::NONE, &mut events);
        if i % 50 == 0 {
            let mut d = DrawList::default();
            w.draw(&mut d);
            seen += d.tagged("bonfire_flame").count();
        }
    }
    seen
}

#[test]
fn bonfires_burn_on_the_banks_on_autumn_evenings() {
    let autumn_evening = 4.0 * 24.0 + 19.5;
    assert!(
        bonfires_seen(5, autumn_evening, "clear") > 0,
        "no bonfire on an autumn evening"
    );
    assert_eq!(
        bonfires_seen(5, autumn_evening, "rain"),
        0,
        "a bonfire in the rain"
    );
    assert_eq!(
        bonfires_seen(5, 4.0 * 24.0 + 10.0, "clear"),
        0,
        "a bonfire in the morning"
    );
    assert_eq!(bonfires_seen(5, 19.5, "clear"), 0, "a bonfire in summer");
}

fn rain_hats_at(start_hour: f32, weather: &str) -> usize {
    let mut t = Tuning {
        start: "homestead".into(),
        ..Tuning::default()
    };
    t.day.start_hour = start_hour;
    t.day.weather = weather.into();
    let mut w = World::new(3, t);
    let mut events = Vec::new();
    for _ in 0..60 {
        w.step(&Input::NONE, &mut events);
    }
    let mut d = DrawList::default();
    w.draw(&mut d);
    d.tagged("rain_hat").count()
}

#[test]
fn the_crew_put_on_oilskin_hats_in_the_rain() {
    assert!(rain_hats_at(11.0, "rain") > 0, "no hats in the rain");
    assert!(rain_hats_at(11.0, "storm") > 0, "no hats in a storm");
    assert_eq!(rain_hats_at(11.0, "clear"), 0, "rain hats in the sun");
}

#[test]
fn bonfires_throw_sparks_and_the_sheep_keep_clear_of_them() {
    let mut t = Tuning {
        start: "near2".into(),
        ..Tuning::default()
    };
    t.day.start_hour = 4.0 * 24.0 + 19.5;
    t.day.weather = "clear".into();
    let mut w = World::new(5, t);
    let mut events = Vec::new();
    let (mut sparks, mut fires) = (0, 0);
    for i in 0..2000 {
        w.step(&Input::NONE, &mut events);
        if i % 25 != 0 {
            continue;
        }
        let mut d = DrawList::default();
        w.draw(&mut d);
        sparks += d.tagged("bonfire_spark").count();
        let at: Vec<Vec2> = d
            .tagged("bonfire_light")
            .filter_map(|c| match c.op {
                Op::Light { center, .. } => Some(center),
                _ => None,
            })
            .collect();
        fires += at.len();
        for c in d.tagged("sheep") {
            if let Op::Circle { center, .. } = c.op {
                for f in &at {
                    assert!(
                        (center - *f).length() > 16.0,
                        "a sheep in the fire at step {i}"
                    );
                }
            }
        }
    }
    assert!(fires > 0, "no bonfire to test by");
    assert!(sparks > 0, "a bonfire with no sparks");
}
