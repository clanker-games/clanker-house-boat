# House Boat: plan

## Status

Read this first. Update it and commit before a session ends.

- In hand: M20 to M30 of 2026-12-18 (fishing, forks and the river map, phones, sounds, towns, more to buy in towns, tolls, building bit by bit, one pace and stops at the bank, a slower build and a clearer way up, and the two sharing the crew).
- Done: M1 (river, drift, autopilot, drawing), M2 (flotsam, hooks, stores, fishing, clock), M3 (build mode, costs, floors over stairs, the crew's own building plan while watched), M4 (crew needs, jobs, walking with stairs, sleep, leaks and repairs, planters, rain into barrels, weather, night lights, the log), M5 (bare cells come away unless they hold up a floor or split the boat, the floor view, lookouts reach further, 16 px cells with redrawn rooms and crew), M6 (the seven landmarks by mile, laps after mile 13, straight reaches where they need it, `nearN` starts), M7 (save slots and saves at dawn, landmarks and the lock; event sounds and the river and rain voices; the crew panel after 30 s idle; the first-trip lesson; castaways who join when there is a bed; HUD panels that hold over fog), M8 (the crew's plan keeps growing the boat with its crew up to eight, beds for each, more floors; the landing fisher joins on later laps only with a bed spare; cabins rest nearly as well as beds; ducks, deer, sheep, jumping fish and gulls; an hour-long voyage test), M9 (three more landmarks: the old mill, the rope ferry and the lantern festival, so a lap is ten landmarks over 20 miles; log lines wrap clear of the crew panel), M10 (the anchor of the design: {b} or its button holds the boat for up to a minute, then it drags free and rests), M11 (fireflies on dry nights and the moon on the water on clear ones), M12 (the ship's dog, found in the river around mile 6), M13 (seasons every four days: autumn colors, winter snow and bare trees, spring blossom; looks only), M14 (berry bushes and reed beds picked from the bank as the hull brushes past, the shore things of the design; stops at the bank in M28 took its place), M15 (a paddle steamer overtakes every six to ten miles, close alongside, without touching the hull), M16 (later laps change a little: a fuller barge, a bigger parcel, more herons, festival colors in turn; chimney smoke in the old town), M17 (evenings: the crew gather by a lantern or the stove for a fiddle tune, with its own music voice), M18 (lightning in summer storms with thunder that follows, near or far), M19 (winter ice floes the helm steers round, one leak a floe that touches; fish bite less in winter); after it, the crew's plan finishes the top floor as a roof garden, and ripe planters wait for room in the stores; folk on the banks by day; a card for the crew member under the pointer; lamps that fade with the daylight; the name of what is afloat under the pointer; the crew dress the boat with bunting, flower boxes, paint, a towed rowboat, a flag and a string of lights when the stores are full; a hot air balloon over the river on some fine days; right and left set the pace up to eight times (taken out in M28); bottles with notes from a boat that went before; a snowman on deck in winter and geese in autumn; spring rain floods the river faster and brown with more driftwood; gulls that sit on the top floor's rail; a tally of hauls on the crew panel; rainbows the morning after rain and shooting stars on clear nights; a voyage log on Z with the notes found; otters and kingfishers, milestones (seventeen, the last two for a long watch), northern lights, a regatta, a wedding on deck, birthdays with a party hat, snow on the deck in winter; more dressing: a towed rowboat, a flag and a string of lights; the dog barks at gulls, a title card, leaves and petals on the water, summer dragonflies, breath, scarves and hats in the winter cold, rain rings on the water, morning mist in spring and autumn, paging through the bottle notes in the log, fireworks over the lantern festival after dark, yesterday's miles on the dawn line, kites over the farmland, lambs in spring, the crew waving to the steamer, children swimming on summer afternoons, lily pads and frogs in the marsh, skaters on frozen ponds in winter, bats at dusk, washing hung out on fine days, shoals of fish under the water, cloud shadows sliding over on clear days, stars glinting on the water at night, bonfires on the banks on autumn evenings, and yellow rain hats for the crew.
- Art pass (2026-12-22): trees, rocks, banks, ground, river depths, fog, houses with lit windows, fields, bridge, lighthouse, the hull with a round bow and a near side, every room, the people, and the top bar. A frame takes about a sixth longer to draw than before it (8 to 10 ms on the cloud machine). Left as they were: animals, the steamer, the market's rafts, the lock's gates, the sunken barge and the book's pages.
- Next: play it in a window and hear it; tune sizes, speeds and sound levels by eye and ear. An hour left alone reaches mile 43 with 8 crew and about 105 cells, the boat finished at about 200 by 98 minutes, three hours mile 140, day 46, with 16 of the 17 milestones, and a fourth hour from that save mile 185, day 61, with the stores full and the crew mostly at rest; whether that pace feels right is the owner's call. `saves/three-hours-in.json` starts the window there. Those numbers are M29's own run; with M28's stops and M30 the boat is finished by about 2.6 hours and three hours reach mile 102 (M30).
- The menu's own look (2026-12-31): the owner picked the boat cut open from two pictures. `src/menu.rs` draws the menu Esc opens, `tests/menu.rs` checks it. Not seen in a window or on a phone yet.
- Known wrong: nothing yet. The owner heard every sound but `mop` and `broom` (M32) on 2026-12-22 (M33); those that were bad were made again until "they all sound good". Their levels are set by `cargo sim sound` numbers. A three-hour mix peaks at full scale for one 0.05 s window, after the knock and lock thuds were turned down; the fourth hour peaks at 0.79.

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
- The landmarks of the design, placed by mile: landing, sunken barge, market, lock, low bridge, heron colony, lighthouse, old mill, rope ferry, lantern festival.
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

### M20. The rod

- `{a}` is the rod: the cast meter, the float, nibbles and the bite, the strike, the fight with its tension bar, runs that snap a line reeled through them, slack that loses the fish.
- Twelve kinds by region, season, night and fishing holes, with weights; food by weight; junk.
- The voyage book on `{shift}` with its pages turned by left and right: the log and the fish book. The crew's catches fill the book too.
- Check: a patient player lands most fish in a test; tests for the strike too soon, too late, a snap, slack, build mode and watching; the book kept in a save.

### M21. Forks and the river map

- Five forks a lap after every other landmark: the river widens round a wooded island; both ways meet below it. Six ways (timber, wreck, orchard, reeds, spring, fishing hole), two different ones per fork from the seed.
- Down each way most flotsam is its good; a fishing hole makes the crew's catches come twice as often.
- The river map as the book's first page, with picks by up and down or a tap; the helm's own pick by the scarcest good, told in the log and kept.
- Steamers, regattas, ice and the water life keep off the islands.
- Check: tests for the island and lanes, the helm taking either way without grounding, the auto pick, the map's keys and taps, the flotsam share, and determinism.
- Each way's find, halfway along the island: drawn on the island's edge, taken once with a log line, a popup and the good (10 wood, 8 scrap, 10 food, 6 cloth, 30 water or 8 fish-food, 2 more a lap up to 6). Check: a test that it comes aboard once on either way.

### M22. Phones

- The engine's touch controller covers every control: the d-pad for pace, pages and the map's picks, A the rod, B the anchor, Start build mode, and a Shift button (`TOUCH_SHIFT`) for the book. A tap is a click and stays the pointer, so it shows a crew card or a floating thing's name.
- Taller HUD buttons (17 px) and a 12 px slop round floating things for a fingertip; the book's tabs take a tap; the first trip's hints say tap or click.
- `TOUCH` stays `Untried` until someone plays it on a phone; then `const TOUCH: Touch = Touch::Controller;` in `impl Game for World`.
- Check: tests for the button sizes, a tap wide of a floating thing, a tap on the crew, the Shift button. Not played on a phone: the wasm32 target is not installed here, and `cargo ship web` needs wasm-bindgen-cli.

### M23. The angling match

- At the floating market a match opens for six hours of the clock: the rival's fish is the best of three long casts the river there would give (never a minnow, at least 30% up its kind's range). Every fish landed aboard is weighed, the rod's and the crew's.
- The market bell: beat the rival for 6 cloth and 4 scrap (2 more each a lap, up to 6), else a jar of honey (4 food); log lines for taking the lead and the result; a line under the top bar while it runs.
- The crew alone won 27 of 48 first- and second-lap matches in a sim sweep, and 1 of 5 over a three-hour idle run (seed 3); the rod makes a win likelier.
- Saves keep the match, the map's picks and the find taken.
- Check: tests for opening and closing on the crew's catches, a win, second place, junk not weighed, the save.

### M24. Towns and the chandler's

- A town on a bank after every other landmark, five a lap, between the forks at 55% of the way to the next landmark; sixteen names, none twice in sixteen towns. Two rows of houses, a stone quay with two jetties, stalls with crates of the wanted goods, a name board, townsfolk who wave as the boat nears, lamps at night. Fields, houses and trees keep off the town's ground.
- Each town pays three times the going rate (wood, food and water 1 coin, scrap 2, cloth 3) for two goods, the first the good of one of the ways of the fork just above it. The helm keeps to the town's bank, clear of the jetties, as it drifts past.
- At the quay the crew sell every 200 steps: wanted goods down to half their room (60% for food and water), others only above 90% full and down to 75%, up to 10 at a time. Water or food under a fifth of its room is bought at twice the rate, up to 6.
- Coins on the stores panel, popping up over the boat; sounds for coins, a bought look and the ship's bell.
- The chandler's sells three of eight looks: bell, weathervane, paper lanterns, swan, and blue, red, green and gold paint (60 to 240 coins). Bought on the TOWN page of the book at the quay; watched crew buy one look a town, the cheapest they lack, keeping 20 back, on the first sale turn they can pay for it. The looks are drawn on the boat; the lanterns glow at night and the vane turns faster in storms.
- The map marks each town with its name and wants. Saves keep the purse and the looks; the three-hours-in save still loads. `townN` sim starts.
- A three-hour idle run (seed 5) on the fix: 23 towns, 146 sales, five looks bought by the crew by about mile 50 (all but a second paint), mile 137 with 269 cells built as before, no panic, sound peak 0.93 with no clipping. The coins pile up after that, 7,390 at three hours, with nothing left to buy; more to spend them on is the next question.
- Check: 14 tests in tests/towns.rs (placement, names, wants from the fork, 3x pay, selling while drifting past, keeping back, restocking, buying rules, the crew buying with full stores, the page by key and tap, crew buying, drawing, the map, the save).

### M25. More to buy in towns

- The shipwright's: each town fits two of four fittings, each in three grades bought in order, 5,120 coins for all twelve. Fishing tackle (150, 350, 700) cuts the wait between bites, for the crew and the rod, to 80%, 65% and 50%. Hook ropes (120, 300, 600) reach 15%, 30% and 45% further. Copper (200, 450, 900) turns away 30%, 50% and 70% of the leaks from ice, rocks and storm waves, and shows on the hull. Rain canvas (100, 250, 500) fills the barrels 1.25, 1.5 and 2 times as often.
- The cookshop: a hot supper for the crew, 8 coins a head, once a town; it fills food and water and rests them a little.
- Fireworks: 150 coins a box, once a town and at most two waiting; the crew set one off from the deck on the next clear night between 9 and 11 PM.
- The TOWN page lists seven wares: three looks, two fittings, the supper and the fireworks, by key or tap. Watched crew buy one a sale turn, never when food or water is short to buy: a look they lack, then the cheapest next fitting keeping 20 back, then a supper and a box of fireworks while keeping 150 back.
- Saves keep the fittings, the fireworks waiting and what was bought where; old saves load with none.
- A three-hour idle run (seed 5): 24 towns, 147 sales, 50 buys (five looks, eleven fittings, eleven boxes of fireworks set off, the rest suppers), mile 139 with 271 cells built, no panic, sound peak 0.81 with no clipping. Coins at each half hour: 236, 260, 268, 522, 380, 998 (8,264 earned, 7,266 spent); before this, 7,390 at three hours. The last fitting, a copper bottom at 900, was still to buy at three hours. A fourth hour from that state: the copper bottom bought by 3.5 hours (1,031 coins), then 1,545 at four hours, with only suppers and fireworks left to buy; coins climb again at about 1,000 an hour once fully fitted. Something that keeps costing past that is the next question.
- Check: 12 tests in tests/fittings.rs (wares, grades in order, each fitting's effect, supper, fireworks by night only and not in rain, crew buying and keeping back, the page by key and tap, copper drawn, the save).

### M26. Tolls

- The owner asked for an ongoing cost, such as tolls through some places, that never blocks a boat short of coins.
- The lock keeper takes dues as the gates open, the bridge keeper as the boat goes under the low bridge, and the ferryman as he drops his rope. A keeper on one way round every fork but the first takes a toll from boats that go that way; the map shows TOLL and its price on that way, and the fork's line in the log says so when the helm takes it. The helm still picks its way by the stores, not the toll.
- Priced by the hull, so a bigger boat pays more: a coin a hull cell at the lock, half that at the bridge and the ferry, one and a half on a toll way, at least 5. A "-N" rises from the boat as it pays.
- A toll never holds the boat: with too few coins the keeper waves it through and takes nothing. Saves keep what was paid and waived; old saves load with none.
- A four-and-a-half-hour idle run (seed 5): coins at each half hour 378, 294, 284, 224, 404, 480, 287, 363 and 339; 11,868 earned, 11,529 spent, 3,571 of it in 34 tolls, one waived. 32 towns, 59 buys, mile 213, 17 milestones, no panic, sound peak 0.91 with no clipping. The last fitting, the copper bottom at 900, was not bought in that time: the tolls take the coins that would have saved for it. Lighter tolls would let it come; that balance is the owner's call.
- Check: 7 tests in tests/tolls.rs (prices by hull, the toll ways, the lock's dues and its "-N", a short purse waved through with the boat not held a step longer, the bridge and the ferry, a toll way and a free way round a fork, the save).

### M27. Building bit by bit

- The owner asked that building not happen at once: once build mode shuts, each piece shows as an outline and the crew carry goods from the stockpile to it so it is built out slowly.
- A piece placed in build mode is a plan: a dashed outline (planks fill in on new hull as the work goes), the goods carried so far in its corner and a bar under it. Its cost is set aside, not taken: the stores still hold it, but build mode, the bar and the crew's plan count only what is not spoken for, and the towns sell only that. REMOVE on an outline lets it go and puts back what was carried. Pieces marked over each other go up in order; placing is checked against the boat as it will be.
- While build mode is open nobody starts on a piece. Then a free hand walks to the crates, takes up to 2 goods (`build.carry`), carries them to within two cells of the piece and sets them down; once all its goods are there, one or two hammer it up for 90 steps and 20 more a good (`build.work_steps`, `build.work_per_good`). A piece nobody is on calls the crew off the rail after 2 s and off the rods once a fish is in, while food is above a third. Needs, sleep and leaks still come first.
- The crew's own plan marks out up to two pieces at once, one more for every three aboard. It keeps the open boards of each floor in one piece, grows the hull off open boards, and a piece boxed in by crates is reached by climbing over them, so none is left with no way to it. Someone a piece goes up under steps aside.
- Sounds: a soft drag as a piece is marked out, a thud as goods are set down, a knock for each hammer blow; the built sound as before.
- Saves keep the plans and what the crew carry; old saves load with none.
- A three-hour idle run (seed 5): 270 pieces marked out by the crew and 270 built, none dropped or stuck; half went up within 12 s of being marked, nine in ten within 99 s, the slowest in 120 s. The boat was finished (199 cells, 8 crew) by 68 minutes, after which the crew rest; mile 139 at three hours as before, 16 milestones, no panic, sound peak 0.90 with no clipping. Before this the same seed also built 270 pieces in three hours. `saves/three-hours-in.json` loads and sails on.
- Check: 5 tests in tests/plans.rs (an outline that holds its goods back and refuses what is spoken for, the crew carrying and building it bit by bit after build mode shuts, REMOVE giving back what was carried, a boxed-in piece still built, the crew's own pieces); the build-mode and mouse tests now mark out and wait for the crew.

### M28. One pace, and stops at the bank

- The owner asked (2026-12-19) for no speeding time up, as it takes away from the casual feel, and for goods to come from stopping at places on the bank, picking berries or chopping trees, in place of a lot out of the river. The slower building and a clearer way upstairs, asked at the same time, are M29.
- One pace: right and left no longer speed the river up to 2, 4 or 8 steps a frame, and the >>X mark is gone. `World.speed` and `MAX_SPEED` are gone; a save that kept a pace loads and drops it.
- Stops (`src/moor.rs`): with a patch beside the hull, within 22 px of the bank, the anchor button reads MOOR and `{b}` ties up. The boat holds still, a plank goes over from the open boards nearest the patch, and ropes run to stakes. Up to three free hands (not hauling or building, fed, watered and rested enough) walk to the plank, cross, and work the patch a good at a time (berries 2 s, reeds 2.5 s, a log 3.5 s), carrying 4 back aboard a trip and going again. A bar over the patch fills as it is stripped. The stop ends when it is bare, its good is full, 90 s have gone, or nobody has been ashore for 12 s; `{b}` (the button reads LEAVE) calls everyone back early. Once all are aboard the boat casts off and the patch stays picked. Those ashore come back when low on food, water or rest.
- Patches: berry bushes (8 food, bare in winter), stands of three trees (12 wood, chopped to stumps one by one) and reed beds (8 cloth), several kinds a region: trees mostly in the hills and pines, berries in farmland, reeds in the marsh and delta, none in town.
- Left alone, the helm steers along the bank for the next patch whose good is under 70% of its room (90% for food) ahead of anything afloat, and ties up by itself from 6:00 to 20:00, not within 15 s of the last stop, never near a landmark or with a steamer by. `shore.auto` in tuning.toml turns that off (tests of other things use it).
- The river brings much less: driftwood 1 or 2 (was 2 to 4) and a third as often, no wood and 1 food in a crate, baskets and bundles 1 or 2 and rarer (no bundles up in the hills, pines and farmland), floating things 100 px apart on average (was 70). Kept as they were: barrels (water), scrap, castaways, the dog, bottles; each fork's way brings its own good 80% of the time (was 70%), as a place to go for one thing.
- Also: the crew leave the rail, the rods or a tune to eat or drink when they are low and there is some aboard.
- A first-stop lesson shows when a patch first comes in reach: `{b}` to tie up, then that the crew go ashore and `{b}` calls them early.
- Sounds: an axe for each log, the rustle as before for berries and reeds, a thud as the plank goes over, the rope as it comes in. Not heard by ear.
- Two three-hour idle runs (seeds 1 and 5): 77 and 80 stops, tied up 21% of the time; the boat finished (199 cells, 8 crew) by about two and a half hours (was 68 minutes); mile 109 and 107 (was about 139). Wood came 610 and 703 from the bank against 510 and 449 from the river; food never ran out (planters and fishing keep it high, so the idle helm seldom stops for berries); water never ran out; wood ran out 6% and 10% of the time while the boat was building, cloth 3% and 5% of the time in the first hour. Nobody went without for long: a crew member under 5% food or water about 0.3% of the time. A dev-profile run of the same found no overflow or broken invariant. `saves/three-hours-in.json` loads and sails on half an hour, 3 stops, sound peak 0.77, no clipping.
- Check: tests/moor.rs (5: tie up with `{b}` and call back, a patch picked clean into the stores, the idle helm's stops, a save with crew ashore, no stops by night or straight after one), tests/shore.rs (stops along the banks, trees on land), tests/speed.rs (one step a frame).

### M29. A slower build and a clearer way up

- The owner played it and found building too fast, and building upstairs hard to figure out.
- Slower: a trip carries one good (`build.carry` 1, was 2), the crew walk at 60% of their pace with goods in their arms (`build.laden_walk`), and a piece takes 600 steps and 150 more a good to hammer up (`build.work_steps`, `build.work_per_good`, were 90 and 20), shared by up to two. Left alone, the crew mark out a piece of their own every 15 s at most (`build.auto_every` 900, was 600). On a new voyage's boat a stair placed by hand is up about 37 s after build mode shuts and the floor over it about 62 s; before, a handful of pieces took about 16 s together. The hammer knocks every second, not two-thirds of one, and 3 dB quieter.
- The way up: a new floor still starts over stairs, but build mode now shows it. A green arrow stands over each stair with nothing over it yet, on its own floor and on the floor it leads to; the next floor's tab blinks once stairs lead to it; going up to a bare floor picks the floor tool, so its places show at once; the stairs, the floor and its refusal say what comes first. The first time the player looks up a floor or picks the stairs with nothing above the deck, the going_up lesson walks through it: stairs on the deck, {b} or the tab up a floor, floor over the stairs, shut build mode. It never starts on a boat already up a floor.
- A long run found the crew boxed in on floor 1: their own plan had put planters on both stair tops, cutting the floor off. The cell over a stair now takes only what can be walked on (`Refusal::Landing`), and anyone left standing on a piece that cannot be walked on climbs down onto open boards before anything else.
- A three-hour idle run (seed 5): 271 pieces marked out by the crew and 271 built, none stuck; half went up within 33 s of being marked (12 s before), nine in ten within 115 s, the slowest in 170 s. 106 cells at an hour (147 before), the boat finished (199 cells) by 98 minutes (68 before); mile 137 at three hours, 16 milestones, no panic. The mix touches full scale once, for 0.05 s at 82 minutes, where the hull's knock on a bank and a crate landing fell on the same step with the rain loud; the hammering is not in it (5,580 knocks, at most three on a step).
- Check: tests for the landing rule, a member climbing off a planter, the going_up lesson and its not starting on a boat already up, and stairs then the floor over them going up in turn with the floor tool picked on the way up.

### M30. Stops and the slower build share the crew

- With M28 and M29 together, a two-day homestead run had the crew hammering or ashore all day: 2 or 3 fish caught and no evening tune (seeds 1 and 5), where each alone fished 5 to 9 times. The owner wants a calm boat to watch, so fishing and the tune come back.
- With three or more aboard, nobody at the rods and food under two thirds of its room, one goes fishing before the building, and is not called off the rods by a piece. Of an evening, where there is a lantern, only one keeps at the building and the rest sit for the tune.
- While a piece waits, a stop for berries or reeds sends one ashore (`moor::WHILE_BUILDING`); a stand of trees still takes up to three, as wood is what the building eats. On a stop the helm made by itself, nobody is taken from a tune or from the last rod. A stop asked for with `{b}` takes anyone idle and waits for a free hand up to 90 s, where the helm's own stops give up after 12 s.
- With a fork ahead, the helm steers only for patches on the bank of the way it takes, so a patch on the other bank no longer pulls it round the wrong side of the island.
- Two days from the homestead (seeds 1 and 5): 12 fish each and a tune both evenings (2 or 3 fish and none before); lowest food 0.17 and 0.06 (0.04 and 0.07 before).
- Three-hour idle runs (seeds 1 and 5), before then after: fish caught 22 then 28, 19 then 31; tunes 44 then 44, 32 then 46; boat finished (199 cells) by 152 then 154 min, 152 then 158 min; mile 104 then 102, 105 then 102; stores out of wood 8.8% then 7.0%, 1.7% then 5.9% of the time, food and water never; a crew member under 5% food or water 0.28% then 0.60%, 0.09% then 0.10% of the time.
- Check: the two-day crew test as it was (more than 3 fish). Tests that wait for a landmark, a town or the steamer by a fixed step now run with `shore.auto` off, as M28's landmark tests do; the stairs-then-floor test waits 16,000 steps (was 12,000), as only one builds of an evening.

### M31. The crew keep the boat, the player grows it

- The owner asked (2026-12-20) for a line between upkeep and growth: the crew keep gathering what is needed, cooking, mending, fishing, doing chores and taking their leisure, and sell what is over for income, but no longer build beds, rooms or floors of their own accord, as that takes away the player's part. With it: a small stove from the start, the crew asking for what they lack, spending left to the player, and the boat tying up at a town for the crew to walk in and trade.
- Growth is the player's: the crew's own plan is gone (`build.auto` and `build.auto_every` are read from old snapshots and ignored). They build only what the player marked out.
- A line of pieces: a piece the stores cannot pay for yet is marked out all the same (it was refused before), up to 40 at once (`plans::MOST`, `Refusal::Queue` past it). In order, each piece takes what it is owed from what the stores spare; one that cannot be paid for in full waits, drawn with a fainter outline, and build mode says "waits in line: the crew fetch what it lacks" with the cursor amber. The crew carry to it as goods come, never taking the last 4 wood (`build.keep_wood`), kept for leaks. The helm's stops at the bank go by what is not set aside, so a line waiting for wood sends it to the trees.
- Asks (`src/asks.rs`): every 10 s the crew look at what the boat lacks and one asks, at most three open: a bed (at night, more aboard than beds), a stove (none, or more than four aboard a stove), a crate (a good at the crates' room), a barrel or a planter (water or food under a quarter and few of them), hull (under two open boards), a lantern (an evening with none and two or more aboard). A log line, a bubble with the piece over who asked for 6 s, a blinking mark on BUILD, a mark on the bar's slot and the bar's line ("ASKS: Ada sleeps on the boards"). Opening build mode on an ask not yet seen picks its piece and puts the cursor at `build::best_spot`. Marking that piece out answers it; it also goes once what it was about has passed, and is not asked again for two minutes. Saves keep them.
- The stove: a new boat has one. A meal fills 0.55 and up to 0.2 more cooked; a stove cooks for four, so with more aboard the meals fill less.
- Selling keeps 60% of each good's room (`trade.keep`, one share for all goods, was half of a wanted good and three quarters of the rest once nearly full) and everything set aside for pieces marked out.
- Spending is the player's: the crew no longer buy looks, fittings, suppers or fireworks. They still buy food or water under a fifth of its room, and tolls are paid as before.
- Towns on foot: by day (6:00 to 20:00), the first time the boat comes within 48 px of a town's quay (past the jetties) with trading to do, it ties up there, watched or not; a plank goes over at the end nearest the town's middle. Up to three free hands, fed and rested enough, each take up to 5 of the good that sells best, cross, walk to the stall of a good the town wants or the chandler's door, trade for 100 steps (a coin turns in the hand), and walk back; coins rise where they sold, and food or water bought comes aboard in their arms. One goes to buy when there is nothing to sell. Those worn out turn back with what is unsold. The boat casts off once nothing is left to trade and all are aboard, or after 90 s; `{b}` at a quay ties up to shop and LEAVE calls them back. By night the boat drifts past. The crew panel says "in town".
- Leisure: with the larder full, one of the crew may sit at a rod from 14:00 to 18:00 for a fish or two and let it go back; it still goes in the fish book.
- Starts: `start=queued` is a new voyage with a line of 36 pieces marked out as a player might (hull, three beds, crates, planters, a barrel, lanterns, a fishing spot, stairs and four floor cells with a cabin, a sail), then left alone.
- Three-hour idle runs. Left wholly alone (seeds 5 and 1): the boat stays as it started (15 cells, crew of 2, the landing fisher), mile 98 and 99, 11 and 10 town stops, 65 and 69 sales for 1,229 and 960 coins, 277 and 369 paid in tolls and nothing else spent, so 952 and 591 coins at three hours; 163 and 149 fish, 60 and 59 tunes, 8 and 9 stops at the bank; nobody at zero food or water; the asks open at the end are a bed, a lantern and a crate. With the line of 36 (seeds 5 and 1): all 36 built by 32 and 37 minutes, 34 cells and a crew of 5, mile 103 and 99, 9 and 13 town stops for 1,570 and 2,134 coins, 949 and 1,646 left after tolls, 220 and 269 fish, 45 and 50 tunes, tied up at a town 5% and 9% of the time and at the bank 5% and 6%; someone at zero food or water 0% and 0.08% of the time; the asks open at the end are a bed, a second stove and a crate.
- Check: tests/asks.rs (5: the small stove, the bed ask with its bubble, marks and build mode pointing at it and going once marked out, the stove ask, an ask passing, the save), tests/plans.rs (a short piece goes in line, the line's end, the crew mark out nothing of their own, a line short of wood built out from the bank, the wood kept for leaks), tests/towns.rs (tying up and walking in to sell, the boat held at the quay, drifting past by night, no look bought with coins to spare, the reserve for the line), tests/fittings.rs (the crew buy no wares), tests/crew.rs (a rod of an afternoon with the larder full); the long build watch, the hour's voyage, the stops test and the milestones now start from the line.

### M32. Chores and pastimes

- The owner asked (2026-12-21) for more the crew can do day to day, cleaning the boat and the like, to pass the time when there is little to do. Before this the crew of an idle boat spent 41% to 45% of their waking time standing at the view.
- Chores (`src/chores.rs`), each from the state of a cell: `BoatCell.dirt` (a point a cell walked over, 3 a fish by the rods, 8 back from the bank, leaves in autumn and snow in winter, a point a second off in the rain), `wet` from the mop, and `tended`, the day it was last seen to. Mopping or sweeping at 14 (28 under another floor), up to six boards in a go; beds from 6:00 to 13:00 once slept in; planters, lanterns (from 14:30) and the stove once a day; the net every two days; crates, barrels and stores every three; the washing out from 7:00 to 12:00 and in from 15:00 to 18:00 on dry days outside winter. The nearest that is due is taken, the washing before the rest.
- Pastimes: reading, whittling, cards, feet in the river, the spyglass, a nap, the dog, 10 to 20 s each, never the last one again, and a favorite twice as often. In the rain they sit under a canvas; in a storm they only do what is left of the chores.
- They come after needs, leaks, carrying, building, ripe planters and one at the rods, and stop for night, hunger, a tune, a stop at the bank or in town, and, for pastimes, a piece that nobody is on. Nothing is built, bought or used up.
- Drawn in `src/chores_draw.rs`: the marks on the boards, wet planks that dry one by one, unmade beds, and what each holds. Two quiet sounds, `mop` and `broom`, not heard by ear. The log tells of one every 50 s at most. The washing on the line is now hung by someone, where it came and went by the clock.
- Three-hour idle runs, before then after. Left alone (seeds 5 and 1): at the view 44% then 2% and 45% then 4% of waking time; chores 19% and 17%, pastimes 24% and 24%; fish 160 then 153, 163 then 149; tunes 57 then 54, 54 then 58; mile 98 and 99. With the line of 36 (seeds 5 and 1): at the view 42% then 3% and 41% then 5%; chores 19% and 18%, pastimes 23% and 21%; fish 258 then 215, 241 then 230; tunes 55 then 50, 50 then 53; the line built by 28 and 33 minutes as before; nobody out of food or water for more than 0.02% of the time (0% and 0.03% before).
- Check: tests/chores.rs (10: the deck mopped and wet, boots and rain, leaves and snow, every chore and pastime coming round and drawn, giving way to leaks and building, cards for two, the dog waiting, the words fitting the panel, how a quiet crew spend their time, the save), tests/laundry.rs (hung out and taken in, and neither at night, in rain or in winter). The bottle test now looks at twelve voyages, as three of two miles each could miss by luck.

### M33. The sounds, heard by the owner

- On 2026-12-22 the owner heard all 38 sounds on the page of `cargo sim sound --page`. Good, with no word: 31 of them, among them `traded`, `joined`, `landmark`, `bought` and `fiddle`.
- What was said of the other seven, and what was done:

| Sound | The owner's words | Was | Is |
|---|---|---|---|
| `dawn` | Bad: "to "electronic"" | the `hand_bell` preset, two pure notes | one low stroke of brass: partials out of tune, the longest dying over a second |
| `gull` | Bad: "doesn't sound like a bird at all" | the `pipe` preset | a recording, `gull.wav`, with the rumble under 350 Hz taken out |
| `reel_run` | Bad, no word | the `drag` preset | 27 ticks of metal at uneven times, slowing |
| `ship_bell` | Bad, no word | the `hand_bell` preset | brass struck twice |
| `rain` | Bad: "sounds like static" | a band of steady noise | a recording of steady rain, bad too: see below |
| `gift` | Good, "traded and gift both good, but to similiar" | `bar`, the preset `traded` is | a flourish on the fiddle, the voice of the evening tune |
| `river` | Good, "a little to loud" | an energy of -24 | -27 |

- All but the river were picked from several versions by their numbers and by the engine's ear, which called the old rain "static hiss" and the old bells "a synthesizer beep" unasked. It is no judge of what is good.
- The owner heard the new ones the same day, beside other versions of each. Good: `dawn`, `gull`, `reel_run`, `ship_bell`, `gift` and `river` as they are in the game, and every other version of them but one reel, slower and lower. So none was changed for another.
- Of the bells: "all the bells sounds good but have a static -ish ending to them all". Each was cut off while it rang, which is a click. The engine now fades out a ring that its `seconds` end early, and `dawn` and `ship_bell` ring for 5.5 s and 4.2 s where they had 3.6 s and 2.6 s. `landmark`, `bought` and `whistle` are presets, so they are mended by the engine, pinned at 53c004b for it.
- With that mended: "bells still sound raspy". `dawn` and `ship_bell` had two partials 78 and 140 hertz apart, which buzz at that rate for the whole ring. Those are out, and by the numbers the buzz is a fifth of what it was or less. Three real bells and the clock of a tower are in `out/versions` beside them, with a plain tone that says whether it is the speakers.
- The rain was bad again, a recording this time: its drops stood 4 dB over the hiss between them. `rain.wav` is now rain on an umbrella, 12 s that go round, with drops 14 dB over it. Five others were on a page beside it, and the owner said nothing of them.
- The bells without the buzz, beside real ones: "those all still have a little raspy to them left. they are the "deeper / lower" sounding bells that have it", of the made `dawn` and `ship_bell`, old and new. Good: the four real bells, `landmark`, `bought` and a plain tone at 740 Hz. So `dawn.wav` is a tower's bell and `ship_bell.wav` a small bell struck twice, slowed to seven tenths. The made ones had a hum under 450 Hz, 93% of `dawn`; no bell called good has 2% there.
- Of the game's page with the four recordings in, the umbrella's rain among them: "they all sound good".
- The four recordings are CC0 and are named in `CREDITS.txt`, which `cargo ship` ships.

### M34. Passengers and parcels

- `src/fares.rs`: offers from the seed at each town, `Rider` (a `Member` marked `guest`, with a trade, a fare and how good the trip has been) and `Load` (a parcel, kept a crate). They ride on the town stops of M31: passengers walk the quay and the plank, the crew carry parcels one at a time over the plank to their crate and back to the chandler's door.
- A new room, the guest bunk (`Room::Bunk`), a book page, flags on the map, an ask, three milestones, hats and bags, eight parcels drawn in `tools/art/things.txt`.
- What they do for the boat goes through one place, `World::help` (`crew::Help`), which the next milestones add to.
- Check: tests/fares.rs (12: something for every quay and never upstream, a whole trip aboard and paid, passengers never working, the ask, both switches, a missed town, what cannot be cleared, every trade, the eggs, the save, the page by tap). `--set start=fares0` is a boat with two bunks just before the first town.

### M35. The crew grow and make friends

- `src/growth.rs`: `Skills` on each `Member` (practice in seven things, five levels), a knack each, `Bond`s in the world, and `keenest`, `better_free` and `is_the_one`, which turn "best at" into "does it". A new pastime, `Chat`, with bubbles drawn in `src/growth_draw.rs`, and the CREW page.
- Three-hour idle runs with the line marked out (seeds 1, 5, 9, 12): one clear fisher at level 3 or 4 and each other thing with someone at 2 or 3; the first level within minutes; about half the pairs friends; fish 208 to 250 (215 to 230 on main), tunes 44 (46 to 53).
- Check: tests/growth.rs (10). The cards test now looks at four boats for a day each, as the talk is one more thing to choose.

### M36. Cooking

- `src/cooking.rs`: `Kitchen` (the larder by kind, which always adds up to `stores.food`, the recipes, the pot), twelve `Dish`es with a `Perk` each, `Job::Cook` and `Job::Dine`, and the perk on each `Member` (`fed`). `src/cooking_draw.rs`: the pot on the stove, the spoon, bowls, steam and the COOK page. A new room, the table. A recipe is an eighth ware on the TOWN page. One new sound, `supper`, a ladle on a pot, not heard by ear yet.
- Three-hour idle runs with the line marked out (seeds 1, 5, 9): 88 to 90 potfuls, six to eleven different dishes; fish 192 to 217 (215 to 230 on main), tunes 47 to 58 (46 to 53), nobody out of food or water for more than 0.09% of the time.
- To keep the other pastimes: the washing comes in from 14:30, and someone at a quiet pastime may get up to join a lone card player.
- Check: tests/cooking.rs (12: the larder adding up, a potful and a bowl each, what is picked, no stove, no dearer than eating plain, the perks, every recipe found within eight towns, buying, working one out, the page, the save).

### M37. Rooms that work together

- `src/pairs.rs`: nine `Pair`s worked out from the cells each time (`partner`, `all`, `would_make`, `would_wake`), the log's word the first time the boat has each kind, and `src/pairs_draw.rs`: the chains in build mode, the bar's line and the BOAT page. `build::best_spot` leans toward a place that makes a pair.
- Three-hour idle runs with the line marked out (seeds 1, 5, 9): as M36, but 202 to 215 planters picked where it was 109 to 133, since two of them now go up by a barrel; the stores are as full.
- Check: tests/pairs.rs (11).

### M38. The four together

- Rows of the FARES and COOK pages are taller, for a thumb; two lessons (the guest bunk, the book); a crew from an old save gets its bents; what a dish does is told the first three times; the first level takes a little longer; a lone card player is joined more often and an afternoon nap is likelier.
- `check_invariants` also holds the passengers to their bunks, the parcels to their crates and the larder to the stores.
- Check: 180 fuzz runs from a fares start, a late boat and a quay with none broken; saves of main and of three hours in load and go on; tests/lessons.rs, tests/growth.rs.

### M39. Old passengers

- `src/friends.rs`: a passenger set down after a good trip is remembered (`Friend`, at most 14). A letter from them waits one or two towns further on; the first of the crew back from there brings it, half the time with a gift of their trade; it is read out at the lantern that evening, on a sheet of paper over the log, and kept on the LOG page. Three to six towns on they wait on a quay again, in place of the first offer there. One who comes back, had a fine trip and finds a crew bed free at their own town stays, with the skill of their trade.
- The LOG page names the last eight milestones, so there is room for the letters.
- A three-hour idle run with the line marked out: 11 letters and 6 to 8 old passengers back.
- Check: tests/friends.rs (6).

### M40. A cat

- `src/cat.rs`: from the third town on, by day, a black cat walks along the quay and up the plank (`Mood::Coming`). It walks over crates and tables and by the stairs (`crew::clamber`), and picks what to do by the hour: beds, crates, the table and the woodpile by day, beside the stove in the cold, beside an angler for the smallest fish, at the lantern of an evening, on a sleeper's feet or against the dog at night, and after the gull whenever it sits. A stretch after every nap. It changes nothing but a passenger's pleasure in the trip.
- Six frames in `tools/art/things.txt`.
- Check: tests/cat.rs (5).

### M41. Pieces from plans

- `src/comforts.rs`: four pieces whose plans a town's shipwright sells (`Ware::Plans`, a ninth row on the TOWN page, 60 to 140 coins; all four within any four towns). The hen coop has two eggs by half past six, which one of the crew fetches (`Chore::Eggs`), and two hens about the deck. The bookshelf draws whoever reads, who gets better at what they take to. The bath is a pastime that rests (`Pastime::Bath`). Up to three flower boxes make everyone tire 5% more slowly each and please passengers. Three more pairs: a bath by a stove, a shelf by a lantern, a planter by flowers.
- The build bar has 24 narrower slots; a piece with no plans yet is dimmed with a question mark, and its line names the next town that has them.
- Check: tests/comforts.rs (7); idle runs of 1.5 hours from `start=comforts`: a bath or two a day, eggs most mornings, fish and tunes as before.

### M42. Wishes

- `src/wishes.rs`: once a day, at eight, one of the crew who has none makes a wish (`Wish`, ten kinds: a quiet bed, a night upstairs, a piece the boat lacks, a fish, a dish, a friend, a skill, company, fireworks, paint), drawn from what the boat has not got. It gives way to another after nine days. One that comes true makes them glad for three days (`Member::glad`, a tenth quicker) and they rest two days before the next.
- Shown in a thought over them, on their card, on the CREW page (rows of 38 pixels, seven at a time) and in the build bar's line for a piece somebody would love.
- An idle boat sees two or three come true in three hours; the rest are for the player.
- Check: tests/wishes.rs (6).

### M43. A close read

- A review of everything from M34 on found ten faults, all fixed: parcels for a town reached at night went undelivered (the boat now lies at the quay till morning, about a tenth fewer miles in three hours); sleeping at anchor skipped the hens' morning and did the passengers no good; the best cook dithered when no stove could be reached; the cast-off line about full bunks and crates when they were not; friends' names and a very full FARES page ran off their panels; the larder a step behind when leftovers were put by; the CREW page scrolled past its end; the cat passed over one cell by the stove.
- SLEEP works tied up at a town as well as at anchor.
- Check: tests/fares.rs (15), 60 fuzz runs more.

### M44. Midwinter

- `src/midwinter.rs`: on the middle day of winter (day 11 of the first year of 16) a tree goes up on a bare deck cell at 8:00 with presents under it; that evening the crew gather round it before the lantern, and at 19:00 each gives to one other, the first to the one they like best. Everyone is glad for a day, and passengers enjoy it. The tree stands one day more. Worked out from the clock, so nothing new is saved.
- Check: tests/midwinter.rs (3).

### M45. A bar for a thumb

- The build bar is two rows of twelve, each slot 50 by 26 pixels (24 before), with the piece's cost on it; floor tabs are 15 pixels high.

### M46. Berries, and quieter evenings

- Left alone, the larder ran out of berries for good once the food was full, so porridge, pie, jam roll and the feast were never cooked. Of a morning with nothing marked out and fewer than three berries the helm now stops at a bush, and berries take the place of greens and dry goods in a full larder. All twelve dishes turn up in three hours (each 5 to 27 times on two seeds).
- The helm starts no stop at the bank after 17:30.
- The log tells one planter in several, in eight ways, and only the first to bed and the last.

### M47. No town missed twice

- Following a new voyage left alone: with towns two days apart, the first three could all come by at night and be passed, so a new player saw no town, no passenger and no lesson for twenty minutes. The boat now also waits the night out at the first town of a voyage and at any town after one it passed, and does not cast off while everybody is still in bed. The first stop comes after about four minutes on seeds 1 to 4; miles in three hours are as before (93 to 97).

### M48. Tales by the lantern

- `src/tales.rs`: once a night, between about 19:10 and 20:10, with two or more by the lantern and no letter to read, one of them tells a tale: twelve old ones, one for each trade of passenger, and the boat's own (the heaviest fish, the dog, the cat, an old passenger, midwinter). Three pictures over the teller, then what the hearers think. Nobody gets up in the middle of one; the fiddle plays softly under it. None of the last nine comes round again.
- The log tells of the fiddle once an evening.
- Check: tests/tales.rs (2).

### M49. A goat

- A ninth parcel: the goat has its hay on the crate and strays about the deck by day, eats, lies down at night and in the wet, gives some milk of a morning and eats what it should not, a line a day.
- Check: tests/fares.rs (16).

### M50. A second close read

- Ten more small faults from a review of M43 to M49, all fixed: ice or a slanting bank could still carry the boat past a town (the quay now comes before ice it is already clear of, and the reach is measured as the helm steers); people got up in the middle of a tale; a letter was read during one; a tale of an old passenger who was aboard again; seats round the tree on a lantern; why somebody is glad; the goat jumped at nightfall; a berry stop with nothing to make room; milk told of with no room for it; berries called food.
- The eggs are fetched first thing, with the washing.
- Check: tests/fares.rs (17) runs two seeds over an hour each and no two towns in a row are missed.

### M51. One more round

- Four boats left alone for eight hours: none hungry or stuck (229 and 252 miles for the two that ran to the end). The log said the same few things late on, so bottles after the twelfth hold other things (coins in one of nine), the dog, the cat and castaways have more than one line, and nobody "is thirsty" with full barrels.
- The book's dim text is a step brighter; the build bar's slots are 26 pixels high.

### M52. The first days, and the late ones

- A new boat played past its first town: the guest bunk it was told to build waited over a day for a third bolt of cloth, and the next town went by in the dark. The bunk is 4 wood, 1 scrap and 2 cloth, and the boat lies the night at a town where somebody waits with a bunk free for them. The first passenger is aboard by the second town.
- The first lesson moves on once any piece is marked out, not only the bed.
- Three boats alone for twelve hours each: none hungry or stuck (345 to 396 miles). The first and last to bed and the start of the tune have four lines each, and a boat without a lantern no longer speaks of one.
- Forty-eight names for passengers, none twice in sixty miles, and no stranger has the name of an old passenger whose letters still come.
- At a quay with somebody waiting and no bunk aboard the lesson and the ask for one come at once, one hand stays aboard to build it, and the boat waits for it: in a new game the first passenger can board at the first town, on day 2.
- The build bar is four rows of six in the middle, with two lines on the picked piece over it, clear of the engine's touch controller where that lies over the game (a tablet, a 16:9 phone); the camera holds the boat above it.
- Folk ashore walk along the bank round a bend, not over the water (`moor::walk_ashore`).
- A third close read found seven small faults, all fixed: a town left at dusk with a bunk half built or people waiting, a lesson that could hang after it, a wood stop with its first tree over the water, one old passenger turning into another on the quay, and three lines of text. The crew buy water at a quay below two for each aboard.
- Regions go on under the ragged edge of the next, so no green shows through the snow.
- Check: tests/lessons.rs, tests/evening.rs, tests/seasons.rs, tests/fares.rs and tests/friends.rs.
