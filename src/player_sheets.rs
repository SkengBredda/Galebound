//! Player sprite sheets (0.18.0): ready-made PNG sheets for the chibi player
//! characters, one per body type and outfit, and the code that draws them
//! in the game.
//!
//! **Layout.** Every sheet is a fixed grid of 96x96 cells, 4 columns by 5
//! rows (384x480). The feet of every grounded frame sit at (48, 88) in its
//! cell, the same spot the drawn characters use, and the character faces
//! right (the game mirrors it to face left). Airborne frames use the same
//! origin, so a jump never jitters sideways.
//!
//! | Row | Animation    | Frames                                  |
//! |-----|--------------|-----------------------------------------|
//! | 0   | idle         | breathe, breathe in, breathe in, blink  |
//! | 1   | light attack | wind-up, hit, follow-through, recovery  |
//! | 2   | heavy attack | wind-up, hit, follow-through, recovery  |
//! | 3   | block        | raise guard, hold, hold, hold           |
//! | 4   | jump         | take-off, rising, falling, landing      |
//!
//! This file is the one place the layout is defined. The exporter writes
//! the sheets and their JSON from it, the game reads frames with it, and
//! the tests check the PNG and JSON files against it.
//!
//! **Where the pictures come from.** The exporter draws every cell with the
//! game's own character renderer (charsprite.rs), so sheets and drawn
//! characters always match. You can also touch a sheet up by hand in any
//! paint program: the game uses whatever is in the PNG, as long as it keeps
//! its 384x480 size.
//!
//! **When the game uses a sheet.** A player is drawn from a sheet when
//! their look is exactly one of the outfit presets below (body, hair,
//! colours and clothes) and they hold that outfit's class weapon, for the
//! animations a sheet has. Everything else - other looks, running, climbing,
//! other attacks - is drawn by the renderer as before, so every look the
//! character creator can make still works.
//!
//! **Adding an outfit:** add an entry to `OUTFITS`, add its two PNG lines to
//! `EMBEDDED`, and run export-spine.bat. See CHARACTERS.md.

// The layout, JSON and sheet-drawing parts are used by the exporter, which
// runs as a test (export-spine.bat), so a normal game build doesn't call them.
#![cfg_attr(not(test), allow(dead_code))]

use crate::charsprite::{self, Anim, FEET_X, FEET_Y, HEIGHT, SIZE};
use crate::moves::motion_for;
use crate::pixel::Canvas;
use galebound_core::appearance::{self as ap, Appearance};
use galebound_core::classes::{attack_def, AttackKind, ClassId, Weapon};

/// Cell size in pixels (the character canvas).
pub const CELL: i32 = SIZE;
pub const COLS: i32 = 4;
pub const ROWS: i32 = 5;
pub const SHEET_W: i32 = CELL * COLS;
pub const SHEET_H: i32 = CELL * ROWS;

/// The rows of every sheet, top to bottom.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    Idle,
    Light,
    Heavy,
    Block,
    Jump,
}

pub const ROW_ORDER: [Row; ROWS as usize] = [Row::Idle, Row::Light, Row::Heavy, Row::Block, Row::Jump];

impl Row {
    pub fn index(self) -> i32 {
        ROW_ORDER.iter().position(|r| *r == self).unwrap() as i32
    }
    /// Name used in the JSON and for the single-animation PNGs.
    pub fn name(self) -> &'static str {
        match self {
            Row::Idle => "idle",
            Row::Light => "light_attack",
            Row::Heavy => "heavy_attack",
            Row::Block => "block",
            Row::Jump => "jump",
        }
    }
    pub fn looping(self) -> bool {
        matches!(self, Row::Idle | Row::Block)
    }
    /// Feet on the ground in every frame (the jump row is in the air).
    pub fn grounded(self) -> bool {
        self != Row::Jump
    }
    /// What in the game picks this row.
    pub fn game_state(self) -> &'static str {
        match self {
            Row::Idle => "standing still, out of combat",
            Row::Light => "light attack (standing, no direction)",
            Row::Heavy => "heavy attack (standing, no direction)",
            Row::Block => "not used in play yet: the game has no block action (visual only)",
            Row::Jump => "in the air: frames 0-1 while rising (0 = fast), 2-3 while falling (3 = fast)",
        }
    }
}

/// One coordinated outfit, drawn for both body types.
pub struct Outfit {
    /// Folder name.
    pub key: &'static str,
    pub name: &'static str,
    /// The class whose weapon and attacks the sheet shows.
    pub class: ClassId,
    /// Clothing and dye option names (core/src/appearance.rs).
    pub top: &'static str,
    pub top_dye: &'static str,
    pub bottom: &'static str,
    pub bottom_dye: &'static str,
    pub shoes: &'static str,
}

pub const OUTFITS: [Outfit; 4] = [
    Outfit { key: "training", name: "Reference / Training", class: ClassId::Novice, top: "Training Tee", top_dye: "Snow", bottom: "Training Shorts", bottom_dye: "Snow", shoes: "Barefoot" },
    Outfit { key: "adventurer", name: "Adventurer", class: ClassId::Vanguard, top: "Adventurer's Garb", top_dye: "Teal", bottom: "Trail Trousers", bottom_dye: "Slate", shoes: "Leather Boots" },
    Outfit { key: "fighter", name: "Fighter", class: ClassId::Stormfist, top: "Fighter's Harness", top_dye: "Crimson", bottom: "Cargo Pants", bottom_dye: "Charcoal", shoes: "Leather Boots" },
    Outfit { key: "mage", name: "Mage", class: ClassId::Aethermancer, top: "Apprentice Robe", top_dye: "Violet", bottom: "Fitted Leggings", bottom_dye: "Charcoal", shoes: "Tall Riding Boots" },
];

/// Body type folder names, by `Appearance::body`.
pub const BODIES: [&str; 2] = ["masculine", "feminine"];

/// The character every sheet shares: hair, hair colour, skin and face.
pub const HAIR: &str = "Layered Side-Sweep";
pub const HAIR_COLOR: &str = "Sakura";
pub const SKIN: &str = "Warm Tan";
pub const FACES: [&str; 2] = ["Cheerful", "Calm"];

fn idx(names: &[&str], name: &str) -> u8 {
    names.iter().position(|n| *n == name).unwrap_or_else(|| panic!("no appearance option called {:?}", name)) as u8
}
fn idx_col(list: &[(&str, [u8; 3])], name: &str) -> u8 {
    list.iter().position(|n| n.0 == name).unwrap_or_else(|| panic!("no colour called {:?}", name)) as u8
}

/// The full look of a sheet.
pub fn look(body: u8, o: &Outfit) -> Appearance {
    Appearance {
        body,
        hair: idx(ap::HAIR_STYLES, HAIR),
        hair_color: idx_col(ap::HAIR_COLORS, HAIR_COLOR),
        face: idx(ap::FACES, FACES[body as usize % 2]),
        top: idx(ap::TOPS, o.top),
        top_dye: idx_col(ap::DYES, o.top_dye),
        bottom: idx(ap::BOTTOMS, o.bottom),
        bottom_dye: idx_col(ap::DYES, o.bottom_dye),
        shoes: idx(ap::SHOES, o.shoes),
        skin: idx_col(ap::SKIN_TONES, SKIN),
        hat: 0,
        back: 0,
    }
}

pub fn weapon(o: &Outfit) -> Weapon {
    o.class.info().weapon
}

/// The attack kind behind an attack row.
pub fn attack_kind(row: Row) -> Option<AttackKind> {
    match row {
        Row::Light => Some(AttackKind::LightNeutral),
        Row::Heavy => Some(AttackKind::HeavyNeutral),
        _ => None,
    }
}

/// What one cell shows: the renderer's animation and frame.
pub fn cell_anim(o: &Outfit, row: Row, col: i32) -> (Anim, u8) {
    let f = col as u8;
    match row {
        Row::Idle => (Anim::Idle, f),
        Row::Light | Row::Heavy => (Anim::Attack(motion_for(o.class, None, attack_kind(row).unwrap())), f * 2 + 1),
        Row::Block => (Anim::Block, f),
        Row::Jump => {
            if f < 2 {
                (Anim::JumpUp, f * 2 + 1)
            } else {
                (Anim::Fall, f * 2 - 3)
            }
        }
    }
}

/// How long each frame is shown, in seconds. Attacks use the real attack
/// timing (core/src/classes.rs): the wind-up lasts the startup, the hit
/// lasts the active time, and the recovery is split over the last two
/// columns. (In play the game also draws the in-between frames; the sheet
/// holds the four key poses.)
pub fn frame_durations(o: &Outfit, row: Row) -> [f32; 4] {
    match attack_kind(row) {
        Some(k) => {
            let d = attack_def(o.class, k);
            [d.startup, d.active, d.recovery * 0.5, d.recovery * 0.5]
        }
        None => {
            let anim = cell_anim(o, row, 0).0;
            [1.0 / anim.fps(); 4]
        }
    }
}

/// The order frames play in when looping (idle blinks only now and then).
pub fn play_order(row: Row) -> Vec<u8> {
    match row {
        Row::Idle => charsprite::IDLE_ORDER.to_vec(),
        Row::Block => vec![0, 1, 2, 3, 1, 2, 3],
        _ => vec![0, 1, 2, 3],
    }
}

/// Draws a whole sheet with the renderer.
pub fn render_sheet(body: u8, o: &Outfit) -> Canvas {
    let look = look(body, o);
    let w = Some(weapon(o));
    let mut sheet = Canvas::new(SHEET_W, SHEET_H);
    for row in ROW_ORDER {
        for col in 0..COLS {
            let (anim, f) = cell_anim(o, row, col);
            sheet.draw(&charsprite::render(&look, w, anim, f), col * CELL, row.index() * CELL);
        }
    }
    sheet
}

/// The JSON written next to a sheet.
pub fn metadata_json(body: u8, o: &Outfit) -> String {
    let look = look(body, o);
    let mut j = String::from("{\n");
    j.push_str("  \"sheet\": \"character.png\",\n");
    j.push_str(&format!("  \"body\": \"{}\",\n  \"outfit\": \"{}\",\n  \"outfit_name\": \"{}\",\n", BODIES[body as usize], o.key, o.name));
    j.push_str(&format!("  \"frame_width\": {},\n  \"frame_height\": {},\n  \"columns\": {},\n  \"rows\": {},\n", CELL, CELL, COLS, ROWS));
    j.push_str(&format!("  \"sheet_width\": {},\n  \"sheet_height\": {},\n", SHEET_W, SHEET_H));
    j.push_str(&format!("  \"pivot\": {{ \"x\": {}, \"y\": {}, \"note\": \"feet, inside each cell; airborne frames use the same origin\" }},\n", FEET_X, FEET_Y));
    j.push_str("  \"facing\": \"right\",\n");
    j.push_str(&format!("  \"class\": \"{}\",\n  \"weapon\": \"{:?}\",\n", o.class.info().name, weapon(o)));
    j.push_str(&format!("  \"appearance\": \"{}\",\n", look.encode()));
    j.push_str(&format!(
        "  \"look\": {{ \"hair\": \"{}\", \"hair_colour\": \"{}\", \"skin\": \"{}\", \"face\": \"{}\", \"top\": \"{}\", \"top_dye\": \"{}\", \"bottom\": \"{}\", \"bottom_dye\": \"{}\", \"shoes\": \"{}\" }},\n",
        HAIR, HAIR_COLOR, SKIN, FACES[body as usize % 2], o.top, o.top_dye, o.bottom, o.bottom_dye, o.shoes
    ));
    j.push_str("  \"animations\": [\n");
    for (ri, row) in ROW_ORDER.iter().enumerate() {
        let d = frame_durations(o, *row);
        let total: f32 = d.iter().sum();
        let motion = attack_kind(*row).map(|k| format!("\"{:?}\"", motion_for(o.class, None, k))).unwrap_or("null".into());
        let kind = attack_kind(*row).map(|k| format!("\"{:?}\"", k)).unwrap_or("null".into());
        j.push_str("    {\n");
        j.push_str(&format!("      \"name\": \"{}\",\n      \"row\": {},\n", row.name(), row.index()));
        j.push_str(&format!("      \"fps\": {:.3},\n      \"loop\": {},\n      \"duration\": {:.3},\n", 4.0 / total, row.looping(), total));
        j.push_str(&format!("      \"grounded\": {},\n", row.grounded()));
        j.push_str(&format!("      \"play_order\": {:?},\n", play_order(*row)));
        j.push_str(&format!("      \"attack_kind\": {},\n      \"motion\": {},\n", kind, motion));
        j.push_str(&format!("      \"game_state\": \"{}\",\n", row.game_state()));
        j.push_str("      \"frames\": [\n");
        for col in 0..COLS {
            let (anim, f) = cell_anim(o, *row, col);
            j.push_str(&format!(
                "        {{ \"index\": {}, \"x\": {}, \"y\": {}, \"w\": {}, \"h\": {}, \"duration\": {:.3}, \"renderer\": \"{:?} frame {}\" }}{}\n",
                col,
                col * CELL,
                row.index() * CELL,
                CELL,
                CELL,
                d[col as usize],
                anim,
                f,
                if col + 1 == COLS { "" } else { "," }
            ));
        }
        j.push_str("      ]\n");
        j.push_str(&format!("    }}{}\n", if ri + 1 == ROW_ORDER.len() { "" } else { "," }));
    }
    j.push_str("  ]\n}\n");
    j
}

// =================================================================== in the game

/// The sheets, built into the game (so they work on Android too, and
/// nothing can go missing). Order: body, then outfit, as in `OUTFITS`.
macro_rules! sheet {
    ($body:literal, $outfit:literal) => {
        include_bytes!(concat!("../assets/player_sheets/", $body, "/", $outfit, "/character.png"))
    };
}
static EMBEDDED: [&[u8]; 8] = [
    sheet!("masculine", "training"),
    sheet!("masculine", "adventurer"),
    sheet!("masculine", "fighter"),
    sheet!("masculine", "mage"),
    sheet!("feminine", "training"),
    sheet!("feminine", "adventurer"),
    sheet!("feminine", "fighter"),
    sheet!("feminine", "mage"),
];

/// Decode a PNG into a canvas; None if it isn't a valid 384x480 sheet.
pub fn decode_sheet(png: &[u8]) -> Option<Canvas> {
    let img = macroquad::texture::Image::from_file_with_format(png, Some(macroquad::prelude::ImageFormat::Png)).ok()?;
    if img.width as i32 != SHEET_W || img.height as i32 != SHEET_H {
        return None;
    }
    let mut c = Canvas::new(SHEET_W, SHEET_H);
    for (i, px) in img.bytes.chunks_exact(4).enumerate() {
        c.px[i] = [px[0], px[1], px[2], px[3]];
    }
    Some(c)
}

thread_local! {
    /// Each sheet decoded once, on first use (None = missing or bad PNG).
    static DECODED: std::cell::RefCell<Vec<Option<Option<Canvas>>>> = std::cell::RefCell::new(vec![None; EMBEDDED.len()]);
}

/// Which sheet (if any) draws this look holding this weapon.
pub fn sheet_index(look: &Appearance, weapon: Option<Weapon>) -> Option<usize> {
    let look = look.sanitized();
    let body = look.body as usize;
    if body >= BODIES.len() {
        return None;
    }
    OUTFITS.iter().position(|o| self::look(look.body, o) == look && weapon == Some(self::weapon(o))).map(|oi| body * OUTFITS.len() + oi)
}

/// The cell that shows this animation frame, if the sheet has one.
pub fn cell_of(o: &Outfit, anim: Anim, frame: u8) -> Option<(Row, i32)> {
    let frame = frame % anim.frames();
    ROW_ORDER.iter().flat_map(|&r| (0..COLS).map(move |c| (r, c))).find(|&(r, c)| cell_anim(o, r, c) == (anim, frame))
}

/// Cut one 96x96 cell out of a sheet.
pub fn cut(sheet: &Canvas, row: Row, col: i32) -> Canvas {
    let mut c = Canvas::new(CELL, HEIGHT);
    let (ox, oy) = (col * CELL, row.index() * CELL);
    for y in 0..CELL {
        for x in 0..CELL {
            c.px[(y * CELL + x) as usize] = sheet.get(ox + x, oy + y);
        }
    }
    c
}

/// The frame from a sheet for this character, or None when no sheet covers
/// it (the renderer then draws it). Called by `sprites::character`, which
/// keeps the result on the GPU, so each frame is only cut out once.
pub fn frame(look: &Appearance, weapon: Option<Weapon>, anim: Anim, frame: u8) -> Option<Canvas> {
    let i = sheet_index(look, weapon)?;
    let (row, col) = cell_of(&OUTFITS[i % OUTFITS.len()], anim, frame)?;
    DECODED.with(|d| {
        let mut d = d.borrow_mut();
        let sheet = d[i].get_or_insert_with(|| decode_sheet(EMBEDDED[i]));
        sheet.as_ref().map(|s| cut(s, row, col))
    })
}

#[cfg(test)]
#[path = "player_sheets_tests.rs"]
mod tests;
