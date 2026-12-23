//! Cooking: what the larder is made of, a potful twice a day by whoever is
//! best at it, bowls for everyone, the good a dish does, and new recipes.
use engine::prelude::*;
use house_boat::boat::Room;
use house_boat::cooking::{self, Dish, Kind, Perk};
use house_boat::crew::Job;
use house_boat::growth::Skill;
use house_boat::towns::{self, NoSale, Ware};
use house_boat::{BookPage, Event, Tuning, World};

fn world(seed: u64, start: &str, hour: f32) -> World {
    let mut t = Tuning::default();
    t.day.weather = "clear".into();
    t.day.start_hour = hour;
    t.start = start.into();
    World::new(seed, t)
}

fn larder(w: &mut World, fish: u32, fruit: u32, greens: u32, plain: u32) {
    w.kitchen.larder = [fish, fruit, greens, plain];
    w.stores.food = fish + fruit + greens + plain;
}

#[test]
fn the_larder_always_adds_up_to_the_food() {
    let mut w = world(1, "queued", 7.0);
    let mut events = Vec::new();
    for _ in 0..40_000 {
        w.step(&Input::NONE, &mut events);
        assert_eq!(w.kitchen.larder.iter().sum::<u32>(), w.stores.food);
    }
    assert!(w.kitchen.pots >= 3, "{} potfuls", w.kitchen.pots);
}

#[test]
fn a_potful_is_cooked_and_everyone_has_a_bowl_and_the_good_of_it() {
    let mut w = world(2, "homestead", 16.0);
    larder(&mut w, 20, 0, 0, 0);
    for m in &mut w.crew {
        m.food = 0.5;
    }
    let mut events = Vec::new();
    let (mut stirred, mut spoon, mut bowls, mut said) = (0, 0, 0, false);
    for _ in 0..3_000 {
        w.stores.water = 10;
        w.step(&Input::NONE, &mut events);
        said |= w.log.iter().any(|l| l.text.contains("calls supper"));
        let cooks = w.crew.iter().filter(|m| m.job == Job::Cook).count();
        assert!(cooks <= 1, "{cooks} at the one pot");
        stirred += cooks;
        if w.tick.is_multiple_of(50) {
            let mut d = DrawList::default();
            w.draw(&mut d);
            spoon += d.tagged("spoon").count();
            bowls += d.tagged("bowl").count();
        }
    }
    assert!(stirred > 100 && spoon > 0 && bowls > 0);
    assert_eq!(
        events
            .iter()
            .filter(|e| matches!(e, Event::Cooked { .. }))
            .count(),
        1,
        "one supper"
    );
    assert_eq!(w.kitchen.made(Dish::FriedFish), 1);
    for m in &w.crew {
        assert_eq!(m.pot, 1, "{} had none", m.name());
        assert_eq!(m.fed.map(|f| f.0), Some(Perk::Hearty));
        assert!(m.food > 0.35, "{} still hungry", m.name());
    }
    assert!(said, "nobody called supper");
}

#[test]
fn what_is_cooked_is_what_there_is() {
    let mut w = world(3, "homestead", 8.0);
    larder(&mut w, 0, 0, 0, 20);
    assert_eq!(cooking::pick(&w), Dish::Stew);
    larder(&mut w, 0, 0, 20, 0);
    assert_eq!(cooking::pick(&w), Dish::Soup);
    larder(&mut w, 0, 10, 0, 10);
    assert_eq!(cooking::pick(&w), Dish::Porridge);
    // A dish they do not know is not cooked, and one asked for is.
    larder(&mut w, 10, 10, 10, 10);
    w.kitchen.asked = Some(Dish::Chowder);
    assert_ne!(cooking::pick(&w), Dish::Chowder);
    assert!(cooking::learn(&mut w, Dish::Chowder));
    assert!(!cooking::learn(&mut w, Dish::Chowder));
    assert_eq!(cooking::pick(&w), Dish::Chowder);
    // Asked for with nothing to make it of, they make something else.
    larder(&mut w, 0, 10, 0, 10);
    assert_eq!(cooking::pick(&w), Dish::Porridge);
    // Not the same thing twice running while there is another.
    larder(&mut w, 20, 0, 20, 0);
    w.kitchen.asked = None;
    w.kitchen.known.clear();
    w.kitchen.lately = vec![Dish::Soup];
    assert_eq!(cooking::pick(&w), Dish::FriedFish);
}

#[test]
fn every_dish_takes_a_share_each_and_never_more_than_a_little_over() {
    for d in Dish::ALL {
        for n in 1..12 {
            let all: u32 = cooking::needs(d, n).iter().sum();
            if d == Dish::Stew {
                assert_eq!(all, 0);
            } else {
                assert!((n..n + 3).contains(&all), "{d:?} for {n}: {all}");
            }
        }
    }
}

#[test]
fn with_no_stove_nobody_cooks_and_they_still_eat() {
    let mut w = world(4, "homestead", 6.0);
    for c in w.boat.cells.iter_mut() {
        if c.room == Room::Stove {
            c.room = Room::Deck;
        }
    }
    let mut events = Vec::new();
    for _ in 0..14_400 {
        w.stores.food = w.stores.food.max(10);
        w.stores.water = 10;
        w.step(&Input::NONE, &mut events);
        assert!(w.crew.iter().all(|m| m.food > 0.0));
    }
    assert!(!events.iter().any(|e| matches!(e, Event::Cooked { .. })));
}

#[test]
fn a_meal_is_no_dearer_than_eating_as_it_comes() {
    // Boats left alone for six days, half of them with their stoves cold.
    let eaten = |seed: u64, cold: bool| {
        let mut w = world(seed, "homestead", 6.0);
        w.tuning.shore.auto = false;
        if cold {
            for c in w.boat.cells.iter_mut() {
                if c.room == Room::Stove {
                    c.room = Room::Lantern;
                }
            }
        }
        let mut events = Vec::new();
        let mut gone = 0;
        for _ in 0..14_400 * 6 {
            w.stores.food = 20;
            w.stores.water = 10;
            w.step(&Input::NONE, &mut events);
            gone += 20u32.saturating_sub(w.stores.food);
        }
        gone
    };
    // Several, since a bowl or two either way is how the days fell.
    let runs: Vec<_> = (3..=8)
        .map(|seed| std::thread::spawn(move || (eaten(seed, false), eaten(seed, true))))
        .collect();
    let all: Vec<(u32, u32)> = runs.into_iter().map(|r| r.join().unwrap()).collect();
    let cooked: u32 = all.iter().map(|a| a.0).sum();
    let plain: u32 = all.iter().map(|a| a.1).sum();
    println!("cooked {cooked} plain {plain} {all:?}");
    assert!(
        cooked <= plain + plain / 20,
        "cooking took {cooked} food where plain took {plain}: {all:?}"
    );
}

#[test]
fn each_perk_helps_with_its_own_thing_until_it_wears_off() {
    let mut w = world(6, "homestead", 9.0);
    let tick = w.tick;
    let m = &mut w.crew[0];
    m.fed = Some((Perk::Handy, tick + 100));
    assert!(cooking::helped(m, tick, Perk::Handy) > 0);
    assert_eq!(cooking::helped(m, tick, Perk::Keen), 0);
    assert_eq!(cooking::helped(m, tick + 100, Perk::Handy), 0);
    m.fed = Some((Perk::Feast, tick + 100));
    for p in [Perk::Handy, Perk::Keen, Perk::Brisk, Perk::Rested] {
        assert!(cooking::helped(m, tick, p) > 0);
    }
}

#[test]
fn every_recipe_is_for_sale_somewhere_within_eight_towns() {
    for seed in 1..20 {
        let mut seen: Vec<Dish> = (0..16)
            .step_by(2)
            .map(|n| towns::of(seed, n).unwrap().recipe)
            .collect();
        seen.sort();
        seen.dedup();
        assert_eq!(seen.len(), Dish::learned().len());
    }
}

#[test]
fn a_recipe_is_bought_once_at_the_quay() {
    let mut w = world(1, "town0", 7.0);
    let mut events = Vec::new();
    while towns::here(&w).is_none() {
        w.step(&Input::NONE, &mut events);
    }
    let t = towns::here(&w).unwrap();
    let ware = Ware::Recipe(t.recipe);
    w.purse.coins = 10;
    assert_eq!(
        towns::buy_ware(&mut w, ware, &mut events),
        Err(NoSale::Short)
    );
    w.purse.coins = 500;
    assert_eq!(towns::buy_ware(&mut w, ware, &mut events), Ok(()));
    assert_eq!(w.purse.coins, 500 - t.recipe.price());
    assert!(w.kitchen.knows(t.recipe));
    assert_eq!(
        towns::buy_ware(&mut w, ware, &mut events),
        Err(NoSale::Owned)
    );
}

#[test]
fn a_good_cook_works_out_a_dish_of_their_own() {
    let mut w = world(7, "homestead", 16.0);
    larder(&mut w, 20, 0, 0, 0);
    for m in &mut w.crew {
        m.skills.0[Skill::Cooking as usize] = house_boat::growth::LEVELS[1] - 5;
    }
    let mut events = Vec::new();
    for _ in 0..3_000 {
        w.step(&Input::NONE, &mut events);
    }
    assert!(!w.kitchen.known.is_empty());
    assert!(events.iter().any(|e| matches!(e, Event::Recipe { .. })));
}

#[test]
fn the_page_fits_and_a_tap_asks_for_a_dish() {
    let mut w = world(8, "homestead", 9.0);
    w.journal = true;
    w.page = BookPage::Cook;
    let p = house_boat::cooking_draw::panel();
    assert!(p.y >= 0.0 && p.bottom() <= 360.0, "{p:?}");
    let mut d = DrawList::default();
    w.draw(&mut d);
    let mut rows: Vec<u32> = d
        .tagged("cook_name")
        .filter_map(|c| c.tag.map(|t| t.id))
        .collect();
    rows.dedup();
    assert_eq!(rows.len(), Dish::ALL.len());
    let mut events = Vec::new();
    let tap = |w: &mut World, i: usize, events: &mut Vec<Event>| {
        let at = house_boat::cooking_draw::row_rect(i).center();
        w.step(
            &Input {
                mouse_left: true,
                pointer: Some((at.x as i32, at.y as i32)),
                ..Input::NONE
            },
            events,
        );
        w.step(&Input::NONE, events);
    };
    tap(&mut w, 1, &mut events);
    assert_eq!(w.kitchen.asked, Some(Dish::FriedFish));
    tap(&mut w, 1, &mut events);
    assert_eq!(w.kitchen.asked, None);
    // One nobody knows is not asked for.
    tap(&mut w, 11, &mut events);
    assert_eq!(w.kitchen.asked, None);
    assert!(w.journal);
}

#[test]
fn a_save_keeps_the_kitchen() {
    let mut w = world(9, "homestead", 6.0);
    let mut events = Vec::new();
    for _ in 0..20_000 {
        w.step(&Input::NONE, &mut events);
    }
    cooking::learn(&mut w, Dish::Pie);
    let save = w.save().expect("a save");
    let back = World::load(9, w.tuning.clone(), &save).expect("it loads");
    assert_eq!(back.kitchen, w.kitchen);
    assert_eq!(back.kitchen.of(Kind::Fish), w.kitchen.of(Kind::Fish));
}

#[test]
fn berries_find_room_in_a_full_larder() {
    let mut k = house_boat::cooking::Kitchen {
        larder: [2, 0, 20, 5],
        ..Default::default()
    };
    assert!(k.wants_fruit());
    assert_eq!(k.swap_in_fruit(8), 8);
    assert_eq!(k.larder.iter().sum::<u32>(), 27);
    assert_eq!(k.of(house_boat::cooking::Kind::Fruit), 8);
    assert!(!k.wants_fruit());
    k.larder = [2, 0, 1, 0];
    assert_eq!(k.swap_in_fruit(3), 1, "never the fish");
}
