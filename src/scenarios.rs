//! The starts that tests and `sim` begin from, named by `start` in the tuning.

use crate::World;

/// Sets up the scenario `name` on a fresh world. Panics on a name it does not know.
pub fn build(world: &mut World, name: &str) {
    match name {
        // The autopilot steers from the first frame.
        "auto" => world.idle = world.tuning.camera.idle_helm,
        other => panic!("no scenario named {other}"),
    }
}
