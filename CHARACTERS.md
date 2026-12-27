# Editing characters and animations

This guide is for changing how characters stand, run and fight. You don't
need to know much Rust: a pose is a list of angles, and you change numbers.

## Three places poses come from

- **The move book** (`src/moves.rs`) is what makes each class look like
  itself: how it stands, runs, jumps, falls, dodges and double jumps, and
  nearly every attack and ability. **Start here.** An attack is four key
  poses (wind-up, hit, follow-through, settle) and the game draws the
  frames in between. The top of the file explains how to read a key pose.

- **Fighting stances** (`src/stances.rs`) cover the battle stance and the
  ground attacks of each of the 18 weapons. A stance says *where the body
  is* - hips this high, front foot there, weapon hand up there - and the
  game folds the arms and legs until they reach those spots. They came
  from the weapon sprite sheets, so each weapon guards and swings in its
  own way.
- **The animation book** (`src/poses.rs`) covers what everyone shares: talking,
  climbing, getting hurt and guarding, plus a few old attacks. A pose here is a list of angles.

For an attack the move book is used first, then the weapon's stance, then
the animation book. `attack_stances` in `src/charsprite.rs` says which stance each
frame of an attack uses, and `stance_set` says which six stances a weapon
has.

To see every move of every class, run `preview-moves.bat`: it draws film
strips into `moves_preview` (one picture per class) and all the effects into
`effects_preview.png`. To see the stances, run `preview-poses.bat`, or
`cargo test -p galebound stance_preview -- --ignored`, which writes
`stance_preview.png` with every weapon on its own row and
`stance_preview.txt` saying what each square is.

## Where things are

| What you want to change | File |
|---|---|
| A weapon's guard, wind-up or strike | `src/stances.rs` |
| Which stance an attack frame uses | `attack_stances` in `src/charsprite.rs` |
| A class's idle, habit, run, jump, fall, dodge or double jump | its `Body` in `src/moves.rs` |
| An attack or ability | `keys` in `src/moves.rs` |
| Slashes, impacts and shockwaves of a class | `style` in `src/flourish.rs` |
| A class's outfit (hat, cape, armour, coat) | `src/outfits.rs` |
| An outfit's two colours | `CLASS_OUTFITS` in `core/src/appearance.rs` |
| Shading and outlines | `cel` and `colour_line` in `src/charsprite.rs` |
| Eyes | `near` and `far` in `draw_face`, and `EYE_COLORS`, in `src/charsprite.rs` |
| Talking, climbing, getting hurt | `src/poses.rs` |
| How long the battle stance lasts after a fight | `BATTLE_STANCE_SECONDS` at the top of `src/poses.rs` |
| Where an attack hits, how hard, how fast | `core/src/classes.rs` (`attack_def_raw`) |
| Which move each class uses for each attack | `motion_for` in `src/moves.rs` |
| Which move an ability uses | `skill_motion` in `src/moves.rs` |
| How a body, hair, clothes or weapon is drawn | `src/charsprite.rs` (more advanced) |
| Body proportions (head size, leg and arm length) | constants at the top of `src/charsprite.rs` |
| The guard / block animation | `block()` in `src/poses.rs` |
| Player sprite sheets: outfits, rows, timing | `src/player_sheets.rs` |

## Reading a pose

Characters always face **right**. Angles are in degrees on this dial:

```
                180 (straight up)
                   |
   behind  -90 ----+---- 90  in front
                   |
                   0 (straight down)
```

A pose looks like this (the relaxed standing pose):

```rust
pub const STAND: Pose = Pose {
    lean: 2.0,                     // body tilt: + forward, - back
    front_leg: limb(5.0, 6.0),     // limb(where it points, how much the knee bends)
    back_leg: limb(-5.0, 5.0),
    front_arm: limb(4.0, 12.0),    // limb(where it points, how much the elbow bends)
    back_arm: limb(-6.0, 10.0),
    weapon: 10.0,                  // weapon angle compared with the forearm
    ...
};
```

- `limb(swing, bend)`: **swing** is where the whole limb points on the dial;
  **bend** folds the knee or elbow (0 = straight, up to about 160).
- Other poses copy everything they don't mention: `..STAND` at the end means
  "the rest is the same as STAND".
- The front arm and leg are the ones nearer the camera.

### Small examples

- The Vanguard leans back more when idle: in `VANGUARD` in `src/moves.rs`,
  change the first number of `idle: k(-2.0, ...)` to `-8.0`.
- A more aggressive battle stance: in `GUARD`, change `lean: 5.0` to `lean: 10.0`.
- Battle stance lasts longer: set `BATTLE_STANCE_SECONDS` to `8.0`.

## Frames

Each animation has a set number of frames (`Anim::frames` in
`charsprite.rs`): battle, jump, fall and dodge 4; idle, run, double jump and
attacks 8. You only write the four key poses of an attack:

| Key pose | Meaning |
|---|---|
| 0 | wind-up |
| 1 | **the hit** (this is when the hitbox is live) |
| 2 | follow-through |
| 3 | settling back |

The game makes 8 frames out of them (`TWEEN` in `src/moves.rs`), with the hit
on frame 3.

## Lining strikes up with hitboxes

Attacks can have an `aim` (`.aim(x, y)` in the move book): a spot the front
arm and weapon point at,
measured from the character's middle in the same units as the hitboxes in
`core/src/classes.rs` (x forward, y down). For example the jab uses
`aim: Some((40.0, -8.0))`: 40 in front, 8 above the middle. Kicks and
sweeps don't use `aim`; their legs are posed directly.

If you change an attack's hitbox in `classes.rs`, move its `aim` (or the
leg angles) so the weapon still lands inside it.

## Checking your changes

1. **Preview without playing:** double-click `preview-poses.bat`. It first
   checks every melee attack lands inside its hitbox (and tells you which
   one doesn't), then opens `pose_preview.png`:
   - one row per class (Novice, Vanguard, Duskblade, Stormfist, Windrunner,
     Aethermancer);
   - columns: idle, idle breathing, battle, battle breathing, run x2, jump,
     fall, dodge, hurt, climb, then the hit frame of each attack (light
     neutral, light side, light down, air neutral, air side, air down,
     heavy neutral, heavy side, heavy down, air heavy neutral, air heavy
     down);
   - attack cells show the **real hitbox in red**. A good pose puts the
     weapon, fist or foot inside the red box.
2. **In the game:** press **F3** to show hitboxes: your body in green,
   monsters in blue, your attack in red while it can hit (yellow while
   winding up or recovering).
3. If something won't build, copy the red `error` lines and send them to
   Claude.

## Adding a new attack pose

1. Add a name to `enum Motion` in `src/charsprite.rs`.
2. Add it to the **end** of `MOTIONS` in `src/online.rs` (so other players
   see it; the end keeps older games working).
3. Add its 4 key poses in `keys` in `src/moves.rs` (copy a similar one).
4. Use it for a class in `motion_for`, or for an ability in `skill_motion`,
   both in `src/moves.rs`.
5. Run `preview-moves.bat`.

## Class outfits (0.20.0)

`src/outfits.rs` draws one full outfit per class, in layers: `behind` (capes
and packs), `leg`, `chest`, `hem` (coat tails and skirts), `arm`, `head` and
`mask`. Each layer lists the classes one by one, so to change the Gambler's
hat, find `Gambler` in `head`. The top of the file explains the measurements.
Run `preview-moves.bat` to see every outfit in every move, and
`cargo test -p galebound every_outfit` to check nothing is cut off.

## Chibi proportions (0.18.0)

Characters are drawn chibi style: a big head on a small, slim body, with
the head and hair about 45% of the height. The numbers live at the top of
`src/charsprite.rs`:

| Constant | What it does |
|---|---|
| `THIGH`, `SHIN` | leg bone lengths |
| `UPPER`, `FORE` | arm bone lengths |
| `TY` | squashes the torso, its clothes and the shoulders (1.0 = the old height) |
| `HEAD_Y` | how high the head sits above the hips |
| `HEAD_K` | how big the head and hair are drawn (the face grows with it) |
| `HAIR_LEN_K` | keeps long hair from trailing too far on the bigger head |

Fighting stances (`stances.rs`) were measured on a taller body; they shrink
automatically with the legs and arms (`LEG_K`, `ARM_K`), so you don't need
to edit them. After changing a proportion, run `preview-poses.bat` and then
`export-spine.bat`.

## Player sprite sheets

`export-spine.bat` (or `export-spine.sh`) also draws ready-made sprite
sheets of the player characters: two body types (masculine, feminine) times
four outfits (training, adventurer, fighter, mage). They go to
`assets/player_sheets`, which the game builds in, with a copy in
`spine/player_sheets`.

Each folder holds:

- `character.png` - the sheet: 4 columns x 5 rows of 96x96 frames (384x480),
  transparent background.
- `character.json` - every frame's position, how long it shows, the
  animation's speed and whether it loops, the pivot (the feet, at 48, 88),
  and the class and weapon it shows.
- `preview.png` - the sheet at 2x with its grid, labels and ground line.
- `animations/` - each row on its own.

| Row | Animation | Frames |
|---|---|---|
| 0 | idle | breathe, breathe in, breathe in, blink |
| 1 | light attack | wind-up, **hit**, follow-through, recovery |
| 2 | heavy attack | wind-up, **hit**, follow-through, recovery |
| 3 | block | raise guard, hold, hold, hold |
| 4 | jump | take-off, rising, falling, landing |

`assets/player_sheets/previews` has a preview per body type, one per outfit
(both bodies side by side), the full contact sheet of every frame, and
masculine next to feminine frame by frame.

### How the game uses them

`sprites::character` (the one place every character is drawn) first asks
`player_sheets::frame` for the frame. A sheet is used when the character's
look is *exactly* one of the outfit presets and they hold that outfit's
class weapon, for the animations the sheet has (idle, the standing light
and heavy attacks, jump and fall). Everything else - any other look,
running, climbing, other attacks - is drawn by the renderer as before, so
every look the creator can make still works. The **Outfit** button in the
character creator puts a preset on.

The sheets are drawn by the same renderer, so they look identical to it.
The point is that you can paint over a `character.png` in any paint program
(keep it 384x480 and the feet on the line) and the game will use your
version. If you do, skip the "match the renderer" check at the end of
export-spine, and don't re-export over your painting.

The block row is visual only: the game has no block action yet, so nothing
in play shows it. When one is added, give the player a state for it and
return `Anim::Block` from `player_anim` in `src/render.rs`.

### Adding an outfit

1. If it needs new clothes, add their names to the **end** of the lists in
   `core/src/appearance.rs` (never in the middle: saved characters store
   numbers, and inserting would change everyone's clothes). Draw them in
   `src/charsprite.rs`: sleeves in `sleeve()`, trouser legs in `pant()`,
   the body part in `draw_torso()`, shoes in `draw_shoe()`. Clothes are
   drawn on the bones, so they follow every animation by themselves.
2. Add an entry to `OUTFITS` in `src/player_sheets.rs` (folder name, class,
   clothes and dye names).
3. Make an empty file at
   `assets/player_sheets/masculine/<name>/character.png` and the same for
   `feminine`, and add their two lines to `EMBEDDED`.
4. Run `export-spine.bat`. It draws the sheets, then checks them.

### Adding an animation row

Add a name to `Row` and `ROW_ORDER` in `src/player_sheets.rs`, say which
animation each of its cells shows in `cell_anim`, raise `ROWS`, and run
`export-spine.bat`. If the animation is new, add it to `Anim` in
`charsprite.rs` and its poses to `pose_for` in `poses.rs` first.

### The checks

`cargo test` checks every sheet in `assets/player_sheets`:

- it is 384x480 and has all 20 frames (no empty cells);
- the background is transparent (corners clear, not half the cell filled);
- nothing solid touches a cell's edge (hair, limbs, clothes or a weapon cut
  off, or spilling into the next frame);
- the body is centred on the feet column, grounded frames stand on the
  ground line and airborne frames stay above it;
- `character.json` says exactly what `src/player_sheets.rs` says.

`sheets_match_the_renderer` (run by export-spine) also checks that the
sheets match what the renderer draws now.

### Regenerating everything

```
export-spine.bat
```

or by hand:

```
cargo test -p galebound --release export_player_sheets -- --ignored --nocapture
cargo test -p galebound --release player_sheets
cargo build --release
```
