# House Boat: design

A casual survival game about a houseboat that only ever drifts downstream. You start on a small raft-like hull with one helper, and the river carries you through endless country made new each run, past a handful of hand-made places that every voyage meets. You fish things out of the water, build the boat out wider and taller, and keep a small crew fed, watered and dry. You can play it closely, or leave it running and watch the boat and its crew get on with life.

## The feel

- Calm first. Nobody dies. A hungry, thirsty or tired crew works slowly and mopes; a damaged boat leaks and slows down. The pressure is "things go better when you look after them", not a fail screen.
- Always forward. The current only goes one way. Anything you pass is gone, so the river keeps offering new things and you choose what to grab as it slides by. There is no going back the way you came.
- Something to watch. The boat drifts on its own, crew walk between jobs, the light turns from morning to night, rain comes and goes, birds and fish move about. The screen should be nice to leave on.

## The view

- Top-down and a little from the south, 640×360 canvas, pixel art in one palette with the light from the top left: walls, banks and the hull show their near side. The window shows it ×2 at 1280×720.
- The river flows left to right. The camera keeps the boat about a third of the way in from the left, so most of the screen is what is coming.
- The boat is a grid of cells. Floors above the deck are drawn a few pixels higher with a shadow under them, so a tall boat reads as tall. In build mode `{b}` or a floor's tab shows one floor, with the floors above it lifted away and the floors under it shaded.

## The river

- The river is made in reaches of 640 world pixels. Each reach has a kind (straight, bend, narrows, wide pool, rapids, islands, marsh) picked by the seeded generator, a centerline that wanders smoothly, and a width. A region (biome) lasts several reaches and sets the colors and what grows on the banks: Highland stream, Pine woods, Farmland, Old town, Marsh, Delta, and round again with the regions coming back a little wider and slower each lap.
- The current is faster in narrows and rapids and slow in pools. The boat's speed is the current plus a little from sail or paddle wheel, minus drag from leaks.
- The generator works from (seed, reach index) alone, so any reach can be rebuilt from scratch and the world keeps only the reaches near the camera.

## Landmarks: the hand-made moments

Hand-made places are set in among the generated reaches at fixed distances, with a little jitter from the seed, so every voyage meets them in order:

| Mile | Landmark | What happens |
|---|---|---|
| 1 | The landing | A jetty with a stranded fisher who joins the crew. Teaches that people can join. |
| 3 | The sunken barge | A wreck in the shallows: lots of scrap to hook while you pass. |
| 5 | The floating market | Stalls on rafts. Trade surplus for what you lack while you drift alongside. |
| 7 | The old lock | Gates across the river. The boat waits while the lock fills, a pause to watch, then goes on. |
| 9 | The low bridge | A stone bridge. Floors above the clearance are folded down while you pass, and the crew duck. |
| 11 | The heron colony | Calm water full of fish. Fishing is doubled here. |
| 13 | The lighthouse | Marks the delta. A keeper's gift and a new region lap. |
| 15 | The old mill | A waterwheel on the bank; the miller swaps flour (food) for spare wood. |
| 17 | The rope ferry | A raft pulls itself across on a rope; the boat waits while it crosses. |
| 19 | The lantern festival | Paper lanterns drift downstream and line the bank; the crew rest easier. |

After mile 13 the landmarks come round again, spaced wider, with small changes.

## The loop

1. Drift. The boat moves on with the current. Steer up and down with the arrows, or let the helm steer (the autopilot keeps to the channel and goes for things worth catching).
2. Gather. Most goods come from stops at the bank: steer close beside berry bushes, a stand of trees or a reed bed and tie up with `{b}`, and up to three of the crew cross a plank, pick, chop or cut a load each, carry it back and go again until the patch is bare; the boat holds until all are aboard, and `{b}` calls them back early. Left alone, the helm steers along the bank for what the stores are short of and ties up by itself, by day. A little still floats down: crates (scrap and a little food), barrels (water), scrap, now and then a log, a bundle or a basket. Click one, or let a crew member with nothing to do throw the hook. Fish are caught by crew at a fishing spot.
3. Build. Spend wood, scrap and cloth on hull cells and rooms. A room is one cell.
4. Live. Crew eat, drink, sleep, cook and repair by themselves. Weather and night change what is needed.

## Resources

- Wood: hull, most rooms, stove fuel, repairs. Chopped from stands of trees on the bank (12 a stand), and a log now and then in the river.
- Scrap: fittings, workbench, paddle wheel.
- Cloth: beds, sail, awnings. Cut from reed beds (8 a bed) and from bundles afloat in the marsh and below.
- Food: eaten by crew. From berry bushes (8 a bush; bare in winter), fish, gardens, flotsam crates and the market.
- Water: drunk by crew. From rain barrels, flotsam barrels and the market.
- Storage is limited by crates on the boat; the rest floats away.

## Building

- The boat is a grid of cells per floor. Floor 0 is the deck on the hull. Hull cells grow the boat outward and must touch the boat. Floors 1 and 2 need a cell under them on the floor below, and a stair somewhere to reach them.
- Rooms: Deck (empty, walkable), Crate (storage), Rain barrel (water when it rains), Planter (grows food, more on upper floors in the sun), Fishing spot (a crew member fishes there), Bed (sleep), Stove (cook and warm at night, burns wood), Workbench (turns scrap and wood into fittings faster), Sail (more speed, upper floor), Lantern (light at night, happier crew), Stairs (link floors), Lookout (top floor: the autopilot sees further).
- Nothing goes up at once. A piece placed in build mode is marked out as a dashed outline, and its cost is set aside: the stores still hold the goods, but no other piece can spend them. Once build mode shuts, the crew carry the goods from the crates to the outline, one at a time and a little slower with their arms full, and hammer it up for six seconds and more for a dearer piece; a bar under the outline fills as the goods arrive and the work goes on. REMOVE on an outline lets it go and puts back what was carried. Pieces marked out on top of each other go up in order, and a new floor's room waits for the floor under it. Going up: a new floor starts over stairs, and the cell over a stair stays something the crew can walk on, so the stairs go on the deck first, then the floor over them, then out from there. Build mode shows the way: a green arrow over each stair with nothing over it yet, the next floor's tab blinking once stairs lead to it, the floor tool picked on going up to a bare floor, and, the first time, a lesson that walks through it. The crew climb over crates to reach a piece that is boxed in.
- Growing the boat is the player's. The crew keep it running (gathering, cooking, mending, fishing, selling what is over) but put up only what the player marked out. A piece the stores cannot pay for yet still goes in line, drawn fainter, up to 40 at once: a player can mark out a long line, walk away and come back to it built, as the crew gather what it lacks. The helm goes to the bank for the goods the line waits for, the towns get none of them, and 4 wood always stays in the crates for mending leaks.
- The crew ask for what the boat lacks: a bed when someone slept on the boards, another stove when one cannot cook for everyone (a stove cooks for four), a crate when a good has no room, a barrel or a planter when water or food runs low, hull when there is hardly room to stand, a lantern for the evenings. An ask shows in the log and as a bubble over who asked, and marks the BUILD button and the piece on the bar; build mode opens on the newest ask with the cursor where it would go. Marking one out answers it; it also goes once what it was about has passed.
- A bigger boat is heavier and drifts the same speed but steers slower. Wider boats need wider water; bumping a bank or rock damages a hull cell, which then leaks until repaired.

### Rooms that work together

- Two pieces are a pair when they touch on the same floor, corners too, so there is still room to walk. Nothing is worse for being apart; a pair only adds.
- Galley (stove, table): cooks for two more. Cook's larder (stove, pantry): cooking a good quarter quicker. Kitchen garden (planter, barrel): grows a quarter faster. Livewell (fishing spot, barrel): fish 15% sooner there. Workshop (workbench, woodpile): building and mending 15% faster. Common room (table, lantern): friends made half as fast again round it. Guest room (guest bunk, lantern): the trip is better, so the tip is bigger. Crow's nest (sail, lookout): the sail pulls half as hard again. Quiet bed: no workbench, stove, rods or stairs within two cells: a quarter more rest.
- In build mode a chain links each pair on the floor, and the piece in hand shows what it would make, or which quiet bed it would wake. When the crew ask for a piece, the cursor starts where it would work with another.
- Four pieces need plans, which the towns' shipwrights sell: the hen coop, the bookshelf, the bath and the flower box. None is needed; each gives the crew something more to live with.

## Crew

- Each crew member has a name, food, water and rest from 0 to 1, and a mood made from them plus comfort (lanterns, beds, a stove on cold nights).
- Jobs are picked by a simple priority each time someone is free: drink or eat if low; sleep if tired or at night with a bed; repair a leak; carry goods to a piece marked out or build one whose goods are all there (a piece nobody is on calls them off the rail, and off the rods once a fish is in); throw the hook at flotsam nearby; tend a planter; fish at a fishing spot (with the larder full, one may still sit at a rod of an afternoon and let the catch go); go ashore at a stop or into town; a chore; a pastime; now and then just the view.
- Chores come from the state of the boat, so there is a reason to see for each. Boots dirty the boards they walk over, mud comes back from the bank and scales from the rods, leaves fall in autumn and snow in winter, and the rain washes what lies under the open sky; past a point someone mops or sweeps, board by board. A bed slept in wants making, a planter watering, a lantern wiping before the evening, the stove raking out, the net and the stores a look every few days, and on a fine day outside winter the washing goes out and comes in. A chore never builds, buys or uses anything up.
- Pastimes fill the slow stretches: reading, whittling, cards (patience till someone sits down opposite), feet in the river, the spyglass, a nap, a fuss of the dog. Which ones depends on the hour, the season and the weather; each of the crew has a favorite, and nobody does the same twice running. Needs, leaks, building, a stop at the bank and the evening tune all call them away.
- The dog and the cat are company and nothing more. The cat goes by its own hours: soft things by day, the anglers' elbows, the lantern of an evening, a sleeper's feet at night, and the gull at any time.
- The boat starts with a small stove. A meal fills more when cooked, and a stove cooks for four: past that, the meals fill less till there is another.
- New crew join at landmarks and, rarely, from rescued castaways on the river. The crew size is limited by beds plus one.

### How they grow

- Seven skills: fishing, building, planters, stove, gathering ashore, selling, chores. A second at a job is a second's practice; five levels, each 8% quicker (selling pays 4% more, planters give more). A teacher aboard, and what someone takes to by nature, make it half as fast again. Nothing fades.
- Whoever is most the one for a job is left it by the others seven times in ten while they have nothing pressing, so over three hours each has one thing they are clearly best at.
- Friends come of time together: cards and talks most, building together, then a tune, the rods or a trip ashore. Some pairs take to each other faster. Friends work 12% faster side by side; the closest two are the ones wed. Nobody falls out.

### Meals

- Every bit of food is fish, berries, greens or dry goods, by where it came from. Eating as they come, and selling, takes from whichever there is most of.
- From 6:00 and from 16:30 the one for the stove cooks a potful for as many as the stoves feed (four each), out of the same amount of food as a plain bite each; it fills a little better. It is called, everyone but those building or ashore comes for a bowl and sits down by a table, a lantern or the stove, and whoever was busy has theirs later. What is left goes back in the larder.
- Twelve dishes. The cook picks one not had lately; the player can ask for one. A stew of anything only fills; the rest each do one thing for 8 hours of the clock, or 12 for a dish that was learned: walk, build, fish, tire, hunger or learning 20% better, or 10% of all for the river feast.
- Three are known to any crew. Eight towns running have the eight others for 80 to 220 coins, a cook who rides along shows one, and a crew member works one out at each level at the stove from the second.
- With the larder full but short of fresh fish for the pot, one still fishes, and the catch takes the place of something there is more of.

## Day, night and weather

- A day is about 4 minutes. Night is dark with the lights layer; lanterns and the stove glow. Crew sleep at night if they have beds.
- Weather is picked per day by the seed: clear, cloudy, rain, storm, fog. Rain fills barrels. Storms rock the boat and can spring leaks. Fog shortens what the autopilot sees.

## Watching

- With no input for 20 seconds the game goes into watching: the HUD and hints fade to a slim bar, the autopilot takes the helm, and the camera eases a little wider. Any input brings the HUD back.
- A log of small happenings ("Ada caught a perch", "Rain filled the barrels") runs along the bottom.
- Wildlife and life on the banks are drawn from the seed, not kept as entities: birds, jumping fish, a deer at the water, smoke from a farmhouse.

## Controls

- Arrows or WASD: steer when the boat is in view; move the build cursor in build mode.
- Mouse: click flotsam to hook it, click the build bar, click a cell to mark a piece out, right click to clear a room or let an outline go to clear a room, click a floor's tab to show that floor, click DONE to leave build mode.
- Outside build mode: `{a}` the rod, `{b}` the anchor, or ties up beside a patch on the bank (the button reads MOOR) and calls the crew back (LEAVE), `{shift}` the book (the river map, the voyage log and the fish book), `{start}` build mode. Left and right do nothing there: the river has one easy pace, and there is no speeding it up.
- `{a}` (Z / Space) in build mode: build what the bar has selected at the cursor, or clear the cell with REMOVE picked. `{b}` (X): the next floor up, round to the deck. `{b}` held: left and right pick a piece of the bar, up and down a floor, so a controller needs no digits. `{start}` (Enter): open or close build mode. Digits and the wheel pick a piece. An arrow held walks the cursor.
- The bar dims a piece that has no place on the floor shown, and its line says why before the player tries.

## Forks and the river map

- Five times a lap, a little after the barge, the lock, the heron colony, the mill and the festival, the river widens and splits round a long wooded island for most of a mile. The two ways meet again below it, so the boat still only goes downstream.
- Each way has a character that favors one good: a timber run (driftwood), a wreck channel (crates and scrap), an orchard reach (baskets of windfalls), a reed cut (bundles of cloth), a spring channel (barrels of water) and a fishing hole (fish bite fast and run big). A fork's two ways are always different, made from the seed.
- The river map is the first page of the book ({shift}, or the BOOK button). It shows the next eight miles as a chart: the regions, the landmarks, and each fork with its two ways and what each brings. Up and down, or a tap on a way, pick the way round the next island. Left and right, or a tap on a tab, turn to the voyage log and the fish book.
- The helm takes the way picked. Left alone, it picks the way whose good the stores are shortest of for their room, says so in the log when the fork comes near, and keeps to it. A player who steers into the other channel by hand simply goes that way.
- Down each way, most of what floats is that way's good. Steamers wait until the river is past an island to overtake, regattas don't race round one, and ice floes keep to the channels.
- Halfway along the island each way has a find by its edge: logs, a wreck, an orchard farmer, reed cutters, a spring, a fishing hole. It comes aboard once, so picking a way is worth a little even when the stores are full of everything else.


## The angling match

- Fishing ties into the river at the floating market: a match runs for six hours of the clock, every fish caught aboard is weighed, and the boat's best is up against one of the market's anglers. Winning pays in cloth and scrap, the goods that run short early. The idle crew enter too, so a watched boat can win; the rod makes it likelier.

## Towns

- Five towns a lap stand on the banks between the forks. Each pays three times the going rate for two goods, one of them the good of the fork above it, so the map's pick on a fork feeds the town below. By day the boat ties up at the quay, a plank goes over, and up to three of the crew carry what is over 60% of each good's room (and not waiting for a piece marked out) to the town's stalls and the chandler's door a load at a time, sell it, and walk back, buying food or water on the way if it runs low. The boat casts off once nothing is left to trade and all are aboard; by night the stalls are shut and it drifts past. MOOR ({b}) at a quay ties up there too, to shop; LEAVE calls them back.
- Spending the coins is the player's: the crew buy only food or water that runs low. Coins buy looks at the town's chandler's: a bell, a weathervane, lanterns, a swan and four hull paints. They change nothing but how the boat looks and sounds, so nothing is lost by not buying, and something new turns up at the next town.
- The shipwright's fits two of four things, each in three grades that cost more each time: rods (fish bite sooner), hook ropes (hooks reach further), copper (knocks, floes and storm waves often spring no leak) and rain canvas (rain fills the barrels faster). They make the voyage easier but are never needed, and the dearest grades soak up the coins of a long voyage.
- The cookshop's supper and a box of fireworks come round at every town, so there is always something to spend on: a supper feeds and rests the crew, and the fireworks go up from the deck the next fine night.
- Tolls keep a use for coins on a long voyage once everything is bought: dues at the lock, the low bridge and the ferry, and a toll on one way round most forks, all priced by the hull so a bigger boat pays more. They never hold the boat: a short purse is waved through.

## Passengers and parcels

- Every town has one to three people on its quay who want a ride and one to three parcels, each for the next town, the one after or the third. Who and what comes from the seed; the world keeps only which were taken.
- A passenger needs a guest bunk of their own and a parcel a plain crate, so what the player builds is what the boat can carry. A crate under a parcel still holds its goods. The starting boat has one crate, so the first town already has work for it; the crew ask once for a guest bunk after leaving people behind.
- By day at the quay they come aboard by themselves, as goods are sold by themselves: the player's say is how many bunks and crates there are, and two switches on the FARES page. The helm ties up for a town where someone gets off or on, even with nothing to sell, and by night only to land someone.
- A ride pays 8 coins and 4 a mile, a parcel 5 and 2.2, half as much for each mile past the eighth. A good trip (a bunk at night, tunes, pastimes, sights, a clean deck, food) adds a tip of up to half. A town missed is only the next one on: the fare is paid with no tip, a parcel pays two thirds.
- Passengers live aboard as crew do but never work. Each has a trade that helps while they are along: fiddler, cook, angler, carpenter, gardener, doctor, painter, sailor, teacher, merchant. Of the parcels, hens lay an egg a morning and bees help the planters.
- One who had a good trip writes. The letter waits at a town further down, now and then with a gift, and is read out by the lantern. Later they come for another ride, and one who came back may stay for good, if a crew bed stands free.

## Fishing

- `{a}` is the rod. Hold it to swing the cast meter, let go to cast: the float lands further the fuller the meter, on the side of the boat with more open water.
- Wait. The float nibbles once or twice (a small dip), then a bite pulls it under with a splash. Press `{a}` while it is under to strike. Too soon, on a nibble, scares the fish; too late and it takes the bait.
- Then the fight: hold `{a}` to reel in and let go to ease off. The line's tension shows on a bar. Reeling while the fish runs pulls the tension up fast and a full bar snaps the line; a slack line for too long and the fish shakes the hook. Land it at the boat.
- What bites depends on the region, the season, the time of day and the water: trout and grayling up high, pike in the pines and marsh, carp and bream in farmland and town, catfish and eels at night, salmon in autumn, sturgeon in the delta, and now and then a golden carp. Sometimes an old boot.
- A fish is food by its weight. The fish book (a page of the log) keeps every kind caught, how many and the biggest.
- The crew still fish at fishing spots on their own while the boat is watched, and their catches go in the fish book too.

## Phones

- The game plays on a phone with the controller the engine draws over it: the d-pad, A, B, Start and a Shift button. Every control is one of those, so nothing needs a key the phone lacks. A tap anywhere else is a click: it hooks what floats, picks a way on the map or a tab of the book, and builds in build mode.
- A tap stays the pointer until the next one, so a tap on one of the crew shows their card and a tap near something afloat shows its name.

## Saving

Slots (3). The game saves at each dawn and after each landmark. A save keeps the boat, the crew, the stores, the distance and the seed; the river is rebuilt from the seed and the distance.

## Open questions, with the defaults taken

| Question | Default |
|---|---|
| Does the player have a character on the boat, or a view from above? | A view from above. The crew act on their own; you build and steer. |
| Can crew die or leave? | No. They mope and work slowly when needs are low. |
| Does the river end? | No. Regions and landmarks come round again, a little changed. |
| Horizontal or vertical flow? | Horizontal, left to right, for a wide screen. |
| Is there a way to stop? | An anchor ({b} or its button): holds the boat still for up to a minute, to finish building or wait out a storm. |
| What happens at the low bridge if the boat is too tall? | The top floors fold down to pass and unfold after. No loss. |
| Does time pass while the game is closed? | No. The engine has no clock, so watching happens only while the window is open. |
| Pixel art or flat vector art? | Pixel art at 640×360: sprites for trees, rocks, plants and the boat's rooms, made by a script from rows of keys and noise, and the rest drawn by code in the same palette. |
| Which key is the rod, and where does the log go? (2026-12-18) | `{a}` is the rod, as the one button on every controller. The log moved to `{shift}` (X on a pad, a Shift button on touch) as a book with pages. |
| Can a cast land on the bank? | No. However hard it is thrown it lands short of the bank, and the float drifts in as the river narrows; a full meter is a long cast that brings up bigger fish. |
| Does fishing stop the boat? | No. The helm takes over after ten seconds as ever, and the camera does not go to watching while a line is out. |
| Do the crew's catches count in the fish book? | Yes, so a watched voyage fills it too. Only a new kind or a record gets a log line. |
| How many forks, and where? (2026-12-18) | Five a lap, after every other landmark, each about a mile long. The first is always the timber run or the orchard reach, to learn on; the rest come from the seed. |
| Which way does the helm take when nobody picks? | The way to the good the stores are shortest of for their room, settled when the log tells of the fork so it does not change its mind on the way in. |
| What does the book open on? | The river map, since what is ahead is what a player most wants to check. The log and the fish book are a page away. |
| Is the game marked as made for touch? | Not yet. `TOUCH` stays `Untried` until it has been played on a phone, as the engine asks; the controller is drawn either way. |
| Where and how hard is the angling match? | At the floating market only, six hours of the clock, against the best of three long casts there. The crew alone won about half in a sweep of early laps but 1 of 5 over a three-hour run, so the rod matters; the prize is cloth and scrap, which run short early. |
| Do the crew sell at towns without being asked? (2026-12-20) | Yes, by walking in: the boat ties up at the quay by day and the crew carry what is over 60% of each good's room (`trade.keep`), less what pieces marked out wait for, to the stalls. There is no sell screen. |
| What do towns pay, and how much more? | Wood, food and water 1 coin, scrap 2, cloth 3; three times that for the town's two wanted goods. Food and water bought when low cost twice the rate. |
| Do the crew spend the coins? (2026-12-20) | No, only on food or water that runs low, and the tolls. The owner wants spending, like growing the boat, to be the player's: looks, fittings, suppers and fireworks are bought on the TOWN page. |
| Do the crew build of their own accord? (2026-12-20) | No. The owner drew the line at upkeep against growth: the crew build only what the player marks out, and ask for what they lack. A line of up to 40 pieces keeps idle play going. |
| What do the fittings cost, and how much do they do? (2026-12-18) | Rods 150/350/700, hook ropes 120/300/600, copper 200/450/900, rain canvas 100/250/500: 5,120 coins for all twelve grades. Rods and canvas cut the wait to 80%, 65% and 50%; ropes reach 15%, 30% and 45% further; copper stops 30%, 50% and 70% of leaks from knocks, floes and storm waves. |
| Do the boat's looks do anything? | No, looks only: the bell rings at quays, the lanterns light the deck at night. |
| Can the player speed time up? (2026-12-19) | No. The owner took the fast-forward out as against the calm of the game: one step a frame, always. |
| Where do goods come from? (2026-12-19) | Mostly stops at the bank, as the owner asked: berries, trees to chop, reeds. The river still brings scrap, water and a little of the rest, and each fork's way still brings its own good. |
| How many go ashore, and for how long? | Up to three, a load of 4 each a trip, going again till the patch is bare, the good is full, 90 s have gone, or nobody has been free for 12 s. Those low on food, water or rest come back. |
| Do chores do anything for the boat? (2026-12-21) | Hardly: they are there to watch. A watered planter grows a fortieth of a day further and a nap rests a little; a dirty deck costs nothing but its looks. |
| When does the helm stop by itself? | Left alone, between 6:00 and 20:00, for a good under 70% of its room (90% for food), not within 15 s of the last stop, not near a landmark or with a steamer by. `shore.auto = false` in tuning.toml turns it off. |
| Do passengers need the player's yes? (2026-12-23) | No. They come aboard while there is a free guest bunk, as the crew sell by themselves; the player decides by building bunks and crates, or turns either off on the FARES page. |
| Where do passengers sleep, and parcels ride? | A guest bunk each (4 wood, 1 scrap, 2 cloth, which a new boat has), never a crew bed; a parcel on a plain crate, which holds its goods all the same. |
| What happens to a passenger whose town is missed? | They ride on to the next one and pay the plain fare. Nothing is lost and nobody is cross. |
| Can a skill fade or a friendship sour? (2026-12-23) | No. It is a calm game: things only grow. |
| Who does what? | The best at it, mostly: the others leave it to them while they are free, and do it anyway when they are not. The player is not asked to assign work. |
| Does the player cook? (2026-12-23) | No, the crew do, as they do all upkeep. The player builds stoves and tables, buys recipes, and may ask for a dish. |
| Can cooking go wrong or run the food out? | No. A potful takes no more food than eating plain, nothing burns, and leftovers go back in the larder. |
| May a passenger join the crew? (2026-12-23) | Yes, one who came back a second time and liked it, if the player has built a bed that stands free, and never past eight aboard. The crew do not grow without a bed, as before. |
| Why are the coop, shelf, bath and flowers bought first? (2026-12-23) | So the coins have something to go to in the middle of a voyage and the bar is not all open on the first day. 60 to 140 coins each, once. |
| What if a wish never comes true? (2026-12-23) | Nothing. After nine days they think of something else. A wish is a hint of what to do next, never a need. |
| What if a passenger's town comes up at night? (2026-12-23) | The boat ties up and lies there till morning, then everyone goes about their business. The same for somebody waiting on the quay with a bunk free for them. Otherwise it drifts past, as before, unless it is the first town of the voyage or the one before was passed too: a boat two days apart from town to town could miss them all by night. |
| Must pairs share an edge? (2026-12-23) | No, a corner will do: pieces that cannot be walked over would wall in the deck otherwise. |
| Does a noisy bed cost anything? | No. It rests as beds always have; a quiet one rests better. |
