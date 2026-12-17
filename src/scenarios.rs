//! The starts that tests and `sim` begin from, named by `start` in the tuning.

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

/// Sets up the scenario `name` on a fresh world. Panics on a name it does not know.
pub fn build(world: &mut World, name: &str) {
    match name {
        // The autopilot steers from the first frame.
        "auto" => world.idle = world.tuning.camera.idle_helm,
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
            let fishing: Vec<(i32, i32)> =
                world.boat.cells.iter().filter(|c| c.room == Room::Fishing).map(|c| (c.col, c.row)).collect();
            for (col, row) in fishing {
                world.boat.set_room(0, col, row, Room::Deck);
            }
            world.tuning.build.auto = false;
            world.idle = world.tuning.camera.idle_helm;
        }
        other => panic!("no scenario named {other}"),
    }
}
