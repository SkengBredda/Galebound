//! Writes every other picture in the game out as a sprite sheet: monsters,
//! scenery, town props, tiles, item icons and skill icons.
//!
//! These are flat pictures rather than jointed bodies, so they come out as
//! ordinary sheets with a list saying what is in each square. Spine opens
//! them as images; so does any other tool.
//!
//! Run it with export-spine.bat (Windows) or export-spine.sh.

use crate::pixel::{png_rgba, Canvas};
use galebound_core::world::Theme;

struct Shot {
    name: String,
    c: Canvas,
}

fn s(name: impl Into<String>, c: Canvas) -> Shot {
    Shot { name: name.into(), c }
}

/// Lay pictures out on an even grid, biggest square fits all.
fn write_sheet(dir: &str, file: &str, shots: &[Shot], per_row: usize) -> String {
    let cw = shots.iter().map(|s| s.c.w).max().unwrap_or(1) + 2;
    let ch = shots.iter().map(|s| s.c.h).max().unwrap_or(1) + 2;
    let cols = per_row.min(shots.len().max(1));
    let rows = (shots.len() + cols - 1) / cols;
    let (w, h) = (cw * cols as i32, ch * rows as i32);
    let mut img = vec![0u8; (w * h * 4) as usize];
    let mut index = String::from("{\n");
    index.push_str(&format!("  \"sheet\": \"{}.png\",\n  \"cell\": [{}, {}],\n  \"frames\": [\n", file, cw, ch));
    for (i, sh) in shots.iter().enumerate() {
        let (col, row) = (i % cols, i / cols);
        let (ox, oy) = (col as i32 * cw + (cw - sh.c.w) / 2, row as i32 * ch + (ch - sh.c.h) / 2);
        for y in 0..sh.c.h {
            for x in 0..sh.c.w {
                let p = sh.c.get(x, y);
                if p[3] == 0 {
                    continue;
                }
                let k = (((oy + y) * w + ox + x) * 4) as usize;
                img[k..k + 4].copy_from_slice(&p);
            }
        }
        index.push_str(&format!(
            "    {{ \"name\": \"{}\", \"col\": {}, \"row\": {}, \"x\": {}, \"y\": {}, \"w\": {}, \"h\": {} }}{}\n",
            sh.name,
            col,
            row,
            ox,
            oy,
            sh.c.w,
            sh.c.h,
            if i + 1 == shots.len() { "" } else { "," }
        ));
    }
    index.push_str("  ]\n}\n");
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(format!("{}/{}.png", dir, file), png_rgba(w as u32, h as u32, &img)).unwrap();
    std::fs::write(format!("{}/{}.json", dir, file), index).unwrap();
    format!("{}.png: {} pictures, {}x{}", file, shots.len(), w, h)
}

/// Each monster gets its own sheet: one row per state, four frames across.
fn monsters() -> Vec<(String, Vec<Shot>)> {
    use crate::{art, art2};
    let mut v: Vec<(String, Vec<Shot>)> = Vec::new();
    let mut walk = |name: &str, states: i32, f: &dyn Fn(i32, i32) -> Canvas| {
        let mut shots = Vec::new();
        for st in 0..states {
            for fr in 0..4 {
                shots.push(s(format!("{}_state{}_{}", name, st, fr), f(fr, st)));
            }
        }
        v.push((name.to_string(), shots));
    };
    walk("mossling", 1, &|fr, _| art::mossling(fr, 0.0, false));
    walk("burrowbeak", 3, &|fr, st| art::burrowbeak(fr, st, false));
    walk("bramblehorn", 5, &|fr, st| art::bramblehorn(fr, st, false, false));
    walk("thunderhorn", 5, &|fr, st| art::thunderhorn(fr, st, false, true));
    walk("puffwool", 1, &|fr, _| art::puffwool(fr, false));
    walk("gustling", 3, &|fr, st| art::gustling(fr, st, false));
    walk("gravecap", 1, &|fr, _| art::gravecap(fr, false));
    walk("lanternwisp", 3, &|fr, st| art::lanternwisp(fr, st, false));
    walk("rotstump", 3, &|fr, st| art::rotstump(fr, st, false));
    walk("crag_crab", 3, &|fr, st| art::crag_crab(fr, st, false));
    walk("galehawk", 3, &|fr, st| art::galehawk(fr, st, false));
    walk("cactling", 1, &|fr, _| art2::cactling(fr, false));
    walk("scorpion", 3, &|fr, st| art2::scorpion(fr, st, false));
    walk("yeti", 3, &|fr, st| art2::yeti(fr, st, false));
    walk("golem", 3, &|fr, st| art2::golem(fr, st, false, false, false));
    walk("rime_colossus", 3, &|fr, st| art2::golem(fr, st, false, true, false));
    walk("salamander", 3, &|fr, st| art2::salamander(fr, st, false));
    walk("bat", 3, &|fr, st| art2::bat(fr, st, false));
    walk("wyrm", 3, &|fr, st| art2::wyrm(fr, st, false, false));
    walk("seraph", 3, &|fr, st| art2::seraph(fr, st, false, false));
    walk("frost_crystal", 1, &|fr, _| art2::frost_crystal(fr, false));
    walk("training_dummy", 1, &|fr, _| art::dummy(fr));
    v
}

fn scenery() -> Vec<Shot> {
    use crate::art;
    let mut v = Vec::new();
    for i in 0..3 {
        v.push(s(format!("tree_tall_{}", i), art::tree_tall(i)));
        v.push(s(format!("tree_round_{}", i), art::tree_round(i)));
        v.push(s(format!("flowers_{}", i), art::flowers(i)));
        v.push(s(format!("dead_tree_{}", i), art::dead_tree(i)));
        v.push(s(format!("tuft_{}", i), art::tuft(i)));
        v.push(s(format!("cloud_{}", i), art::cloud(i)));
    }
    v.push(s("bush", art::bush()));
    v.push(s("rock", art::rock()));
    v.push(s("fence", art::fence()));
    v.push(s("tent", art::tent()));
    for f in 0..4 {
        v.push(s(format!("campfire_{}", f), art::campfire(f)));
        v.push(s(format!("banner_{}", f), art::banner(f)));
    }
    v.push(s("house", art::house(false)));
    v.push(s("house_shop", art::house(true)));
    v.push(s("lamp", art::lamp()));
    v.push(s("well", art::well()));
    v.push(s("windmill_base", art::windmill_base()));
    for st in 0..4 {
        v.push(s(format!("windmill_blades_{}", st), art::windmill_blades(st)));
    }
    v.push(s("crate", art::crate_box()));
    v.push(s("sign", art::sign()));
    v.push(s("gate_open", art::gate(false)));
    v.push(s("gate_closed", art::gate(true)));
    v.push(s("gravestone", art::gravestone()));
    v.push(s("haystack", art::haystack()));
    v.push(s("scarecrow", art::scarecrow()));
    v.push(s("wooden_cross", art::wooden_cross()));
    v.push(s("mushrooms", art::mushrooms()));
    v.push(s("pine", art::pine()));
    v.push(s("lantern_post", art::lantern_post()));
    v.push(s("crystal", art::crystal()));
    v
}

const THEMES: [(&str, Theme); 7] = [
    ("glade", Theme::Glade),
    ("town", Theme::Town),
    ("fields", Theme::Fields),
    ("woods", Theme::Woods),
    ("cliffs", Theme::Cliffs),
    ("arcane", Theme::Arcane),
    ("interior", Theme::Interior),
];

fn tiles() -> Vec<Shot> {
    use crate::art;
    let mut v = Vec::new();
    for (tn, th) in THEMES {
        for i in 0..3 {
            v.push(s(format!("cobble_{}_{}", tn, i), art::cobble_tile(i, th)));
            v.push(s(format!("grass_top_{}_{}", tn, i), art::grass_top(i, th)));
        }
    }
    v.push(s("town_road_top", art::town_road_top()));
    for w in [16, 32, 48] {
        v.push(s(format!("plank_{}", w), art::plank(w)));
    }
    v
}

fn town() -> Vec<Shot> {
    use crate::townart as t;
    let mut v = Vec::new();
    for kind in 0..4u8 {
        v.push(s(format!("storefront_{}", kind), t::storefront(Theme::Town, kind)));
    }
    v.push(s("inn", t::inn(Theme::Town)));
    v.push(s("class_hall", t::class_hall(Theme::Town, crate::pixel::rgb(214, 170, 70))));
    v.push(s("signpost", t::signpost()));
    v.push(s("counter", t::counter()));
    v.push(s("shelf", t::shelf()));
    v.push(s("weapon_rack", t::weapon_rack()));
    v.push(s("armor_stand", t::armor_stand()));
    v.push(s("rug", t::rug()));
    for f in 0..4 {
        v.push(s(format!("fireplace_{}", f), t::fireplace(f)));
        v.push(s(format!("wall_torch_{}", f), t::wall_torch(f)));
        v.push(s(format!("waystone_{}", f), t::waystone(f)));
        v.push(s(format!("stove_{}", f), t::stove(f)));
        v.push(s(format!("vault_door_{}", f), t::vault_door(f)));
    }
    v.push(s("indoor_window", t::indoor_window()));
    v.push(s("barrel", t::barrel()));
    v.push(s("interior_wall", t::interior_wall()));
    v.push(s("interior_floor", t::interior_floor()));
    v.push(s("ladder_tile", t::ladder_tile()));
    v.push(s("rope_tile", t::rope_tile()));
    v.push(s("vine_tile", t::vine_tile()));
    v.push(s("rope_anchor", t::rope_anchor()));
    v.push(s("bed", t::bed()));
    v.push(s("chest", t::chest()));
    v.push(s("workbench", t::workbench()));
    v.push(s("table", t::table()));
    v.push(s("bookshelf", t::bookshelf()));
    v.push(s("plant", t::plant()));
    v.push(s("trophy", t::trophy()));
    v
}

/// Big things in one bag: lay them out in rows, no wasted space, and
/// write down where each one went.
fn write_packed(dir: &str, file: &str, shots: &[Shot], width: i32) -> String {
    let mut order: Vec<usize> = (0..shots.len()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(shots[i].c.h));
    let (mut x, mut y, mut row_h) = (1i32, 1i32, 0i32);
    let mut at = vec![(0i32, 0i32); shots.len()];
    for &i in &order {
        let (w, h) = (shots[i].c.w + 2, shots[i].c.h + 2);
        if x + w > width {
            x = 1;
            y += row_h;
            row_h = 0;
        }
        at[i] = (x, y);
        x += w;
        row_h = row_h.max(h);
    }
    let h = y + row_h + 1;
    let mut img = vec![0u8; (width * h * 4) as usize];
    let mut index = format!("{{\n  \"sheet\": \"{}.png\",\n  \"frames\": [\n", file);
    for (i, sh) in shots.iter().enumerate() {
        let (ox, oy) = at[i];
        for yy in 0..sh.c.h {
            for xx in 0..sh.c.w {
                let p = sh.c.get(xx, yy);
                if p[3] == 0 {
                    continue;
                }
                let k = (((oy + yy) * width + ox + xx) * 4) as usize;
                img[k..k + 4].copy_from_slice(&p);
            }
        }
        index.push_str(&format!(
            "    {{ \"name\": \"{}\", \"x\": {}, \"y\": {}, \"w\": {}, \"h\": {} }}{}\n",
            sh.name, ox, oy, sh.c.w, sh.c.h,
            if i + 1 == shots.len() { "" } else { "," }
        ));
    }
    index.push_str("  ]\n}\n");
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(format!("{}/{}.png", dir, file), png_rgba(width as u32, h as u32, &img)).unwrap();
    std::fs::write(format!("{}/{}.json", dir, file), index).unwrap();
    format!("{}.png: {} pictures, {}x{}", file, shots.len(), width, h)
}

fn slug(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '_' })
        .collect()
}

#[test]
#[ignore]
fn export_sheets() {
    let dir = format!("{}/sheets", std::env::var("GB_SPINE_OUT").unwrap_or("spine".into()));
    for (name, shots) in monsters() {
        println!("{}", write_sheet(&format!("{}/monsters", dir), &name, &shots, 4));
    }
    println!("{}", write_packed(&dir, "scenery", &scenery(), 512));
    println!("{}", write_sheet(&dir, "tiles", &tiles(), 8));
    println!("{}", write_packed(&dir, "town", &town(), 512));
    let items: Vec<Shot> = galebound_core::items::ITEMS
        .iter()
        .map(|d| s(slug(d.name), crate::icons::item(d)))
        .collect();
    println!("{}", write_sheet(&dir, "item_icons", &items, 12));
    let skills: Vec<Shot> = galebound_core::skills::SKILLS
        .iter()
        .map(|d| s(slug(d.name), crate::icons::skill(d)))
        .collect();
    println!("{}", write_sheet(&dir, "skill_icons", &skills, 12));
}
