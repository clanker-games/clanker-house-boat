//! The starts that tests and `sim` begin from, named by `start` in the tuning.

use engine::prelude::*;

use crate::World;
use crate::boat::Room;
use crate::build::{self, Tool};
use crate::stores::Stores;

const PLENTY: Stores = Stores::new(999, 999, 999, 999, 999);

/// Builds `tool` at a cell with no cost, for setting up a scene.
fn put(world: &mut World, tool: Tool, floor: u8, col: i32, row: i32) {
    let mut s = PLENTY;
    build::build(&mut world.boat, &mut s, tool, floor, col, row);
}

/// Moves the boat to a little before landmark `n`, as if it had come all the way.
fn move_to(world: &mut World, n: u32) {
    let (kind, lx) = crate::landmarks::at(n);
    let center = world.boat.center();
    let x = lx - kind.reached_before() - 260.0;
    let y = world.river.center(x);
    world.boat.pos += vec2(x - center.x, y - center.y);
    world.landmarks.next = n;
    // Any lock or ferry before it was gone through on the way.
    world.landmarks.lock_passed = (0..n)
        .rev()
        .find(|&k| crate::landmarks::holds(crate::landmarks::at(k).0));
    world.miles = crate::river::River::mile(x) as u32;
    world.flotsam.items.clear();
    world.flotsam.spawned_to = x - 300.0;
    world.camera_y = y - crate::VIEW_H * 0.5;
    world.step_camera_now();
}

/// A boat of 7 by 4 with what a crew of three needs, and an upper floor.
fn homestead(world: &mut World) {
    for col in 5..12 {
        put(world, Tool::Hull, 0, col, 2);
    }
    put(world, Tool::Hull, 0, 5, 3);
    put(world, Tool::Hull, 0, 5, 4);
    put(world, Tool::Hull, 0, 5, 5);
    put(world, Tool::Hull, 0, 11, 3);
    put(world, Tool::Hull, 0, 11, 4);
    put(world, Tool::Hull, 0, 11, 5);
    let rooms = [
        (Room::Bed, 5, 2),
        (Room::Bed, 6, 2),
        (Room::Stove, 10, 2),
        (Room::Planter, 11, 2),
        (Room::Planter, 11, 3),
        (Room::Barrel, 5, 5),
        (Room::Lantern, 8, 3),
        (Room::Fishing, 11, 5),
        (Room::Stairs, 8, 2),
    ];
    for (room, col, row) in rooms {
        put(world, Tool::Room(room), 0, col, row);
    }
    for (col, row) in [(8, 2), (9, 2), (8, 3), (9, 3)] {
        put(world, Tool::Hull, 1, col, row);
    }
    put(world, Tool::Room(Room::Cabin), 1, 9, 2);
    put(world, Tool::Room(Room::Planter), 1, 9, 3);
    world.stores = Stores::new(30, 10, 10, 20, 16);
    while world.crew.len() < 3 {
        world.add_crew();
    }
}

/// What a player might mark out on a new voyage before leaving the boat to
/// itself: more hull, beds, crates and the rest, stairs and a floor over them.
/// `None` is a floor cell over the deck; the rest go where they fit best.
const A_PLAYERS_LINE: [Option<Tool>; 39] = {
    use Room::*;
    let h = Some(Tool::Hull);
    [
        h,
        h,
        h,
        Some(Tool::Room(Bed)),
        Some(Tool::Room(Crate)),
        h,
        h,
        Some(Tool::Room(Planter)),
        Some(Tool::Room(Bed)),
        h,
        h,
        Some(Tool::Room(Barrel)),
        Some(Tool::Room(Lantern)),
        h,
        h,
        Some(Tool::Room(Crate)),
        Some(Tool::Room(Bed)),
        h,
        h,
        Some(Tool::Room(Bunk)),
        Some(Tool::Room(Bunk)),
        h,
        Some(Tool::Room(Planter)),
        Some(Tool::Room(Fishing)),
        h,
        h,
        Some(Tool::Room(Stairs)),
        None,
        None,
        None,
        None,
        Some(Tool::Room(Cabin)),
        Some(Tool::Room(Planter)),
        h,
        h,
        Some(Tool::Room(Bed)),
        Some(Tool::Room(Crate)),
        Some(Tool::Room(Sail)),
        Some(Tool::Room(Lantern)),
    ]
};

/// Marks out the player's line of pieces on the boat as it is, each where it
/// fits best on the boat as planned.
pub fn mark_out_a_line(world: &mut World) {
    for item in A_PLAYERS_LINE {
        let b = world.planned_boat();
        let spot = match item {
            Some(tool) => build::best_spot(&b, &world.river, tool).map(|s| (tool, s)),
            None => (1..crate::boat::FLOORS)
                .find_map(|f| build::floor_spot(&b, &world.river, f).map(|(c, r)| (f, c, r)))
                .map(|s| (Tool::Hull, s)),
        };
        let Some((tool, s)) = spot else { continue };
        if crate::plans::place_ok(&world.boat, &world.river, &world.plans, tool, s).is_err()
            || world.plans.len() >= crate::plans::MOST
        {
            continue;
        }
        world.plan_ids += 1;
        let p = crate::plans::Plan::new(world.plan_ids, tool, s, false, &world.tuning.build);
        world.plans.push(p);
    }
}

/// Sets up the scenario `name` on a fresh world. Panics on a name it does not know.
pub fn build(world: &mut World, name: &str) {
    match name {
        // The autopilot steers from the first frame.
        "auto" => world.idle = world.tuning.camera.idle_helm,
        // A new voyage with a line of pieces marked out, then left alone.
        "queued" => {
            mark_out_a_line(world);
            world.idle = world.tuning.camera.idle_helm;
        }
        // A well-built boat with three crew, left alone.
        "homestead" => {
            homestead(world);
            world.idle = world.tuning.camera.idle_helm;
        }
        // The same boat with every hull cell leaking and wood to fix them.
        "leaky" => {
            homestead(world);
            for c in &mut world.boat.cells {
                if c.floor == 0 {
                    c.leak = 2;
                }
            }
            world.idle = world.tuning.camera.idle_helm;
        }
        // The same boat with nothing to eat or drink and nowhere to fish.
        "hungry" => {
            homestead(world);
            world.stores = Stores::new(30, 10, 10, 0, 0);
            let fishing: Vec<(i32, i32)> = world
                .boat
                .cells
                .iter()
                .filter(|c| c.room == Room::Fishing)
                .map(|c| (c.col, c.row))
                .collect();
            for (col, row) in fishing {
                world.boat.set_room(0, col, row, Room::Deck);
            }
            world.idle = world.tuning.camera.idle_helm;
        }
        // The homestead boat a little before the fork after landmark number N:
        // `fork1`, `fork3` and so on.
        other if other.starts_with("fork") => {
            world.dog_mile = u32::MAX;
            world.steamer_mile = u32::MAX;
            let n: u32 = other[4..]
                .parse()
                .unwrap_or_else(|_| panic!("no scenario named {other}"));
            let fork = crate::forks::of(world.river.seed, n)
                .unwrap_or_else(|| panic!("no fork after landmark {n}"));
            homestead(world);
            world.idle = world.tuning.camera.idle_helm;
            move_to(world, n + 1);
            let center = world.boat.center();
            let x = fork.x0 - 1400.0;
            let y = world.river.center(x);
            world.boat.pos += vec2(x - center.x, y - center.y);
            world.flotsam.items.clear();
            world.flotsam.spawned_to = x - 300.0;
            world.landmarks.next = n + 1;
            world.camera_y = y - crate::VIEW_H * 0.5;
            world.step_camera_now();
        }
        // The homestead boat a little before the town after landmark number N,
        // with a few coins to spend: `town0`, `town2` and so on. `fares0` and
        // the like have two guest bunks and another crate as well.
        // The homestead boat with the pieces of `comforts.rs` on it.
        "comforts" => {
            homestead(world);
            world.purse.plans = crate::comforts::PLANS.iter().map(|p| p.0).collect();
            for col in 12..15 {
                for row in 3..6 {
                    put(world, Tool::Hull, 0, col, row);
                }
            }
            for (room, col, row) in [
                (Room::Stove, 12, 3),
                (Room::Tub, 13, 3),
                (Room::Shelf, 14, 3),
                (Room::Lantern, 14, 4),
                (Room::Coop, 12, 5),
                (Room::Flowers, 14, 5),
            ] {
                put(world, Tool::Room(room), 0, col, row);
            }
            world.idle = world.tuning.camera.idle_helm;
        }
        other if other.starts_with("town") || other.starts_with("fares") => {
            let with_room = other.starts_with("fares");
            world.dog_mile = u32::MAX;
            world.steamer_mile = u32::MAX;
            let n: u32 = other[if with_room { 5 } else { 4 }..]
                .parse()
                .unwrap_or_else(|_| panic!("no scenario named {other}"));
            let town = crate::towns::of(world.river.seed, n)
                .unwrap_or_else(|| panic!("no town after landmark {n}"));
            homestead(world);
            if with_room {
                for col in 12..14 {
                    put(world, Tool::Hull, 0, col, 3);
                    put(world, Tool::Hull, 0, col, 4);
                    put(world, Tool::Room(Room::Bunk), 0, col, 3);
                }
                put(world, Tool::Room(Room::Crate), 0, 5, 3);
                put(world, Tool::Room(Room::Table), 0, 9, 4);
            }
            world.idle = world.tuning.camera.idle_helm;
            move_to(world, n + 1);
            let center = world.boat.center();
            let x = town.quay().0 - 700.0;
            let y = world.river.center(x);
            world.boat.pos += vec2(x - center.x, y - center.y);
            world.flotsam.items.clear();
            world.flotsam.spawned_to = x - 300.0;
            world.landmarks.next = n + 1;
            world.purse.seen = n;
            world.purse.coins = 150;
            world.camera_y = y - crate::VIEW_H * 0.5;
            world.step_camera_now();
        }
        // The homestead boat a little before landmark number N: `near0` to `near9`.
        other if other.starts_with("near") => {
            world.dog_mile = u32::MAX;
            world.steamer_mile = u32::MAX;
            let n: u32 = other[4..]
                .parse()
                .unwrap_or_else(|_| panic!("no scenario named {other}"));
            homestead(world);
            world.idle = world.tuning.camera.idle_helm;
            move_to(world, n);
        }
        other => panic!("no scenario named {other}"),
    }
}
