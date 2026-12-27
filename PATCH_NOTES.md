# Galebound Online – Patch Notes

Newest first. Version numbers use `major.minor.patch`: each round of new
features raises the minor number (0.5 → 0.6), and fix-only releases raise the
last number (0.6.0 → 0.6.1). Versions before 0.6.0 were numbered afterwards
so the whole history is in one place.

---

## 0.21.0 – Ability levels and a combat rebalance
*27 December 2026*

Main game. Everyone, and the server, must update together: 0.21.0 can't
connect to an older server, or the other way round (network protocol 7).

**Added: ability levels**
- Every ability now has a level, from 1 to 10. Abilities are still learned by
  themselves as you level up, and start at level 1.
- You earn **1 skill point every level**. Characters you already have get
  theirs straight away: a level 30 character starts with 29 to spend.
- Open the Abilities window (`B`) and press **+** next to an ability to raise
  it. A green **SP** badge under your HP bar tells you when you can.
- What each level gives:
  - attacks, turrets and the spirit hawk: 5% more damage;
  - buffs and heals: 4% stronger (drawbacks don't get worse);
  - buffs, turrets and the hawk: last 3% longer;
  - levels 5 and 10: 10% off the cooldown each.
- An ability can go up one level for every 2 levels you gain after learning
  it. One learned at level 10 can be level 2 at level 12, and so on.
- By level 60 you have 59 points, and maxing all 9 of an advanced class's
  abilities takes 81. You choose what to be best at.
- The Skill Reset Coupon now refunds skill points as well as ability points.
- Ability descriptions show the real numbers for your level, and the tooltip
  shows what the next level gives.

**Changed: knockback is much smaller**
- Abilities push monsters about a third as hard sideways and half as hard
  upward. In our test a monster hit by Headshot slid 13 pixels instead of 75.
- Normal attacks push a bit less than half as hard sideways, and 70% as hard
  upward. Duels use the same numbers.
- Chain Reap still drags monsters toward you at full strength.

**Changed: only attacks that say so pierce**
- These no longer pass through monsters: Dead Eye, all of the Sniper's normal
  shots, the Gunslinger's `A`/`D` + `K` shot and the Aethermancer's Orb of
  Gales. Each of the Duskblade's Caltrops is used up by the first monster
  that steps on it.
- These still pierce, and say so: Piercing Arrow (the ability and the
  Windrunner's `A`/`D` + `K`), Storm Arrow, Stampede Arrow, Headshot,
  Wild Card and Cosmic Convergence. Hex Trap still catches every monster that
  walks over it.

**Changed: Gunslinger, Sniper and Engineer**
- **Dead Eye** and **Headshot** hold you still from start to finish, even if
  you were running.
- `A`/`D` + `K` no longer leaps. You stand your ground and fire. It also no
  longer makes you impossible to hurt, because that came with the leap. The
  attack is now called Cross Shot.

**Changed: Meteor and Arcane Bolt land where you stand**
- Both fall past any platform overhead and go off level with your character.
  If you cast in mid-air, that means the floor below you.
- They aim at monsters on your level and leave ones on other platforms alone.
  Meteor's explosion can still catch something just above it.

**Fixed**
- Advanced class abilities on the hotbar were greyed out as if you hadn't
  learned them.

**Tests**
- 145 in the rules engine (up from 139), 9 end-to-end on the server, 27 on the
  drawing side.
- New: every ability gets better with each level; points are earned, spent,
  saved and refunded; only abilities that say so pierce; planted shots don't
  move you; Meteor and Arcane Bolt ignore platforms overhead; and knockback
  stays small.

---

## 0.20.0 – A new art style, and an outfit for every class
*27 December 2026*

Main game. Update everyone at the same time (see the note at the bottom).

**Changed: a softer, brighter art style**
- Every character, NPCs included, is drawn with softer shading. Shadows lean
  toward plum instead of grey, so colours stay rich.
- Outlines are a deep shade of whatever they go round, not plain black.
- Eyes are bigger and glossier, and each hair colour has its own eye colour.
- The Vanguard's shield is a proper crested shield.
- The chibi proportions, hairstyles and all the 0.19.0 animations are kept.

**Added: class outfits**
- Every class and advanced class now has a full outfit of its own, put on
  automatically when you become that class:
  - **Vanguard:** plate armour, winged circlet and red cape.
  - **Berserker:** horned helmet, furs and bare arms. **Paladin:** white and
    gold plate with a golden sun behind the head.
  - **Duskblade:** leathers, mask and long scarf. **Umbral Ninja:** black
    garb, steel headband and red scarf. **Soul Reaper:** ragged hooded cloak
    and a skull mask.
  - **Stormfist:** open vest and lightning headband. **Surge Monk:** straw
    hat, robe and prayer beads. **Warlord:** red and gold armour, plumed
    helmet and war banners.
  - **Windrunner:** feathered cap, green tunic and quiver. **Witch Hunter:**
    tall buckled hat and black greatcoat. **Beast Master:** a wolf's-head
    hood, furs and a tail.
  - **Aethermancer:** floppy star hat and wide-sleeved robe. **Oracle:** veil,
    white and violet robes and a ring of stars. **Gambler:** top hat with a
    card in the band, and a tailcoat.
  - **Gunslinger:** wide-brimmed hat and long red duster. **Engineer:** hard
    cap with goggles, overalls and a boiler on the back. **Sniper:** green
    beret, headset and field cloak.
- A Novice's Adventurer's Garb now has a red neckerchief.
- **Choose how you wear it:** open the Character window and press the
  **Class outfit** button. It switches between the class's own colours, your own
  Top and Bottom Dye, and off. Off shows your armour and helmet as before.
- Hats and back items bought with Gale Marks are worn over the outfit.
- Outfits are only for looks. Armour gives the same stats either way.

**Where the ideas came from:** everything is drawn by the game's own code.
The general look (glossy eyes, bold hats and capes, plum shadows) was inspired
by reference pictures. None of their artwork is in the game.

**Tests**
- 139 in the rules engine (up from 137), 9 end-to-end on the server, 27 on the
  drawing side (up from 26).
- New: every class has exactly one outfit; an outfit goes on, keeps your dyes
  if you ask, comes off, and is saved; and every outfit stays inside its frame
  and shows the eyes, on both bodies, in every move its class has.

**Note for mixed versions:** an older game shows different clothes on a player
wearing a class outfit until it is updated.

---

## 0.19.0 – Every class moves its own way
*27 December 2026*

Main game. Update everyone at the same time (see the note at the bottom).

**Changed: all 19 classes have their own body language**
Before this, most classes shared the same standing, running, jumping and
attack poses with a different weapon in hand. Now each has its own idle (with
a little habit it does now and then), run, jump, fall, double jump and dodge:
- **Novice** rests the stick on a shoulder and dives out of the way.
- **Vanguard** leans on the sword, raps the shield, and dodges behind it.
- **Duskblade** flips a dagger and runs low with arms streaming behind.
- **Stormfist** shadow-boxes, slips punches and double jumps with a backflip
  kick.
- **Windrunner** bounds like a deer and rolls neatly out of danger.
- **Aethermancer** glides, and stirs the air under a floating staff.
- **Gunslinger** twirls a pistol, swaggers when running and cartwheels.
- **Berserker** drags the greatsword through the dirt.
- **Paladin** stands parade straight behind the greatshield.
- **Surge Monk** never lets the nunchucks stop.
- **Warlord** marches like a general.
- **Umbral Ninja** always keeps one hand on the hilt.
- **Soul Reaper** slouches along with the sickle over a shoulder.
- **Witch Hunter** stalks with the crossbow up.
- **Beast Master** lopes like a wolf, chest near the ground.
- **Oracle** floats cross-legged.
- **Gambler** riffles the deck and strolls, even in a hurry.
- **Engineer** thumps the cannon until it stops rattling, and waddles.
- **Sniper** is quiet, compact and patient.

**Changed: attacks and abilities**
- There are now about 120 different moves instead of 15. Attacks have 8
  drawn frames instead of 4, so there is a real wind-up, a snap and a follow
  through.
- Moves can roll, flip and twirl the whole body (cartwheels, backflip shots,
  spinning blades).
- Every ability has its own move. Buffs, heals and turrets, which used to
  show nothing, now strike a pose. The pose is only for show: you can still
  move and attack during it.
- **Hundred Fists** shows a new punch for every hit, and so do the other
  multi-hit abilities.
- Pistols, the hand cannon, both shields and the gauntlets were redrawn.

**Changed: every class has its own effects**
- Slashes, impacts, muzzle flashes and shockwaves are drawn in each class's
  own shape and colours: embers for the Berserker, lightning for the
  Stormfist, gears for the Engineer, silver crosses for the Witch Hunter,
  crosshairs for the Sniper and so on.

**Changed: abilities that felt too alike**
- **Witch Hunter:** normal bolts no longer pierce, and hit about 12% harder
  instead. **Silver Volley** is now five bolts fired one after another into
  one target, each hitting harder than the last.
- **Sniper:** Suppressing Fire is replaced by **Vantage Point**: leap
  backward, safe from harm, and fire one heavy round that knocks back
  whatever was chasing you. It keeps the old level, Mana cost and cooldown,
  and stays in the same hotbar slot. Piercing is now the Sniper's own thing
  among the advanced marksmen.
- **Engineer:** turrets can only be built standing on the ground. Trying it
  in the air costs no Mana and starts no cooldown.
- **Gunslinger:** **Ricochet** really ricochets. The bullet bounces from
  monster to monster and can hit 5 of them, even ones behind you.

**Fixed**
- The login screen showed v0.15.1. It now always shows the real version.

**Added: preview tool**
- `preview-moves.bat` draws every move of every class as film strips (one
  picture per class, in `moves_preview`), and all the effects in
  `effects_preview.png`.
- The Spine files from `export-spine.bat` now have each weapon's own moves,
  and the player sprite sheets were redrawn to match.

**Where the art comes from:** everything is still drawn by the game's own
code. The sprite packs in the Assets folder were used for ideas about motion
only. Nothing from them is copied into the game.

**Tests**
- 137 in the rules engine (up from 133), 9 end-to-end on the server, 26 on
  the drawing side.
- New: Ricochet bounces to a monster behind you, Silver Volley fires exactly
  five bolts that don't pierce, Vantage Point carries you backward unharmed,
  turrets need ground, every class moves differently from every other, every
  class has its own effects, and resting weapons don't sink into the floor.
- Every strike of every class and advanced class still lands inside its
  hitbox. Attack timing and hitboxes are unchanged.

**Note for mixed versions:** 0.18.0 and 0.19.0 games can still play together,
but the older game shows a plain jab whenever a 0.19.0 player uses one of the
new moves, until it is updated.

---

## 0.18.0 – Chibi characters and player sprite sheets
*3 December 2026*

Main game. The network protocol hasn't changed, so 0.18.0 and 0.17.0 games
still talk to each other (see the note at the bottom about new options).

**Changed: chibi characters**
- Every character - you, other players and NPCs - is now drawn chibi
  style: a big head and expressive face on a small, slim body, like the
  reference art. The head and hair are about 45% of the height.
- Faces turn three-quarters toward you and the eyes are bigger.
- Shoes plant properly when a heel is lifted, so feet no longer sink into
  the ground in some attack poses.
- Hitboxes, attack timing, damage and the server are untouched. Every
  attack still lands inside its own hitbox (checked by the tests).
- Characters breathe, their hair sways a little, and they blink now and
  then while standing still.

**Added: new looks (character creator)**
- Hairstyle: **Layered Side-Sweep** - medium, layered, side-swept fringe.
- Hair colour: **Sakura** (pink-purple). Skin tone: **Warm Tan**. Dye: **Snow**.
- Tops: **Training Tee** (loose white tee) and **Fighter's Harness**
  (leather vest, bracers and a shoulder guard).
- Bottoms: **Training Shorts** (white, with a waistband). Shoes: **Barefoot**.
- New **Outfit** button in the creator puts on one of four ready-made
  looks: Training, Adventurer, Fighter or Mage.
- All new options were added to the end of their lists, so every existing
  character keeps exactly the look it had.

**Added: player sprite sheets**
- `export-spine.bat` now also draws sprite sheets for both body types in
  all four outfits: idle, light attack, heavy attack, block and jump, four
  frames each, in a fixed 4x5 grid of 96x96 frames, with JSON describing
  every frame, its timing and the pivot. Previews come with them.
- The sheets are built into the game. A character wearing one of the four
  outfit looks (with that outfit's weapon) is drawn from its sheet, so
  painting over a sheet changes the game. Every other look is drawn as
  before.
- A new guard/block animation is drawn for the sheets. The game has no
  block action yet, so it isn't seen in play.
- See "Player sprite sheets" in CHARACTERS.md.

**Note for mixed versions:** a 0.17.0 game seeing a 0.18.0 player who uses
one of the new options shows a different (older) option in its place until
it updates.

---

## 0.17.0 – Six character slots, and a class command for testing
*22 November 2026*

Main game. The network protocol hasn't changed, so a 0.17.0 game and a
0.16.0 one still talk to each other. Update everyone anyway: see the note
at the bottom.

**Changed: six character slots**
- An account now holds **6 characters instead of 3**. Character select
  shows them as two rows of three.
- Arrow keys (or WASD) move between slots: left and right walk along a
  row, up and down jump between the rows.
- Each slot now shows your **advanced class** if you have one, so a
  Berserker reads "Lv.32 Berserker" rather than "Lv.32 Vanguard".
- Characters you already have are untouched, and the save file needed no
  changes.

**Added: `/class` – change class at will (admins only)**

For testing. It puts a character into any class, at any level, as many
times as you like, ignoring everything the game normally asks of you: no
level 10, no level 30, no instructor, and it works on a class you have
already chosen.

- In game: `/class <player> <class>`, or the new **Class** box in the
  Admin Panel (F9), which suggests names as you type.
- In the server window: `class <name> <class>`. Type `classes` to see
  every name it takes.
- `me` means yourself, so `/class me berserker` is the quick one.
- It takes a starting class (`novice`, `vanguard`, `duskblade`,
  `stormfist`, `windrunner`, `aethermancer`, `gunslinger`) or an advanced
  class (`berserker`, `paladin`, `surge_monk`, `warlord`, `umbral_ninja`,
  `soul_reaper`, `witch_hunter`, `beast_master`, `oracle`, `gambler`,
  `engineer`, `sniper`). Spaces, dashes and capitals don't matter, so
  `/class me "Surge Monk"` works too.
- Naming an advanced class sets the class under it as well, so
  `/class me sniper` makes you a Gunslinger **and** a Sniper in one go.
- Going back to `novice` clears your advanced class too.

What happens to your character each time:
- You are handed that class's starting weapon, and the old one goes into
  your bag (or onto the floor if the bag is full).
- **Every ability point you have spent comes back**, so you can rebuild
  your stats around the new class's main stats. Your level, gold, items
  and quests are left alone.
- Skills for your new class are learned up to your level, and you are
  healed to full.

Only admins can use it. The host gives someone the admin role by typing
`admin <name>` in the server window, as before.

**Note on playing with 0.16.0**
- The protocol is the same, so old and new can play together.
- A player still on 0.16.0 only sees their first **3** characters. Their
  other three are safe on the server and come back as soon as they
  update. Nothing is deleted.

**Tests**
- 133 in the rules engine (up from 131), 9 end-to-end on the server.
- New: every class name `/class` accepts is understood and is unique; the
  command moves a character between classes and advanced classes and back
  to Novice, handing over weapons and refunding points; an account holds
  six characters through saving and loading, and a seventh is dropped
  rather than corrupting the file; and the server end-to-end test runs
  `/class` on another player and checks they are told about it.

---

## 0.16.0 – Real fighting stances, and the art opened up for Spine 2D
*22 November 2026*

Main game. Works with 0.15.1 servers and players (the network protocol
hasn't changed), so nobody has to update at the same time. Everyone keeps
the characters they already have.

**Changed: every weapon now has its own fighting stance**

Up to now an attack barely moved the body — the four frames of a swing
looked almost the same, and every weapon was held the same way. Now each
of the 18 weapons has six stances of its own, taken from the sprite
sheets, and the game poses your character into them.

- Standing ready in battle, you hold a proper guard: the katana at chudan,
  the greatsword resting on the shoulder, gauntlets tucked up like a boxer,
  the bow low with an arrow nocked.
- An attack now reads as **guard → wind-up → strike → follow-through**
  instead of four near-identical frames.
- Feet move too. The stances set where each foot stands and how far the
  heel is lifted, so the character shifts weight into a swing.
- Bows and crossbows actually draw the string back to the face, and guns
  are shouldered and aimed.

Nothing about damage, range or timing changed. Strikes land in exactly the
same place as before — there is a test that checks every weapon's every
attack still lands inside its hit box.

A few attacks keep their old poses on purpose: **spins, dives, stomps,
kicks, sweeps and rises**, because those strike with the feet or the whole
body and a hand-led stance fights against them. Bows and guns only use the
new stances for shots; their close-range pokes stay as they were, or the
strike landed behind the character.

**Fixed**
- **Shields no longer cover the character.** The round shield and the
  greatshield now sit over the body but under the head, so they never hide
  the face, and they're shaded as the far arm because that's the hand
  holding them.
- **Dual pistols point forward.** The pistol art is drawn at an angle
  across the fist, which the new stances weren't allowing for, so both guns
  came out twisted about 50 degrees.
- **Bows are held in the bow hand.** The sprite sheets call the drawing
  hand the front one; the game always draws a weapon in the front hand, so
  the two now swap over for bows.
- **Elbows bend the right way.** When a hand had to come in close to the
  body — a shouldered crossbow, for instance — the arm could solve itself
  inside out and shoot up past the head.

**Added: the art can now be opened in Spine 2D**

Galebound has never had any picture files; everything is drawn by code
while the game runs. Two new tools write it all out as real files.

Run `export-spine.bat` (or `export-spine.sh`) and you get a `spine` folder
holding:

- A **jointed character** for Spine 2D, masculine and feminine: 21 bones,
  one picture per body part, and Spine skins for every hairstyle, top,
  pair of trousers, pair of shoes, hat, cape, face and weapon.
- **366 animations**, already keyed frame by frame — idle, run, jump, fall,
  dodge, hurt, talk and climb, plus every weapon's battle stance, idle and
  all fifteen attacks.
- **Sprite sheets** for everything else: one per monster (frames across,
  states down), plus scenery, town props, ground tiles, all item icons and
  all skill icons. Each sheet has a `.json` beside it saying what is in
  each square and where.
- A `check-masculine.png` of frames drawn by the game itself, so the rig
  can be held up against the real thing. The joints land on the same pixel.

This writes files out only; the game does not read Spine files back. There
is a `README.txt` in the folder explaining all of it, including how to
export other skin tones and dye colours.

**For anyone reading the code**
- `src/stances.rs` is new and holds all 108 stances as plain numbers you
  can edit by hand. The comments at the top explain the units.
- `src/charsprite.rs` turns a stance into joint angles by working backwards
  from where the hands and feet should be.
- `src/spine_export.rs` and `src/sheet_export.rs` are the two export tools.
  They are test-only, so they add nothing to the built game.
- `preview-poses.bat` now also draws `stance_preview.png`, every weapon in
  every stance.

---

## 0.15.1 – Everyone's effects, and options to hide them
*6 November 2026*

Main game. Works with 0.15.0 servers and players (the network protocol
hasn't changed), but update everyone to see each other's new effects.

**Changed: you now see other players' effects**
- Other players' **turrets**, **spirit hawks** and **orbiting stars** now
  show on your screen. They're just for show on your side: only their
  owner's copy hurts monsters or heals.
- **Mender Turrets** send their healing sparks to their owner.
- **Thunder Palm's** lightning now leaps between monsters when other
  players use it too.
- **Engineers'** cannon shots explode for everyone to see.
- **Party abilities** (Sanctuary, Battle Standard, Starlight Blessing) flash
  a holy ring around the player who used them.

**Added: Effects options** (Settings → Graphics)
- Three new rows:
  - **Companions:** turrets, hawks and orbiting stars;
  - **Ability effects:** ability shots, lightning, explosions, auras, and
    ability names over other players;
  - **Weapon effects:** basic attack swings, shots and cannon blasts.
- Each one can be **Everyone**, **Only mine** or **Off**.
- Hiding effects only changes what you see: abilities still hit, and
  turrets and hawks still work. Monsters' attacks always show.
- Your choice is saved with your other settings.

---

## 0.15.0 – Gunslingers, advanced classes & the Skyreach Highlands
*6 November 2026*

Main game (the chibi art trial is still 0.12.1-trial and doesn't have
these yet). Online play needs everyone on 0.15.0 (network protocol 6).

**Added: the Gunslinger (6th class)**
- Dual pistols and acrobatics. Main stats: DEX, then LUK. Triple jump.
- Moves include Quick Draw, Cartwheel Shot (dash forward, can't be hurt),
  Backflip Shot, Gunfire Dive, Corkscrew Leap and Bullet Rain.
- Abilities: Ricochet (Lv 10), Acrobat's Flair (Lv 12), Bullet Dance (Lv 15)
  and Dead Eye (Lv 20).
- Taught in the new town of **Dustwind Gulch**. It's in the desert, at the
  end of the **Sunscorch Trail** (the sixth road from Wayfarer's
  Crossroads, Lv 11-13). The **Rattlesnake Mesa** hunting ground (Lv 18-21)
  lies east of it.
- Gunslinger weapons run from Lv 10 to the Gold and Red Tempest Vault tiers.

**Added: advanced classes at level 30**
- Every class can advance into one of two advanced classes. Talk to your
  class instructor, or to Grandmaster Aldric in Skyreach Citadel. The choice
  is permanent.
- An advanced class keeps all of your old moves and abilities. You get:
  - a new weapon type, which changes how your attacks feel (size, speed
    and damage);
  - 2 new abilities, at Lv 30 and Lv 40;
  - 3 passive abilities, at Lv 30, 35 and 45. These are always on, and
    they're shown in the Abilities window.
- **Vanguard:**
  - **Berserker** (Greatsword): Cataclysm Cleave, Blood Frenzy. Passives:
    Bloodlust (stronger below half HP), Greatsword Mastery and Undying Fury
    (heals you for part of the damage you deal).
  - **Paladin** (Greatshield): Sanctuary (heals and shields the whole
    party), Judgement Slam. Passives: Provoke (monsters target you first
    online), Aegis (15% less damage) and Guardian's Oath.
- **Stormfist:**
  - **Surge Monk** (Nunchucks): Chain Surge, Thunder Rush. Passives: Flow
    State (combo damage), Lightning Reflexes and Static Overload (crits arc
    lightning).
  - **Warlord** (War Staff): Battle Standard (buffs the party),
    Earthshaker Sweep. Passives: Commanding Presence, Staff Mastery and
    Warlord's Resolve (an emergency heal).
- **Duskblade:**
  - **Umbral Ninja** (Katana): Iaido, Shadow Clone. Passives: First Blood
    (your first hit on every monster is a crit), Ninjutsu and Vanish (a
    chance to dodge hits).
  - **Soul Reaper** (Kusarigama): Chain Reap (drags monsters in), Death
    Spiral. Passives: Reaper's Window (+35% damage after a dodge), Soul
    Harvest (kills shorten your cooldowns) and Soul Siphon.
- **Windrunner:**
  - **Witch Hunter** (Crossbow, piercing bolts): Silver Volley, Hex Trap.
    Passives: Hex Bane (+30% against bosses), Steady Hands and Executioner.
  - **Beast Master** (Greatbow): Spirit Hawk (a companion that dives at
    monsters), Stampede Arrow. Passives: Wild Instinct, Alpha Bond (your
    pet's bonuses doubled) and Feral Volley (every 3rd shot fires twice).
- **Aethermancer:**
  - **Oracle** (Cosmic Orbs): Starlight Blessing (heals and buffs the
    party), Cosmic Convergence. Passives: Orbiting Stars (orbs circle you
    and burn monsters), Foresight and Astral Mind.
  - **Gambler** (Deck of Cards): Wild Card (½× to 4× damage), Jackpot (one
    of four random buffs). Passives: Lucky Streak, Loaded Dice and House
    Edge (a chance of double damage).
- **Gunslinger:**
  - **Engineer** (Hand-Cannon, exploding shots): Sentry Turret (shoots
    monsters), Mender Turret (heals you and the party). Passives: Heavy
    Ordnance, Overclock and Field Plating.
  - **Sniper** (Omni-Rifle, fast piercing rounds): Headshot, Suppressing
    Fire. Passives: Steady Aim (+25% crit while standing still), Long Shot
    (more damage at range) and Marksman.
- Party abilities (Sanctuary, Battle Standard, Starlight Blessing and Mender
  Turret pulses) reach party members on the same map nearby.

**Added: levels 30-60 – the Skyreach Highlands**
- **The level cap is now 60.** EXP needed per level is 30% higher from
  level 20 onwards, so the 20s take longer.
- **Cloudstep Pass** (Lv 28-31) climbs from the east end of Wayfarer's
  Crossroads to **Skyreach Citadel**. The Citadel is the Highlands hub, with
  shops for Lv 30-50 gear and weapons for every class and advanced class, an
  inn, a pet shop and a waystone.
- Six new hunting grounds:
  - Frostveil Tundra (31-35) and Glacier Hollow (35-40);
  - Emberfall Caldera (40-45) and Cinderspire Wastes (45-50);
  - the Stormcrown Isles (50-55, over the Skybridge) and the Shattered
    Heavens (55-60).
- New snow, volcano, sky-isle and desert scenery.
- **40 new monsters.** New kinds include Cactlings, scorpions, yetis,
  golems, salamanders, wyrmlings and bats.
- **Equipment:**
  - Skyreach (Lv 30), Frostguard (Lv 40) and Emberweave (Lv 50) armour sets;
  - class weapons at Lv 30, 40 and 50;
  - 5 weapons for each advanced class;
  - three dungeon sets: Rimeheart (Gold), Cinderforged (Red) and Celestial
    (Red);
  - Grand potions, the Skyreach Elixir and the Titan Tonic.
- **Quests:**
  - a Highlands story from Jory, Grandmaster Aldric, Captain Brannoch, Sage
    Ilyra and Skywatcher Oriel;
  - two Dustwind Gulch quests.
- **New achievements:** Lv 40/50/60, advancing, and clearing each new
  dungeon.

**Added: three co-op dungeons** (enter through the Delvers in Skyreach
Citadel; parties share a copy, like the Tempest Vault). Flying monsters live
inside them.
- **The Frozen Throne (Lv 35+):**
  - **Rime Colossus:** Blizzard (stand still and you freeze solid – keep
    moving) and Avalanche (snowballs roll in from both walls – jump them).
  - **Glacia, the Frost Wyrm** (flies): Icicle Barrage aimed wherever you
    stand. Ice Shield makes her immune until you smash her three Frost
    Crystals, then she's stunned.
- **The Cinder Sanctum (Lv 45+):**
  - **Magmaw:** Overheat is a damage race – hurt it enough while it glows
    and it's stunned; fail and it explodes in a supernova. Eruption leaves
    lava pools.
  - **Ignaroth, the Cinder Dragon:** Flame Breath sweeps the arena.
    Inferno sets the half of the arena it faces on fire – cross to the
    other half. Wing Gust pushes everyone back.
- **The Celestial Spire (Lv 55+):**
  - **Sol and Luna, the Aether Twins**, fought together: Solar Flare and
    Lunar Rain.
  - Kill one and the other goes into Eclipse. Finish it within 10 seconds,
    or it brings its twin back at 40% HP.
- Each clear gives that dungeon's cache: shards and a 35% chance of its
  gear.

**Changed: the world map**
- The map now has two regions, the Gale Lowlands and the Skyreach
  Highlands, with tabs to switch between them. The Lowlands were re-laid
  out to fit Dustwind Gulch.

**Notes**
- Turrets, the spirit hawk and orbiting stars are only drawn on their
  owner's screen. Their hits still count online.

---

## 0.14.0 – Admins, duels, new magic & boss arenas
*6 November 2026*

Main game (the chibi art trial is still 0.12.1-trial and doesn't have
these yet). Online play needs everyone on 0.14.0 (network protocol 5).

**Added: the admin role**
- The server host gives someone the admin role by typing `admin <name>` in
  the server window (`unadmin <name>` takes it away, `admins` lists them,
  `kick <name>` disconnects someone). Admins can also make other admins.
  The list is kept in `admins.txt`, so it survives restarts.
- **In-game badge:** admins have a gold **GM** crown tag and a gold name
  over their head, and a `[GM]` prefix in chat.
- **Admin Panel (F9, or Admin in the pause menu):** a live player list
  (level, class, map, muted), buttons for Go to, Summon, Heal, Mute/Unmute,
  Kick and Make/Remove admin, give gold / set level / give items (with item
  suggestions), God mode, Clear monsters, server-wide Announcements, Spawn
  monsters (with suggestions), a free command line and a results log.
- **Chat commands** for admins: `/help`, `/players`, `/announce`, `/goto`,
  `/summon`, `/heal`, `/give`, `/gold`, `/level`, `/god`, `/spawn`, `/clear`,
  `/mute`, `/unmute`, `/kick`, `/admin`, `/unadmin`. `me` means yourself.
  Non-admins can't use them – the server checks every command.

**Added: duels**
- Right-click a nearby player → **Duel** (or type `/duel <name>`). They get
  an invite; after a 3-second countdown you fight for up to 90 seconds.
- Duel hits do reduced damage and **can't kill**: the first one knocked
  down to 1 HP loses. `/yield` gives up. Leaving the map forfeits.
- Your opponent's name turns red with crossed swords, and a timer shows at
  the top of the screen.

**Added: zoom**
- Settings → Graphics → **Zoom** (70% to 130%) changes how much of the
  world you can see. It's remembered between sessions.

**Changed: skills**
- **Aethermancer – Arcane Bolt:** now calls lightning down from the sky
  onto up to 4 monsters in an area in front of you, each bolt bursting
  where it lands.
- **Aethermancer – Starfall is now Meteor:** a powerful meteor crashes down
  diagonally onto the nearest monster and explodes, damaging everything in
  a wide area. (Hotbars that had Starfall get Meteor automatically.)
- **Stormfist – Thunder Palm:** now a lunging palm strike whose lightning
  **chains** to up to 3 nearby monsters, with sparks crackling off your
  hand.
- **Stormfist – Hundred Fists:** a new animation – you can see the front
  and back fist alternate on every one of the 6 hits.
- **Ranged attacks aim in a cone:** arrows, knives, bolts and orbs curve
  toward the nearest monster within about 38° of where you're facing, so
  ranged characters can hit monsters above or below them.

**Changed: Tempest Vault (co-op dungeon)**
- **New layout:** steps, a sunken crypt, a sunken gallery and terraces
  instead of one flat corridor, and a proper **arena for each boss**,
  walled in by pillars (double jump over them) with ledges inside.
- **The Gatekeeper** has two new mechanics:
  - **Shield Up:** it plants a glowing shield and sends shockwaves along the
    floor. Hits from the front only do 10% damage – get behind it (jump
    over it or use the ledges). It won't turn round while shielded.
  - **Portcullis:** iron spikes rattle down from the ceiling across the
    whole arena. Look for the gaps.
- **The Stormwarden** has two new mechanics:
  - **Vortex:** a whirlwind drags everyone toward it, then bursts outwards
    in a ring of bolts. Run!
  - **Live Floor:** sparks crawl across the floor, then the whole arena
    floor is electrified. Anyone standing on the ground gets shocked –
    climb onto the ledges. Meanwhile it shoots at the people up high.
- Both bosses use these more often once they're below half health, and
  neither can be lured out of its arena.
- **Flying monsters now live in the vault:** new **Stormkites** (they
  screech and dive) and **Vault Wisps** (they hurl starfire) join the
  Galewraiths.

**Changed: no more flying monsters in the field**
- Gustlings, Lanternwisps, Squallsprites, Gloomwisps and Voidgusts now walk
  the ground and fire straight shots at you; Galehawks and Thunderhawks
  stalk the ledges and charge. Quests and signs that mentioned them flying
  were updated.

**Changed: prices**
- Pets now cost a flat **15,000 gold**. Everything else keeps the 5× prices.

**Fixed**
- Jumping left or right off a ladder into a platform or ledge no longer
  teleports you to the other side of it.

---

## 0.13.0 – Crafting, cooking, housing & the Tempest Vault
*4 November 2026*

Main game (the chibi art trial is still 0.12.1-trial and doesn't have
these yet).

**Added: crafting**
- Three crafts, each with its own **crafting level** (1–30) and EXP bar:
  **Weaponsmithing**, **Armoursmithing** and **Cooking**. Recipes unlock as
  your level rises; recipes far below your level give less EXP.
- **Craft at the right NPC:** talk to any class town's weaponsmith
  (Craft → weapons) or armourer (Craft → armour), Garrick's forge in
  Breezehollow (both), Bramwell the cook in Breezehollow or any innkeeper
  (Cook). Shopkeepers who craft now offer "Browse wares" or "Craft".
- **Crafting window:** tabs per craft, a recipe list showing how many you
  can make, and a detail panel with stats, materials (have / need), the
  small gold fee and EXP. Craft 1, 5 or all at once.
- **70 recipes:** intermediates (Iron Ingot, Seasoned Plank, Wool Cloth,
  Shadowsilk Bolt, Storm Alloy), weapons for every class, armour and
  accessories, furniture, and meals.
- **New crafted gear:** Lv 16 Epic weapons for each class (Stormguard Saber,
  Nightglass Kris, Thunderclap Cestus, Hawkwing Recurve, Wisplight Rod) and
  two Lv 16 accessories.
- **New materials from monsters:** Sturdy Branches, Wild Herbs, Wild Game,
  Speckled Eggs, Glowcap Mushrooms, Crab Meat and Sky Honey; Flour, Milk and
  Spice Pouches are sold by cooks and general stores. Loot tooltips now say
  when something is a crafting material.

**Added: cooking & food buffs**
- **10 meals** (Herb Flatbread up to the Gale Feast) give long buffs of
  15–30 minutes: HP, defence, attack %, crit, Mana, main stats, move speed,
  and some heal HP or Mana every second.
- **One meal at a time:** eating another replaces it. Meals survive logging
  out, and the buff bar counts them down in minutes.

**Added: player housing**
- Buy the **Breezehollow House Deed** from **Rosalind** (Hollowhome Estates,
  west Breezehollow) and use it: the house door next to her office is yours.
- **Furniture:** 15 pieces, bought from Rosalind or crafted. Talk to **Hobb**
  the housekeeper to place them in 8 spots or put them back in your bag.
- **Useful furniture** (stand next to it and press Talk):
  - Feather Bed: full heal and **Well Rested** (+10% EXP from monsters for
    30 minutes);
  - Storage Chest: **48 extra storage slots** (click to move items between
    the chest and your bag; Shift moves one);
  - Cooking Stove: cook at home; Workbench: forge weapons and armour at home.
- Online, your house is private to you.

**Added: co-op dungeon – the Tempest Vault (Lv 20+)**
- Talk to **Maren** at the east end of Wayfarer's Crossroads. Everyone in
  your party who enters goes into the **party leader's vault**; other
  players get their own. Solo works too.
- The Hall of Wisps leads to **the Gatekeeper**; beating it opens the inner
  gate. The Vault leads to **the Stormwarden**. Five new storm-touched
  monsters, and nothing respawns, so clear it together.
- Vault monsters get **+60% HP for each extra party member**.
- **Personal rewards:** everyone who helps beat the Stormwarden gets a
  **Tempest Vault Cache**: 3–6 Gale Shards, a 45% chance of a **Gold** item
  and a 6% chance of a **Red** item (and a rare Stormwarden Trophy).
- **New rarity tiers:**
  - **Gold** (Lv 22): Galeheart weapons for every class, a 5-piece armour set
    and 3 accessories. From caches and rare drops, or crafted with Gale
    Shards at crafting level 22.
  - **Red** (Lv 24): Crimson Tempest weapons, armour and accessories. Vault
    caches only.
- The vault is on the world map; logging out inside puts you back at the
  Crossroads.

**Added: improved quest log** (Quest Log key)
- Now a proper window with tabs:
  - **My Quests:** in progress, ready to turn in and completed, each with
    its current objective, plus a **Track** box per quest (untracked quests
    leave the on-screen tracker) and a **Hide completed** option.
  - **Available:** quests you can take now, and the next ones waiting on
    your level, with the NPC, the map they're on and the rewards.
- Your tracking choices are saved with your character.

**Fixed**
- **Choose Your Path:** if you already have a class, Aurel skips straight to
  the reward instead of telling you to change class. Characters stuck on the
  quest can turn it in right away.
- **Prices up 800%:** everything bought from a shop costs 9 times as much
  (a Red Potion is 135g, pets are 90,000g). Shops still pay the old prices
  when you sell, so gold goes further from monsters than from flipping items.
- **Mana in combat:** you could play the whole game without a Mana potion.
  - While in combat (5 seconds after your last hit given or taken) passive
    Mana regeneration runs at 25%.
  - Basic hits give back 0.5 Mana (was 1.5); basic projectiles 0.35 (was 1).
  - The Sparkwing's Mana Spark and Mana meals slow down in combat too.
  - Out of combat, regeneration is as before.

**Achievements:** 7 new ones (crafting, cooking, housing and the vault).

**Tests**
- 131 in total. New: crafting levels, recipes and stations, meals and
  relogging, combat Mana regen, house deed / furniture / storage / bed,
  the vault gate, bosses and caches, party vault sharing, the class quest
  fix, available quests and tracking, prices, and a server test where a
  party shares one vault (with tougher monsters) while a stranger gets their
  own.
- `cargo test -p galebound art_preview -- --ignored` draws the new furniture
  and icons into `art_preview.png`.

**Online:** the protocol changed, so the host and every friend need 0.13.0.
Characters carry over; new save fields are added automatically.

---

## 0.12.1-trial – Hairstyles: afro-textured styles & restyle
*4 November 2026*

Chibi art trial only (the main game is still 0.11.0).

**Added: 10 new hairstyles** (20 in total)
- **Big Afro**: a round cloud of coily curls framing the face.
- **Afro Puffs**: slicked back into a puff on top and one at the back, with
  a hair tie.
- **Cornrows**: neat braids from the hairline straight back, ending in two
  short plaits with beads.
- **Box Braids**: parted scalp and long braids down the back with gold and
  shell beads, one braid falling over the shoulder.
- **High-Top Fade**: a flat-top block over faded sides.
- **Two-Strand Twists**: chunky twists all round the head.
- **Locs Bun**: locs pulled up into a big bun, a few loose locs at the back.
- **Bantu Knots**: neat parts and four coiled knots.
- **360 Waves**: a close crop with rippling waves, crisp line-up and fade.
- **Curly Top Fade**: springy curls on top, faded sides.

**Changed: every existing style restyled**
- A natural hairline that curves down at the temple into a small sideburn,
  instead of a square cut. Short styles show the ear, with the hairline
  curving round behind it.
- Strand lines give straight hair flow; textured hair gets its own curl
  texture; locs and twists have a twisted-rope look; braids have a plait
  pattern.
- Long Locs get gold loc cuffs; the Braided Crown is a real plait round the
  head; the bob has a side-swept fringe and ends turning under; the
  ponytail is pulled back to a tie; long hair has centre-parted curtains.
- Saved characters keep their style: the first 10 styles keep their numbers.

**Added: easier to edit**
- All hairstyles live in their own file, `src/hair.rs`, with notes on the
  coordinates and helpers (hairline cap, fade, curls, ropes, braids, beads).
- `preview-hair.bat` draws every style in idle, running, jumping and hurt
  poses into `hair_preview.png`.

**Online:** run the server from the trial folder so the new styles are
saved. A 0.11.0 server or player sees styles 11–20 as one of the first 10.

---

## 0.12.0-trial – Chibi art trial (separate build)
*4 November 2026*

A **trial build** kept apart from the main game: it builds to
`GaleBound_Trial_Windows\GaleboundTrial.exe`, its window says "Chibi art
trial", and it keeps its own saves and settings (`%APPDATA%\GaleboundTrial`),
so your main characters are never touched. The main game stays on 0.11.0.

The character art is redrawn in the style of the reference sprites in
`Sprites\CharacterSpriteSheet` (original art, not copied from them):

**Changed: proportions**
- Chibi body: a big round head about half the character's height on a small
  body with short, stubby arms and legs and round fists.
- Characters are about the height of their hitbox (they were a bit taller).
- Hair, hats and faces grow with the head; long hair (ponytails, locs,
  braids) is shortened so it still ends around the hips.
- New bigger face for the big head: tall near eye, narrow far eye, larger
  highlights. All six faces, blinking, hurt and talking are redrawn.
- The defeated pose is redrawn to match.

**Changed: shading**
- Outlines take a dark version of the colour they border (warm brown around
  skin, dark red around a red shirt) instead of one flat ink colour.
- Shading fades in softly over three pixels instead of hard cel bands.

**Gameplay:** unchanged. Hitboxes, damage, timing and controls are the same
as 0.11.0, and every melee strike still lands inside its hitbox:
- the high kick steps forward into the kick so the shorter leg reaches;
- the air down strike and diving attack angle the weapon so it stays
  above the floor;
- feet now rest on the heel or toe, whichever is lowest, so tilted feet
  never sink into the ground.

**Online:** same protocol, so the trial can join a 0.11.0 server and play
with friends on the main build (they see their own art style).

**Tuning it:** the proportions are a handful of numbers at the top of
`src/charsprite.rs` (`THIGH`, `SHIN`, `UPPER`, `FORE`, `HEAD_RISE`,
`TORSO_K`, `HAIR_LEN`, `HEAD_K` for head size) and `OUTLINE_DARK` for the
outlines. See CHARACTERS.md.

---

## 0.11.0 – Idle, battle stance & hitbox-true attacks
*3 November 2026*

**Changed: standing around**
- **Relaxed idle:** players and NPCs no longer stand with their fists up.
  Out of combat everyone stands at ease with arms down and the weapon
  lowered: blades and clubs held low, daggers pointing down, the bow upright
  at the side and the staff held like a walking stick.
- **Battle stance:** attack or get hit and your character drops into a
  fighting stance (fists up for Stormfists and Duskblades, weapon ready for
  everyone else). It relaxes again 5 seconds after the fighting stops.
  Other players see your stance too.

**Fixed: attacks line up with their hitboxes**
- Melee strikes now visibly land where they actually hit. Hitbox sizes,
  damage and timing are unchanged, so combos feel the same.
  - Side thrusts and lunges were aimed at head height; they now strike
    through the middle of the hitbox.
  - The heavy uppercut swung straight up over the head; it now drives
    forward and up into the hitbox in front of you.
  - The air down attack pointed forward; it now strikes down at what's
    below you.
  - Stormfists and Windrunners now do a **heel drop** for their air down
    attack (the leg stamps straight down), since their arms couldn't reach
    the hitbox under them.
  - Jabs and the air spin are aimed into their hitboxes.
- The white swing crescent was drawn a quarter of the hitbox too far back;
  it's now centred on the real hitbox.

**Added: easier to edit**
- All poses moved into one file, `src/poses.rs`, written as plain numbers
  with readable names and comments. A new guide, `CHARACTERS.md`, explains
  how to change a pose step by step.
- `preview-poses.bat` draws every class in every pose into
  `pose_preview.png`, with each attack's real hitbox shown in red, and checks
  that every melee strike lands inside its hitbox. No need to start the game.
- Press **F3** in the game to show hitboxes (you in green, monsters in blue,
  your attack in red while it can hit).

**Tests**
- New tests: every class's melee strikes land inside their hitboxes, the
  idle keeps hands low while the battle stance raises them, and attacking
  starts the battle-stance timer.

**Note:** no protocol change, so 0.10.x and 0.11.0 play together. Players
on 0.10.x see 0.11.0 players' battle stance as the old idle, and the heel
drop as a jab.

---

## 0.10.2 – Android controller fix
*3 November 2026*

**Fixed**
- **Controllers on Android:** the first Windows APK build used the standard
  miniquad library instead of Galebound's patched copy, so gamepad buttons
  and sticks would not have worked on phones. macroquad is now pinned to the
  version the patch is made for (0.4.14), so every build uses the patch.
- Removed two harmless compiler warnings from the Android build.

---

## 0.10.1 – Build the APK on Windows
*2 November 2026*

**Added**
- `build-android.bat`: builds `Galebound.apk` on Windows 10/11 with Docker
  Desktop (double-click it in the source folder). No game changes, so 0.10.1
  plays with 0.9.x and 0.10.0.

---

## 0.10.0 – Android, touch & controllers
*2 November 2026*

**Added**
- **Android version** (phones and tablets, Android 5.0+, landscape). It
  plays on the same servers as the PC version: Android and PC players see
  each other, party, trade and chat as normal. Build the .apk on Linux with
  `./build-android.sh` (needs Docker; see `android/README.md`).
- **Touch controls**, shown automatically on Android (and on a PC touch
  screen once you touch it):
  - a floating joystick (put your thumb anywhere bottom-left);
  - Jump, Attack, Heavy, Dodge, Talk and Loot buttons;
  - small Menu, Bag, Chat and Quest buttons.
  Windows, the hotbar and menus work by tapping; tap another player for
  their menu (profile, whisper, party, trade...). The controls hide while a
  window is open. Text boxes and chat bring up the phone's keyboard, and the
  phone's Back button works like Esc.
- **Controller support**:
  - Xbox-style pads on Windows (XInput) and Linux (`/dev/input/js*`), and
    Bluetooth / USB pads on Android.
  - Layout: left stick / D-pad move, A jump, X attack, Y heavy, B dodge,
    RB talk, LB pick up, L3 potion, R3 quest log, Start menu, Back / Select
    bag.
  - Hold LT + A / B / X / Y for hotbar 1-4, or RT + A / B / X / Y for 5-8.
  - The pause menu, dialogs and the defeat screen work with the pad
    (D-pad to move, A to choose, B / Start to go back).
- The pause menu now has Friends & Party, Guild and Achievements (handy on
  touch screens and controllers).
- **Linux builds** of the game and server (x86-64; Zorin OS 17 / Ubuntu
  22.04 or newer).

**Technical**
- The project now includes a lightly patched copy of miniquad (the window and
  input library) in `third_party/`. Android drops controller buttons and
  sticks by default; the patch passes them through.
- Android saves and settings go in the app's private storage.

**Note:** no protocol change: 0.9.x and 0.10.0 clients and servers all work
together. The Android build hasn't been run on a phone yet (it can't be built
here); please report anything odd.

---

## 0.9.1 – 1080p rendering
*2 November 2026*

**Added**
- **Resolution** option in Esc > Graphics: 1280 x 720, 1600 x 900 or
  1920 x 1080. The game now draws at the chosen resolution instead of a
  640 x 360 canvas scaled up. You see the same amount of the world with the
  same layout, but edges, glows, shapes, text and scrolling are much finer,
  and the pixel art stays crisp.
- In a window, the window resizes to the chosen resolution. In Windowed
  Fullscreen or Fullscreen, the picture is scaled to fit your screen.
- Your choice is saved on your computer (`resolution.cfg` next to
  `display.cfg`), and the game opens at that size next time.

**Changed**
- Even at the default 1280 x 720 the game now renders at full window
  resolution (it used to render at 640 x 360 and double it), so movement and
  shapes are smoother than in 0.9.0.

**Note:** 1280 x 720 and 1920 x 1080 are exact multiples of the pixel-art
grid. At 1600 x 900 a few font and sprite pixels are slightly uneven in size.
Clients and servers from 0.9.0 and 0.9.1 work together.

---

## 0.9.0 – Friends, parties & guilds
*1 November 2026*

**Added: social systems** (all kept on the server)
- **Friends list** (`U`): send requests by name (the other player gets a
  popup), accept or decline, see who's online, their level, class and map,
  and get a notice when a friend logs in. Up to 50 friends.
- **Block / ignore list**: blocked players' chat, whispers and invitations
  never reach you, and blocking ends any friendship.
- **Parties** of up to 6: invite, accept, leave, promote a new leader,
  remove members, party chat. The party list shows each member's level,
  class, map and HP. Members on the same map share EXP from every kill.
- **Guilds** (`G`): found one for 5,000 gold; invite players and friends;
  Leader / Officer / Member ranks (promote, demote, hand over leadership,
  remove members, disband); guild chat; an editable guild notice.
  - **Daily guild quest**: a rotating goal the whole guild works on together
    (defeat 120 monsters, 60 on a particular map, 2 quest bosses...).
    Everyone can claim a reward when it's done.
  - **Daily guild chest**: gold and potions for every member, once a day.
  - **Guild levels and buffs**: guild EXP from members' kills, chests and
    quests unlocks five guild-wide buffs (more EXP, attack, Max HP and
    defence, move speed and crit).
  - Guild names show under members' names, WindSlayer style.
- **Right-click a player** for a menu: Whisper, View profile, Invite to
  party, Trade, Invite to guild, Add / Remove friend, Block (plus party and
  guild management for leaders and officers).
- **Player profiles**: level, class, EXP to next level (%), guild,
  achievement score, time played and all 11 equipped items with their stats.
- **Trading** between players: add items and gold to the trade window,
  lock in, then both confirm. Changing an offer unlocks both sides; bound
  items can't be traded; the game checks your bag has room first.
- **Chat tabs**: All, Party, Guild, Whisper and System. System shows EXP
  gained, items and gold looted, quests, achievements and server notices.
  Commands: `/w Name message`, `/r` (reply), `/p`, `/g`, `/a`.
- **Achievements** (`H`): 33 of them, each worth score points and Gale Marks.
- **Exclusive cosmetics**, bought only with Gale Marks: Flower Crown, Cat
  Ears, Starry Halo, Crown of Gales, Angel Wings, Bat Wings and Star Mantle.
  They show over your gear.
- **Daily attendance reward**: a 7-day cycle of gold, potions, scrolls and
  Gale Marks, using the server's date (changing your PC clock won't help).
  A banner reminds you when today's reward is waiting.

**Added: equipment**
- 11 equipment slots: Weapon, Helmet, Torso, Legs, Boots, Necklace, 2 Rings,
  2 Earrings and a Back item.
- 21 new pieces of gear, including helmets (cap, sage hat, iron sallet, hood,
  circlet...), leg armour, rings, earrings, necklaces and back items
  (cloak, pack, cape, feather wings). Helmets, legs and back items show on
  your character.
- Vendors, monster drops and quest rewards now cover the new slots:
  Quartermaster Hesper sells a Lv 8 piece for every slot, and the tutorial
  quests hand out a novice bandana, trousers, earrings and a ring.
- Old characters keep their gear: armour moves to Torso, and old accessories
  move to the Necklace, Ring or Earring slot that fits them.

**Changed: characters**
- Character sprites restyled for more charm, closer to the reference sheets:
  heads and hair about a third bigger, big anime eyes with highlights and
  new expressions, chunkier arms, legs and torso, bigger fists and shoes, and
  a ready "guard" idle stance that breathes.

**Changed: gameplay**
- The whole game runs about 12% slower (players, monsters, projectiles,
  attacks). Ability cooldowns and buffs still count real seconds.
- Jumps are a little lower but hang in the air about 20% longer, for more
  air-combo time. Upward attack launches keep their height.
- Dodge (A/D + L) now keeps you invincible for its whole length.
- Projectiles have maximum ranges (about a screen for long bows and bolts,
  less for thrown knives and orbs; monster shots reach about two-thirds of a
  screen) instead of flying until they hit a wall.
- At most 4 flying monsters per map.
- Flying monsters' shots still hurt but no longer knock you back or stagger you.
- Bosses: talk to a boss's quest NPC to summon it into its arena for 100 gold
  (any time after taking the quest, so you can fight it again).

**Fixed**
- The Thunderhorn didn't appear when you took Kael's quest on the summit.
  Now any boss quest calls its boss straight away. The request also names
  the map, so the server never looks for the boss on the map you just left.
- Other players' attacks, abilities and projectiles were invisible. You
  now see their swings, arrows, bolts, knives, orbs and stars, and buff and
  heal effects.
- Melee abilities had no visual effect. Every melee swing and ability now
  draws a sweep in its ability colour, multi-hit spins draw a whirlwind, and
  all-round bursts draw a ring.
- Some abilities did no damage: melee abilities used by Windrunners and
  Aethermancers (e.g. Power Strike) borrowed a ranged attack's empty hitbox.
  The Aethermancer's Lv 12 Cyclone now shows a whirlwind.

**Tests**
- 112 in total, including a new end-to-end server test (three players:
  friends, whispers, blocking, party EXP sharing, guild founding, invites
  and chest, trading, profiles) and tests for guild quests, attendance,
  achievements, cosmetics, trades, the guild buff, projectile ranges, flyer
  caps, dodge invincibility, boss summoning and the new save format.

**Note:** the protocol changed, so the host and every friend need 0.9.0.
Existing characters and accounts carry over.

---

## 0.8.3 – Staying connected through playit.gg
*1 November 2026*

**Fixed**
- Players were disconnected after about 20 seconds on the login, character
  select or character creation screens. The game only sent its "still here"
  signal during play, so the server took a quiet player for a dropped one.
  The connection now keeps itself alive in the background every 4 seconds on
  every screen, including when the window stalls while being dragged or
  loading.
- The server now waits 45 seconds (was 20) before treating a silent player
  as gone, which gives internet hiccups more slack.

**Changed**
- Hosting now uses a playit.gg tunnel instead of Tailscale. The server's
  start-up banner, the login screen's Server address hint, and the README's
  hosting and troubleshooting sections explain the playit.gg setup.

**Tests**
- New test: a client sits idle on the menus past the old limit and is still
  connected (90 tests in total).

**Note:** the host and every friend need 0.8.3. The server is compatible with
0.8.2 clients, but those clients still drop on the menus.

---

## 0.8.2 – "localhost" fix
*1 November 2026*

- **Fixed: "No server answered at localhost:7777" on Windows while the server
  was running.**
  - Windows tries "localhost" as the IPv6 address `::1` first, but the
    server only listened on IPv4, and the game only tried the first address.
  - Now the game tries every address a name points to (IPv4 first), and the
    server listens on IPv6 as well as IPv4.
- Before this fix, typing `127.0.0.1` instead of `localhost` was the
  workaround.
- Gameplay and the network protocol are unchanged.
- New test: connecting with `localhost` and with the IPv6 loopback address.
- **Added afterwards: `allow-firewall.bat`** (no change to the game):
  - Run it on the host PC to let friends through Windows Firewall. It opens
    TCP port 7777 on every network type, because Windows often treats
    Tailscale as a *public* network.
  - `build-windows.bat` now copies it into the `GaleBound_Windows` folder.
  - The README has a new *If a friend can't connect* checklist.
- **`allow-firewall.bat` updated:**
  - It now also removes the **block** rules Windows creates for the server
    when only "Private networks" was allowed. Block rules beat allow rules,
    so they kept the port closed on networks Windows treats as public.
  - It ends with a short report: network type, Galebound firewall rules,
    the PC's addresses, and whether the server is listening.

---

## 0.8.1 – Windows .exe
*1 November 2026*

- New **`build-windows.bat`**: double-click it to build the game and the
  server into a ready-to-share **`GaleBound_Windows`** folder containing:
  - `Galebound.exe` (the game)
  - `GaleboundServer.exe` (the server)
  - `Start Server.bat`
  - the README and these patch notes
- `Galebound.exe` runs on its own. It needs no Rust and no extra runtimes
  (the C runtime is built in), so friends only need the .exe and Tailscale.
- The game now opens **without a black console window** behind it. The
  server keeps its window, since that's where you type commands.
- Gameplay and the network protocol are unchanged, so 0.8.0 and 0.8.1
  players can play together.

---

## 0.8.0 – Multiplayer
*31 October 2026*

### Host your own server
- New **dedicated server** program (`galebound-server`) for up to **16
  players** (change it with `--max-players`).
  - Start it with `start-server.bat`, or `cargo run --release -p
    galebound-server`.
  - It prints the address to give friends, and remembers everything between
    restarts.
- **Built for Tailscale:** friends connect to your PC's Tailscale address, so
  you need no port forwarding and nothing is exposed to the internet. Step-by-
  step setup is in the README under *Hosting for friends*.
- **Server console commands:** `list` (who's online and where), `say
  <message>` (message everyone) and `stop` (shut down).
- **Server options:** `--port` (default 7777), `--max-players`, `--data`
  (where accounts are saved) and `--motd` (a welcome message shown when
  players join).
- If the server is full, newcomers are told so ("16 / 16 players") and can
  try again later.
- Client and server check they're the same version, and say so clearly if
  not.

### Accounts live on the server
- The login screen has a **Server address** box: `localhost` for your own PC,
  or a friend's Tailscale address. It remembers the last one you used.
- Accounts, characters, progress and settings are stored **on the server**.
  Passwords are salted and hashed there and never sent back to players.
- **Remember me** now works per server: the server gives your computer a
  token, never your password.
- Logging into an account from a second computer signs the first one out.
- **Character names are unique across the whole server.**
- New characters are always created fresh on the server.
- As agreed, everyone starts fresh: characters from single-player saves stay
  on your PC but aren't used online.

### Shared world
- **See each other:** other players on your map appear with their own look,
  gear, animations, name and level, HP bar and pet. They also show on your
  minimap as blue dots.
- **Shared monsters:** the server runs every map's monsters (movement,
  attacks, deaths and respawns), so everyone fights the same ones. A monster
  goes after the nearest player who's still standing.
- **Shared kills:** everyone who hits a monster gets EXP and quest credit when
  it dies. EXP is split by damage dealt, and everyone who helped gets at least
  20% of it.
- **Quest bosses** (the Bramblehorn and the Thunderhorn) appear when someone
  on the map has the quest. Everyone there can fight them, and everyone who
  hits them gets the kill.
- **Shared loot:** gold and items fall for everyone and go to whoever picks
  them up first, you or your pet. Drop an item from your bag to hand it to a
  friend (bound items still can't be dropped).
- **Revive your friends:** walk up to a friend's tombstone and press Talk
  (E / V / Space). They get up with 30% HP. The EXP they lost stays lost;
  only a Revive Scroll gives it back.
- **Chat:** press **Enter** to talk to everyone on the server, then Enter to
  send or Esc to cancel. Joins, leaves and server messages show in yellow, and
  chat fades after a few seconds.

### How it works
- One TCP connection per player carrying short text messages. The server and
  the protocol use only the Rust standard library, so there's nothing extra
  to download.
- **The server decides:** accounts and saves, monsters, loot, who gets each
  drop, chat and revives. It checks every hit for range and damage, and every
  pick-up for distance.
- **Your game decides:** your own movement and hit detection, so combat
  feels instant even with some lag. This is how classic side-scrolling MMOs
  work.
- Your progress is sent to the server every 30 seconds, after loot and
  quests (at most every 3 seconds), and when you leave.

### Changes to controls
- **Enter is now Chat** in every layout. In the Arrow Keys and Classic MMO
  layouts, Talk is now only **V** and **Space** (they used to include Enter).
- Respawn is now a button click only (Enter used to work).

### Tests
- 89 automated tests (up from 79). The new tests cover:
  - every network message
  - online monsters, kills, loot and revives in the game
  - three end-to-end tests that start a real server on a real socket and
    connect real clients. These check sign-in, unique names, shared
    monsters, EXP splits, loot races, item drops, chat, revives, quest
    bosses, saving, remember-me tokens, signing in elsewhere, a full server
    and version checks.
- The game was also tested with two game windows connected to one server: the
  players saw each other, chatted, and one revived the other.

---

## 0.7.0 – Pets
*31 October 2026*

### Pet Shops
- Every main town now has a **Pet Shop**: Pip in Breezehollow (beside the
  windmill), and a pet keeper between the armourer and the inn in Ironhold,
  Shadowmere, Tempest Monastery, Leafwhisper and Starfall Spire. Each keeper
  has a small pen with a fence and a haystack.
- **Pets cost 10,000 gold**. **Pet Food costs 100 gold**.
- Prices of 1,000 gold or more now show thousands separators in shops
  (10,000g).

### Adopting and summoning
- Buy a pet, then **use it from your bag** to adopt it. If no pet is out, it
  comes out with you straight away.
- **Pets window (`O`, or `Esc` → Pets)** lists your pets and shows the chosen
  pet's level, EXP, hunger, status and passive skills. It has Summon / Send
  home and Feed buttons.
- You can own up to **6 pets**, with one out at a time. Summoning a pet sends
  the other one home.

### Three pets to choose from
| Pet | Style | Lv 1 | Lv 5 | Lv 10 | Lv 15 | Lv 20 |
|---|---|---|---|---|---|---|
| **Breeze Fox** | loot and gold | Keen Nose: +120 loot range | Gold Sense: +10% gold | Fleet Paws: +5% move speed | Lucky Tail: +5% crit chance | Treasure Hunter: +15% gold |
| **Puffling** (cloud lamb) | defence and healing | Woolly Guard: +8% P/M DEF | Cosy Fleece: heals 0.5% max HP per second | Fluffy Bulk: +60 HP | Cloud Cushion: +12% P/M DEF | Silver Lining: +120 HP |
| **Sparkwing** (storm bird, flies) | attack and Mana | Static Charge: +3% crit chance | Battle Song: +5% attack | Mana Spark: 1% max Mana per second | Storm Call: +20% crit damage | Thunderheart: +8% attack |

- Passive skills apply while the pet is out and fed. They work like gear
  bonuses and show up in your Character window.
- A toast tells you when your pet learns a new passive.

### Automatic looting
- Your pet **picks up loot on the ground for you**: anything within its range
  of you (260 units, plus the Breeze Fox's Keen Nose). It runs to each drop and
  the loot goes into your bag.
- Gold the pet picks up also gets the Gold Sense bonus. So does gold you pick
  up yourself with `F`.
- If your bag is full, the pet says "Bag full!" and tries again a few seconds
  later. Anything outside its range is left for you.

### Levels, Pet Food and hunger
- Pets go from **level 1 to 20**, and the only way to level them is to feed
  them **Pet Food**: +50 pet EXP and +30 hunger each. Levelling 1→20 takes
  about 130 Pet Food.
- Feed your pet from the Pets window, by clicking Pet Food in your bag, or
  from the hotbar.
- **Hunger** drains while the pet is out (full to empty in 30 minutes) and
  stops while it's at home.
  - Below 20, you're warned the pet is getting hungry.
  - At 0 the pet is **starving**: it greys out, stops looting, plods slowly
    behind you with a "Hungry!" bubble, and its passives switch off until you
    feed it.

### HUD and world
- A **pet panel** under your status bars shows the pet out with you, its
  level and its hunger bar.
- Pets have pixel-art sprites with walking and wing-beat animation, a name
  tag and a shadow. The Breeze Fox and Puffling trot along the ground; the
  Sparkwing flies at your shoulder.
- The Pets window and Pet Shop items have their own icons. The world map lists
  pet shops in each town's services.

### Other changes
- New key in every layout: **`O` Pets**. The `Esc` menu has a Pets entry.
- Saves store your pets (species, name, level, EXP and hunger) and which one
  is out. Older saves load as before.
- 79 automated tests (up from 70). The new tests cover:
  - a pet shop in every main town and the shop prices
  - buying, adopting and summoning pets
  - the pet looting within range and ignoring loot outside it
  - hunger draining and starving switching passives and looting off
  - feeding, levelling and passive unlocks (including healing)
  - sending pets home and swapping between them
  - Gold Sense
  - pets in the save file
  - pet sprites

---

## 0.6.0 – Loot, Vendors & Second Chances
*31 October 2026*

### Loot on the ground
- Monsters no longer put loot straight into your bag. **Gold and items now
  spill onto the ground** with a little bounce and a coloured glow, so you can
  see what dropped.
- **Press `F` to pick up** the nearest drop. **Hold `F`** to keep picking up
  everything in reach. The drop you'd pick up next shows its name and key.
- Picked-up loot flies to you. Gold drops as coin piles, and bigger amounts
  make bigger piles.
- Loot stays on the ground for **2 minutes**, blinks for the last 10 seconds,
  then disappears.
- If your bag is full, the item stays on the ground. If only part of a stack
  fits, you take what fits and the rest stays.
- **Drop items yourself**: drag an item out of the bag to drop the whole
  stack, or Shift-drag to drop one.
- **Pet-ready**: pets will use the same pick-up code (`Sim::pet_collect`), so
  loot a pet collects goes into your bag as if you'd picked it up.

### Tutorial vendor: Quartermaster Hesper
- New NPC **Hesper** with a supply wagon, right next to the training dummies
  in Dawnwind Glade.
- Sells **Trainee's Red Potion** (HP) and **Trainee's Blue Potion** (Mana).
  Your **first 10 are 40% off** (9g and 11g instead of 15g and 18g). The shop
  shows how many discounted potions you have left and the original price
  struck through.
- Trainee potions are **bound**: they can't be sold, traded or dropped. The
  Potion key drinks them like normal Red Potions.
- Sells **Level 8 gear**: Ironwood Blade, Ironbound Cudgel, Padded Gambeson
  and Trailblazer Boots. Revive Scrolls too.
- **Buys monster loot**: right-click items in your bag to sell, the same as at
  any shop.

### Tutorial quest rewards
- Tutorial quest NPCs now hand out **level 1 Novice gear**:

  | Quest | NPC | Reward |
  |---|---|---|
  | First Breeze | Elder Wynn (given by Tamsin) | Novice's Wind Charm (+1 DEX, +1 LUK) |
  | Gust Dodger | Tamsin | Novice's Boots |
  | Sparring Basics | Sergeant Brask | Novice's Practice Sword |
  | Mossling Trouble | Ranger Pell | Novice's Tunic |
  | The Bramblehorn | Warden Ilsa | Revive Scroll |

- **Quest rewards are shown before you accept.** The quest offer window now
  has a Rewards strip with EXP, gold, potions and item icons, above the
  Accept / Not now buttons.
- Every quest can now give items, not just EXP, gold and potions.

### Class advancement
- Changing class now also gives you a **Skill Reset Coupon** (bound).
  **Click it in your bag** at any time to refund every ability point you've
  spent, then rebuild your stats. It's used up when you click it.

### Defeat, tombstones and revives
- When you're defeated you no longer respawn automatically. You **turn into a
  tombstone** where you fell, and it stays there until:
  - you click **Respawn** (or press Enter), which takes you back to the last
    checkpoint with full HP and Mana,
  - you read a **Revive Scroll**, which gets you up on the spot with half your
    HP and Mana, or
  - **another player revives you**. This is ready in the code
    (`Sim::revive_by_player`) for when multiplayer arrives.
- **EXP penalty:** above level 10 (from level 11), a defeat costs **3% of your
  current EXP**. The defeat panel shows how much you lost. You never drop a
  level.
- **Revive Scrolls give back the lost EXP.** Reviving with Respawn or by
  another player doesn't.
- Revive Scrolls work from the defeat panel, from your bag or from the
  hotbar.
- Fall off the map and your tombstone appears where you last stood.
- Logging out as a tombstone keeps you as one, so quitting doesn't dodge the
  penalty.
- Monsters ignore tombstones.

### Minimap
- A new **minimap** in the top-right corner shows terrain, platforms, ladders
  and ropes, portals (greyed out while locked), NPCs, waystones, other players
  and you (with an arrow showing which way you face).
- NPCs with a new quest show as gold and turn-ins show as blue, so the minimap
  doubles as a quest finder.
- **Adjustable**: the header buttons make it smaller or bigger, switch between
  the area around you and the whole map, or hide it. **`N`** cycles through
  small, medium, large and hidden. Your choice is saved.
- The minimap shrinks to fit flat maps, and the quest tracker moves to sit
  just below it.

### Graphics options
- New **Graphics** entry in the `Esc` menu: **Windowed**, **Windowed
  Fullscreen** or **Fullscreen**. The game remembers your choice on this
  computer and starts in that mode next time.
- The graphics library (miniquad) can only make a borderless window that
  covers the screen; it can't switch the monitor into exclusive fullscreen.
  Fullscreen and Windowed Fullscreen therefore currently look the same. The
  option is kept separate so true exclusive fullscreen can be added later.

### Other changes
- New keys in every layout: **`F` Pick up loot** and **`N` Minimap size**.
  Both appear in Controls & Settings and the on-screen hints.
- Revive Scrolls and Skill Reset Coupons have their own icons and can go on
  the hotbar.
- Item tooltips mark bound items: "Bound: can't be sold, traded or dropped".
- The shop window is wider so long item names no longer overlap the prices,
  and descriptions are shortened to fit (the tooltip shows the full text).
- The `Esc` menu has a Graphics entry, and its rows are slightly tighter so
  everything fits.
- The login screen shows the version number (v0.6.0).
- Saves are now **version 4** and include display mode, minimap settings,
  trainee discounts used and tombstone state. Older saves load as before.

### Tests
- 70 automated tests (up from 59). New tests cover:
  - ground loot: dropping, picking up, bag full, despawning and pets
  - the vendor's discounts, bound items and selling loot
  - quest item rewards
  - the Skill Reset Coupon
  - the EXP penalty, Revive Scrolls and tombstones after logging out
  - the minimap buttons

---

## 0.5.0 – Roads, Hunting Grounds & the World Map
*31 October 2026*

- **Novice look**: new characters start in their own Adventurer's Garb (linen
  shirt, rope belt and satchel) with a Gnarled Stick. Garrick sells a Wooden
  Sword and Wooden Club. Take the garb off to show the outfit you designed.
- The weapon in your character's hand matches what you have equipped,
  including on character select.
- **Climbing**: ladders, ropes and vines. Up or Down to grab, hold to climb,
  Jump to let go. Your weapon is put away while climbing.
- **Roads and hunting grounds**: 10 new areas with 15 new monsters. Each class
  town has a road from Wayfarer's Crossroads (Lv 10–13) and a hunting ground
  past its east gate (Lv 16–24), built in layers with tougher monsters on the
  higher shelves.
- **Loot**: monsters drop sellable materials, potions and, rarely, gear.
- **World map (`M`)**: every area and the routes between them, where you are,
  attuned waystones, and each area's recommended level, monsters and possible
  loot.
- **Waystones** in Breezehollow and every class town. Visiting a town attunes
  its waystone, and any waystone can take you there for 25 gold.
- **Esc menu** is now a slim panel that slides in from the right. The game no
  longer pauses while it's open.
- Doors and portals always put you on the ground, never on a rooftop.
- The Controls & Settings screen uses three columns.

## 0.4.0 – Classes, Stats, Items & Class Towns
*31 October 2026*

- **Everyone starts as a Novice** and changes class at **level 10**. Take the
  North Road to Wayfarer's Crossroads, pick one of five class towns and talk
  to its instructor. Changing class refunds your ability points and gives you
  the class weapon and abilities.
- **Stats**: 5 ability points per level for Strength, Dexterity, Intelligence
  and Luck, with an Auto button. These feed HP, Mana, Physical and Magic
  Attack, Physical and Magical DEF, Critical Chance and Critical Damage.
- **Abilities and hotbar**: 8 slots on keys 1–8. The Novice has 3 abilities
  every class keeps, and each class learns 4 more at levels 10, 12, 15 and 20.
- **Items**: a 24-slot inventory, four equipment slots, and class- and
  level-restricted weapons and armour. Armour and boots change how your
  character looks.
- **Five class towns**: Ironhold, Shadowmere, Tempest Monastery, Leafwhisper
  and Starfall Spire. Each has an innkeeper, a class hall and three shops you
  can walk into (general goods, weapons, armour).
- Old saves keep their class, get their points auto-spent and receive the
  class weapon.

## 0.3.0 – Rebuilt Characters & Three New Zones
*31 October 2026*

- **Characters rebuilt** on a proper skeleton, based on your sprite sheets:
  - knees and elbows bend the right way and feet stay planted
  - fists-up guard, 8-frame run, jab, high kick and tucked jump
  - clothes are drawn on the limbs they cover
- Underwear base bodies, a Body Type option in the creator, and "None" for
  tops and bottoms. New options: long locs, short curls, a sport crop top,
  baggy shorts and high-top sneakers.
- **Calmer pacing**: about a third less gravity, about 20% slower running and
  about 15% slower attacks, with monsters slowed to match.
- **Three new zones and 14 quests**:
  - Whistling Fields (Lv 5–8)
  - Thornvale Woods (Lv 9–12, at night)
  - Windcrag Cliffs (Lv 12–16), ending at the Thunderhorn summit boss

## 0.2.0 – Anime Pixel Art
*29 October 2026*

- The whole game is redrawn in **anime pixel art** on a 640×360 canvas,
  scaled up with hard pixel edges.
- Characters have outlines, big anime eyes and hair drawn in strands, plus
  full animation frames: run, idle, jump, fall, dodge, hurt, defeat and 13
  attack motions.
- Pixel-art world: cobblestone cliffs, grass tufts, parallax mountains and
  forest, redrawn houses, windmill, gate and enemies. The Bramblehorn has
  charge, stun and enraged frames.
- A hand-made pixel font for menus, the HUD and damage numbers.

## 0.1.0 – First Playable
*29 October 2026*

- Written in Rust with very light physics and AABB collision.
- **Login screen** with e-mail and password (salted PBKDF2 hashes), and a
  Remember Me option with a warning for shared or public computers.
- **Character creation**: hairstyles, faces, tops, bottoms, shoes and skin
  tones, with 3 character slots.
- **Five original classes** inspired by side-scroller MMO roles (Vanguard,
  Duskblade, Stormfist, Windrunner and Aethermancer), with Brawlhalla-style
  combat: directional light and heavy attacks, dodges, double jumps, air
  recoveries, knockback and hit-stop.
- **Tutorial**: Dawnwind Glade with quest NPCs and the Bramblehorn mini-boss,
  leading to the first town, Breezehollow.
- Three control layouts: WASD, Arrow Keys and Classic MMO.
