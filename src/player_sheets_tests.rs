//! Player sprite sheets: the exporter, the preview pictures and the checks.
//!
//! - `export_player_sheets` (run by export-spine.bat / export-spine.sh)
//!   draws every sheet, its JSON, single-animation strips and the previews.
//! - The other tests run with `cargo test` and check the PNG and JSON files
//!   in assets/player_sheets: size, frame count, empty cells, spacing,
//!   background pixels, clipped hair/limbs/clothes, anchors and metadata.

use super::*;
use crate::pixel::Px;

const ASSETS: &str = "assets/player_sheets";

fn sheet_path(root: &str, body: usize, o: &Outfit, file: &str) -> String {
    format!("{}/{}/{}/{}", root, BODIES[body], o.key, file)
}

fn save(path: &str, c: &Canvas) {
    if let Some(dir) = std::path::Path::new(path).parent() {
        std::fs::create_dir_all(dir).unwrap();
    }
    // Compressed PNG through the image library macroquad already uses
    // (export_png flips the picture upside down, so hand it flipped).
    let row = (c.w * 4) as usize;
    let raw = c.bytes();
    let mut flipped = Vec::with_capacity(raw.len());
    for y in (0..c.h as usize).rev() {
        flipped.extend_from_slice(&raw[y * row..(y + 1) * row]);
    }
    macroquad::texture::Image { width: c.w as u16, height: c.h as u16, bytes: flipped }.export_png(path);
}

/// Everything a sheet's pixels must satisfy. Returns a list of problems.
fn check_sheet(sheet: &Canvas, o: &Outfit, what: &str) -> Vec<String> {
    let mut bad = Vec::new();
    if sheet.w != SHEET_W || sheet.h != SHEET_H {
        bad.push(format!("{}: sheet is {}x{}, expected {}x{}", what, sheet.w, sheet.h, SHEET_W, SHEET_H));
        return bad;
    }
    for row in ROW_ORDER {
        for col in 0..COLS {
            let cell = cut(sheet, row, col);
            let at = format!("{} {} frame {}", what, row.name(), col);
            let solid = |x: i32, y: i32| cell.get(x, y)[3] == 255;
            let count = cell.px.iter().filter(|p| p[3] > 0).count();
            // missing frame
            if count < 300 {
                bad.push(format!("{}: empty or nearly empty ({} pixels)", at, count));
                continue;
            }
            // a background painted in (should be transparent)
            if count > (CELL * CELL) as usize / 2 {
                bad.push(format!("{}: {} of {} pixels are filled - is the background opaque?", at, count, CELL * CELL));
            }
            for (x, y) in [(0, 0), (CELL - 1, 0), (0, CELL - 1), (CELL - 1, CELL - 1)] {
                if cell.get(x, y)[3] != 0 {
                    bad.push(format!("{}: corner ({}, {}) is not transparent", at, x, y));
                }
            }
            // hair, limbs or clothes cut off by the cell edge (or spilling
            // into the next cell): nothing solid on the cell's border. Faint
            // swoosh trails (semi-transparent) may reach it.
            for i in 0..CELL {
                for (x, y) in [(i, 0), (i, CELL - 1), (0, i), (CELL - 1, i)] {
                    if solid(x, y) {
                        bad.push(format!("{}: solid pixel on the cell edge at ({}, {}) - something is clipped", at, x, y));
                    }
                }
            }
            // anchor: the body is centred on the feet column...
            let mut xs: Vec<i32> = Vec::new();
            for y in FEET_Y - 40..FEET_Y - 10 {
                for x in 0..CELL {
                    if solid(x, y) {
                        xs.push(x);
                    }
                }
            }
            xs.sort();
            let mid = xs.get(xs.len() / 2).copied().unwrap_or(-99);
            if (mid - FEET_X).abs() > 10 {
                bad.push(format!("{}: body centred at x {}, expected about {}", at, mid, FEET_X));
            }
            // ...and grounded frames stand on the ground line
            if row.grounded() {
                let lowest = (0..CELL).rev().find(|&y| (FEET_X - 14..FEET_X + 14).any(|x| solid(x, y))).unwrap_or(-1);
                // some attacks are a leap or a hop, with a wind-up that may drag a blade
                let (hop, dig) = if matches!(row, Row::Light | Row::Heavy) { (14, 4) } else { (3, 2) };
                if !(FEET_Y - hop..=FEET_Y + dig).contains(&lowest) {
                    bad.push(format!("{}: lowest foot pixel at y {}, expected the ground at {}", at, lowest, FEET_Y));
                }
            } else {
                let lowest = (0..CELL).rev().find(|&y| (0..CELL).any(|x| solid(x, y))).unwrap_or(-1);
                // (a hanging sword tip may dip a little under the feet)
                if lowest > FEET_Y + 6 {
                    bad.push(format!("{}: airborne frame reaches y {}, below the ground at {}", at, lowest, FEET_Y));
                }
            }
        }
    }
    let _ = o;
    bad
}

/// Every embedded sheet is a valid, well-formed 4x5 grid of 96x96 frames.
#[test]
fn sheets_on_disk_are_well_formed() {
    let mut bad = Vec::new();
    for (body, _) in BODIES.iter().enumerate() {
        for (oi, o) in OUTFITS.iter().enumerate() {
            let what = sheet_path(ASSETS, body, o, "character.png");
            match decode_sheet(EMBEDDED[body * OUTFITS.len() + oi]) {
                Some(sheet) => bad.extend(check_sheet(&sheet, o, &what)),
                None => bad.push(format!("{}: missing, not a PNG, or not {}x{}", what, SHEET_W, SHEET_H)),
            }
        }
    }
    assert!(bad.is_empty(), "sprite sheet problems (run export-spine.bat to rebuild them):\n{}", bad.join("\n"));
}

/// The JSON beside each sheet says exactly what the layout in
/// player_sheets.rs says (filename, cell size, grid, frames, coordinates,
/// timing, loops, pivot, class and weapon).
#[test]
fn sheet_metadata_matches_the_layout() {
    let mut bad = Vec::new();
    for (body, _) in BODIES.iter().enumerate() {
        for o in OUTFITS.iter() {
            let path = sheet_path(ASSETS, body, o, "character.json");
            match std::fs::read_to_string(&path) {
                Ok(s) if s.replace("\r\n", "\n") == metadata_json(body as u8, o) => {}
                Ok(_) => bad.push(format!("{} is out of date", path)),
                Err(_) => bad.push(format!("{} is missing", path)),
            }
        }
    }
    assert!(bad.is_empty(), "run export-spine.bat to rebuild:\n{}", bad.join("\n"));
}

/// The layout itself: 4 frames per row, cells evenly spaced, no overlaps.
#[test]
fn layout_is_a_fixed_grid() {
    assert_eq!((SHEET_W, SHEET_H), (384, 480));
    let o = &OUTFITS[0];
    let mut seen = std::collections::HashSet::new();
    for row in ROW_ORDER {
        for col in 0..COLS {
            assert!(seen.insert((col * CELL, row.index() * CELL)));
            let (anim, f) = cell_anim(o, row, col);
            assert!(f < anim.frames(), "{:?} frame {} doesn't exist", anim, f);
        }
        assert_eq!(frame_durations(o, row).len(), COLS as usize);
    }
    // attack rows keep the wind-up / hit / follow-through / recovery order
    for o in OUTFITS.iter() {
        for row in [Row::Light, Row::Heavy] {
            for col in 0..COLS {
                assert_eq!(cell_anim(o, row, col).1, col as u8 * 2 + 1);
            }
        }
    }
}

/// The game finds a sheet frame for each preset look in every sheet
/// animation, and none for other looks or weapons.
#[test]
fn the_game_uses_sheets_only_for_their_presets() {
    for (body, _) in BODIES.iter().enumerate() {
        for (oi, o) in OUTFITS.iter().enumerate() {
            let l = look(body as u8, o);
            assert_eq!(sheet_index(&l, Some(weapon(o))), Some(body * OUTFITS.len() + oi));
            for row in ROW_ORDER {
                for col in 0..COLS {
                    let (anim, f) = cell_anim(o, row, col);
                    assert_eq!(cell_of(o, anim, f), Some((row, col)));
                    let got = frame(&l, Some(weapon(o)), anim, f).expect("sheet frame");
                    assert_eq!((got.w, got.h), (CELL, CELL));
                }
            }
            // not in a sheet: the renderer draws these
            assert!(frame(&l, Some(weapon(o)), Anim::Run, 0).is_none());
            assert!(frame(&l, Some(weapon(o)), Anim::Battle, 0).is_none());
            assert!(frame(&l, Some(Weapon::Katana), Anim::Idle, 0).is_none());
            let mut other = l;
            other.hair_color = 0;
            assert!(frame(&other, Some(weapon(o)), Anim::Idle, 0).is_none());
        }
    }
}

/// The sheets match what the renderer draws today. Run by the exporter's
/// script after exporting; skip it if you have painted over a sheet by hand.
#[test]
#[ignore]
fn sheets_match_the_renderer() {
    let mut bad = Vec::new();
    for (body, _) in BODIES.iter().enumerate() {
        for (oi, o) in OUTFITS.iter().enumerate() {
            let disk = decode_sheet(EMBEDDED[body * OUTFITS.len() + oi]);
            if disk.map(|d| d.px) != Some(render_sheet(body as u8, o).px) {
                bad.push(sheet_path(ASSETS, body, o, "character.png"));
            }
        }
    }
    assert!(bad.is_empty(), "these sheets differ from the renderer (re-run export-spine, then rebuild the game):\n{}", bad.join("\n"));
}

// =================================================================== exporter

const CHECK_A: Px = [214, 228, 240, 255];
const CHECK_B: Px = [200, 216, 232, 255];
const LABEL: Px = [40, 44, 64, 255];

fn checker(w: i32, h: i32) -> Canvas {
    let mut c = Canvas::new(w, h);
    for y in 0..h {
        for x in 0..w {
            c.px[(y * w + x) as usize] = if (x / 8 + y / 8) % 2 == 0 { CHECK_A } else { CHECK_B };
        }
    }
    c
}

fn text(c: &mut Canvas, s: &str, x: i32, y: i32, col: Px) {
    let f = crate::font::Font::new();
    f.for_each_pixel(s, |px, py| c.set(x + px, y + py, col));
}

fn scaled(c: &Canvas, k: i32) -> Canvas {
    let mut o = Canvas::new(c.w * k, c.h * k);
    for y in 0..o.h {
        for x in 0..o.w {
            o.px[(y * o.w + x) as usize] = c.get(x / k, y / k);
        }
    }
    o
}

/// A sheet on a checkerboard with the cell grid, ground line and labels,
/// at 2x: the quick way to look one over.
fn sheet_preview(sheet: &Canvas, title: &str) -> Canvas {
    let (lw, th) = (78, 14);
    let mut c = checker(lw + SHEET_W, th + SHEET_H);
    for y in 0..c.h {
        for x in 0..lw {
            c.px[(y * c.w + x) as usize] = [236, 238, 246, 255];
        }
    }
    for x in 0..c.w {
        for y in 0..th {
            c.px[(y * c.w + x) as usize] = [236, 238, 246, 255];
        }
    }
    text(&mut c, title, 4, 3, LABEL);
    for row in ROW_ORDER {
        let y0 = th + row.index() * CELL;
        text(&mut c, row.name(), 4, y0 + CELL / 2 - 4, LABEL);
        for x in lw..c.w {
            c.set(x, y0 + FEET_Y, [150, 180, 200, 255]);
        }
    }
    c.draw(sheet, lw, th);
    for row in 0..=ROWS {
        for x in lw..c.w {
            c.set(x, (th + row * CELL).min(c.h - 1), [150, 160, 180, 255]);
        }
    }
    for col in 0..=COLS {
        for y in th..c.h {
            c.set((lw + col * CELL).min(c.w - 1), y, [150, 160, 180, 255]);
        }
    }
    scaled(&c, 2)
}

/// Lays labelled cells out on a grid: rows of (label, frames).
fn contact(rows: &[(String, Vec<Canvas>)], k: i32) -> Canvas {
    let lw = 120;
    let cols = rows.iter().map(|r| r.1.len()).max().unwrap_or(1) as i32;
    let mut c = checker(lw + cols * CELL, rows.len() as i32 * CELL);
    for (r, (label, cells)) in rows.iter().enumerate() {
        let y0 = r as i32 * CELL;
        for y in y0..y0 + CELL {
            for x in 0..lw {
                c.px[(y * c.w + x) as usize] = [236, 238, 246, 255];
            }
        }
        for (i, line) in label.split('\n').enumerate() {
            text(&mut c, line, 4, y0 + CELL / 2 - 10 + i as i32 * 11, LABEL);
        }
        for x in lw..c.w {
            c.set(x, y0 + FEET_Y, [150, 180, 200, 255]);
            c.set(x, y0 + CELL - 1, [150, 160, 180, 255]);
        }
        for (i, cell) in cells.iter().enumerate() {
            c.draw(cell, lw + i as i32 * CELL, y0);
        }
    }
    scaled(&c, k)
}

/// Writes every sheet, its JSON and previews. Run with export-spine.bat,
/// or: cargo test -p galebound --release export_player_sheets -- --ignored
///
/// GB_SHEETS_OUT changes where the game's sheets go (default
/// assets/player_sheets, which the game builds in). A copy also goes into
/// the Spine export folder (GB_SPINE_OUT, default "spine") under
/// player_sheets, next to the other exports.
#[test]
#[ignore]
fn export_player_sheets() {
    let root = std::env::var("GB_SHEETS_OUT").unwrap_or(ASSETS.into());
    let spine = format!("{}/player_sheets", std::env::var("GB_SPINE_OUT").unwrap_or("spine".into()));
    let mut problems = Vec::new();
    let mut sheets: Vec<Vec<Canvas>> = Vec::new();
    for (body, bname) in BODIES.iter().enumerate() {
        let mut per_body = Vec::new();
        for o in OUTFITS.iter() {
            let sheet = render_sheet(body as u8, o);
            problems.extend(check_sheet(&sheet, o, &format!("{}/{}", bname, o.key)));
            let json = metadata_json(body as u8, o);
            let title = format!("{} - {} ({}, {:?})", bname, o.name, o.class.info().name, weapon(o));
            let preview = sheet_preview(&sheet, &title);
            for dir in [&root, &spine] {
                save(&sheet_path(dir, body, o, "character.png"), &sheet);
                std::fs::write(sheet_path(dir, body, o, "character.json"), &json).unwrap();
                save(&sheet_path(dir, body, o, "preview.png"), &preview);
                // each animation on its own as a 4-frame strip
                for row in ROW_ORDER {
                    let mut strip = Canvas::new(SHEET_W, CELL);
                    for col in 0..COLS {
                        strip.draw(&cut(&sheet, row, col), col * CELL, 0);
                    }
                    save(&sheet_path(dir, body, o, &format!("animations/{}.png", row.name())), &strip);
                }
            }
            println!("{}/{}: {}x{}, {} frames", bname, o.key, SHEET_W, SHEET_H, COLS * ROWS);
            per_body.push(sheet);
        }
        sheets.push(per_body);
    }

    // previews
    let mut previews: Vec<(String, Canvas)> = Vec::new();
    // 1-2. one per body type: every outfit, every animation
    for (body, bname) in BODIES.iter().enumerate() {
        let mut rows = Vec::new();
        for (oi, o) in OUTFITS.iter().enumerate() {
            let s = &sheets[body][oi];
            let mut pick = vec![(Row::Idle, 0), (Row::Idle, 3)];
            for r in [Row::Light, Row::Heavy] {
                pick.extend((0..COLS).map(|c| (r, c)));
            }
            pick.push((Row::Block, 1));
            pick.extend((0..COLS).map(|c| (Row::Jump, c)));
            let cells: Vec<Canvas> = pick.iter().map(|&(r, c)| cut(s, r, c)).collect();
            rows.push((format!("{}\n{}", o.name, o.class.info().name), cells));
        }
        previews.push((format!("{}_preview.png", bname), contact(&rows, 2)));
    }
    // 3. each clothing set, both bodies, idle + light hit + heavy hit + block + jump
    for (oi, o) in OUTFITS.iter().enumerate() {
        let mut rows = Vec::new();
        for (body, bname) in BODIES.iter().enumerate() {
            let s = &sheets[body][oi];
            let cells = vec![cut(s, Row::Idle, 0), cut(s, Row::Light, 1), cut(s, Row::Heavy, 0), cut(s, Row::Heavy, 1), cut(s, Row::Block, 1), cut(s, Row::Jump, 1), cut(s, Row::Jump, 3)];
            rows.push((format!("{}\n{}", bname, o.name), cells));
        }
        previews.push((format!("outfit_{}.png", o.key), contact(&rows, 3)));
    }
    // 4. the complete contact sheet: every frame of every sheet
    {
        let mut rows = Vec::new();
        for (body, bname) in BODIES.iter().enumerate() {
            for (oi, o) in OUTFITS.iter().enumerate() {
                let s = &sheets[body][oi];
                let cells: Vec<Canvas> = ROW_ORDER.iter().flat_map(|&r| (0..COLS).map(move |c| (r, c))).map(|(r, c)| cut(s, r, c)).collect();
                rows.push((format!("{}\n{}", bname, o.key), cells));
            }
        }
        previews.push(("contact_sheet.png".into(), contact(&rows, 1)));
    }
    // 5. masculine and feminine side by side, frame by frame
    {
        let mut rows = Vec::new();
        for row in ROW_ORDER {
            for (body, bname) in BODIES.iter().enumerate() {
                let s = &sheets[body][0];
                rows.push((format!("{}\n{}", row.name(), bname), (0..COLS).map(|c| cut(s, row, c)).collect()));
            }
        }
        previews.push(("side_by_side.png".into(), contact(&rows, 2)));
    }
    for (name, img) in &previews {
        for dir in [&root, &spine] {
            save(&format!("{}/previews/{}", dir, name), img);
        }
        println!("previews/{}", name);
    }
    std::fs::write(format!("{}/README.txt", spine), README).unwrap();
    std::fs::write(format!("{}/README.txt", root), README).unwrap();
    assert!(problems.is_empty(), "exported, but these frames have problems:\n{}", problems.join("\n"));
    println!("wrote {} and {}", root, spine);
}

const README: &str = "Galebound player sprite sheets
==============================

One folder per body type (masculine, feminine) and outfit (training,
adventurer, fighter, mage). In each:

  character.png   the master sheet: 4 columns x 5 rows of 96x96 frames
                  (384x480), transparent background
  character.json  frame coordinates, timing, loops, pivot, class/weapon
  preview.png     the sheet at 2x with its grid, labels and ground line
  animations/     each row on its own as a 4-frame strip

Rows: 0 idle, 1 light attack, 2 heavy attack, 3 block, 4 jump
(take-off, rising, falling, landing). Attack frames are always
wind-up, hit, follow-through, recovery.

Every frame has the character's feet at (48, 88) in its cell and faces
right; the game mirrors it to face left.

previews/ holds a preview per body type, one per outfit, the full
contact sheet and masculine/feminine side by side.

These files are made by export-spine.bat (export-spine.sh on Linux).
The copy in assets/player_sheets is built into the game; you can paint
over a character.png there (keep it 384x480) and rebuild the game.
See CHARACTERS.md for adding outfits and animations.
";
