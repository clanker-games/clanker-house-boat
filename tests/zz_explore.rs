use engine::prelude::*;
use house_boat::stores::Stores;
use house_boat::{Event, Tuning, World};

#[test]
fn explore() {
    let steps: u32 = std::env::var("STEPS").ok().and_then(|s| s.parse().ok()).unwrap_or(216_000);
    for seed in [1u64, 5] {
        let mut w = World::new(seed, Tuning::default());
        let mut ev = Vec::new();
        let mut river = Stores::default();
        let mut shore = Stores::default();
        let mut fish = 0;
        let mut harvest = 0;
        let mut empty = [0u32; 5];
        let mut hungry = 0u32;
        let mut tied_steps = 0u32;
        for i in 0..steps {
            w.step(&Input::default(), &mut ev);
            for e in &ev {
                match e {
                    Event::Picked { growth, .. } => *shore.get_mut(growth.good()) += 1,
                    Event::Landed { wood, scrap, cloth, food, water, .. } => {
                        river.wood += wood; river.scrap += scrap; river.cloth += cloth; river.food += food; river.water += water;
                    }
                    Event::Fish { .. } => fish += 1,
                    Event::Harvested { .. } => harvest += 1,
                    _ => {}
                }
            }
            ev.clear();
            if w.moor.is_some() { tied_steps += 1; }
            for (k, g) in house_boat::stores::Good::ALL.iter().enumerate() {
                if w.stores.get(*g) == 0 { empty[k] += 1; }
            }
            if w.crew.iter().any(|c| c.food < 0.05 || c.water < 0.05) { hungry += 1; }
            if i % 36000 == 0 || i == steps - 1 {
                println!("seed {seed} {:>3} min mile {:>5.1} crew {} cells {:>3} stops {:>3} stores w{} s{} c{} f{} wa{} | river {:?} shore {:?} fish {fish} harv {harvest} | empty(steps) {:?} hungry {hungry} tied {:.0}%",
                    i/3600, w.mile(), w.crew.len(), w.boat.cells.len(), w.stops, w.stores.wood, w.stores.scrap, w.stores.cloth, w.stores.food, w.stores.water,
                    (river.wood, river.scrap, river.cloth, river.food, river.water), (shore.wood, shore.cloth, shore.food), empty, 100.0 * tied_steps as f32 / (i+1) as f32);
            }
            if let Err(e) = w.check_invariants() { panic!("{e}"); }
        }
    }
}
