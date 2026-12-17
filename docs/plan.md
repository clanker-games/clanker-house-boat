# House Boat: plan

## Status

Read this first. Update it and commit before a session ends.

- In hand: M7.
- Done: M1 (river, drift, autopilot, drawing), M2 (flotsam, hooks, stores, fishing, clock), M3 (build mode, costs, floors over stairs, the crew's own building plan while watched), M4 (crew needs, jobs, walking with stairs, sleep, leaks and repairs, planters, rain into barrels, weather, night lights, the log), M5 (bare cells come away unless they hold up a floor or split the boat, the floor view, lookouts reach further, 16 px cells with redrawn rooms and crew), M6 (the seven landmarks by mile, laps after mile 13, straight reaches where they need it, `nearN` starts).
- Next: M7, watching, saving and teaching.
- Known wrong: nothing yet. Nothing has been played in a window; the cloud machine has no display or sound device.

## Milestones

Each milestone ends with `cargo test` and `cargo lint` passing, a screenshot in `shots/`, and a push to main.

### M1. The river and the drift

- The river made from the seed in reaches: centerline, width, banks, region colors.
- The boat (a fixed 5×3 hull) drifts with the current; arrows steer up and down; the autopilot steers when there is no input.
- The camera follows the boat, whole pixels.
- Water, banks and trees drawn; rocks in rapids.
- Check: the boat never moves upstream; the autopilot keeps it in the water for 20 minutes of game time on several seeds; determinism and restore checks.

### M2. Flotsam and stores

- Flotsam spawned along the river from the seed: driftwood, crates, barrels, bundles.
- Click to hook, or touch to pick up. Stores with a cap from crates.
- HUD: stores, mile, time of day.
- Check: hooking adds to the stores; stores never pass their cap; flotsam is dropped once passed.

### M3. Building

- Build mode: a bar of rooms, a cursor on the grid, costs.
- Hull cells that grow the boat, and the rooms of floor 0.
- Check: a build costs what it says, can only touch the boat, refuses when stores are short.

### M4. Crew and living

- Crew with food, water and rest; jobs picked by priority; walking between cells.
- Day and night with lights; weather; rain barrels; leaks from bumps and storms, repaired with wood.
- Fishing, planters, the stove.
- Check: a crew left alone for two days on a well-built boat stays fed; with no food they slow but nothing breaks.

### M5. Floors

- Floors 1 and 2, stairs, support from below; the floor view.
- Sail, lookout, upper planters.
- Check: a cell cannot float in the air; removing a cell under another is refused.

### M6. Landmarks and regions

- Regions with their colors and banks.
- The landmarks of the design, placed by mile: landing, sunken barge, market, lock, low bridge, heron colony, lighthouse.
- Check: a run reaches each landmark in order; each landmark's effect happens.

### M7. Watching, saving and teaching

- Watch mode after 20 s idle; the happenings log; wildlife and bank life drawn from the seed.
- Save slots; saves at dawn and after landmarks.
- A first lesson and the hint bar.
- Sounds for the main events.
- Check: a save loads to the same boat; a long idle run keeps going without input.

### M8. A long voyage

- A bot plays an hour of game time, building as it goes; tune costs and rates from it.
- Check: the long run reaches mile 13 with a crew of 3 or more and nothing stuck.
