//! Turns the drawn-in-code character into a Spine 2D project: one PNG per
//! body part, a packed atlas, and a skeleton file with every animation.
//!
//! Run it with export-spine.bat (Windows) or export-spine.sh.
//!
//! Everything here is a tool, not part of the game. The game still draws
//! its characters the same way it always has; this only writes files out
//! so the art can be opened and changed in Spine.
//!
//! How a part image is made: the body is a skeleton of joints, so each
//! piece is drawn on its own with its bone laid flat, pointing right.
//! Spine then turns it to wherever the bone goes. The spot where the bone
//! starts (the joint) is remembered so Spine hangs the picture correctly.

use super::*;
use galebound_core::appearance::{BACKS, BOTTOMS, FACES, HAIR_STYLES, HATS, SHOES, TOPS};

/// Where a bone starts on the blank canvas we draw a part onto.
const OX: f32 = 30.0;
const OY: f32 = 48.0;

// ------------------------------------------------------------------ pieces

/// One finished part picture, trimmed of empty space.
struct Part {
    name: String,
    w: u32,
    h: u32,
    /// The joint, in pixels from the top-left of the trimmed picture.
    px: f32,
    py: f32,
    rgba: Vec<u8>,
    /// Where it ends up on the packed sheet.
    sx: u32,
    sy: u32,
}

impl Part {
    /// Spine hangs a picture by its middle, so say where the middle is
    /// compared with the joint. Spine counts upward, the drawing counts
    /// downward, so the up-and-down number flips.
    fn offset(&self) -> (f32, f32) {
        (self.w as f32 / 2.0 - self.px, self.py - self.h as f32 / 2.0)
    }
}

fn blank() -> Canvas {
    Canvas::new(SIZE, HEIGHT)
}

/// Draw a piece, give it the same outline the game gives it, then trim.
fn bake(name: &str, joint: P2, outline: bool, f: impl FnOnce(&mut Canvas)) -> Option<Part> {
    let mut c = blank();
    f(&mut c);
    let drawn = if outline {
        let mut out = blank();
        stamp(&mut out, c, 0.0);
        out
    } else {
        c
    };
    trim(name, joint, &drawn)
}

/// The same, but shaded the way the far side of the body is shaded.
fn bake_far(name: &str, joint: P2, f: impl FnOnce(&mut Canvas)) -> Option<Part> {
    let mut c = blank();
    f(&mut c);
    let mut out = blank();
    stamp(&mut out, c, 0.18);
    trim(name, joint, &out)
}

fn trim(name: &str, joint: P2, c: &Canvas) -> Option<Part> {
    let (mut x0, mut y0, mut x1, mut y1) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
    for y in 0..c.h {
        for x in 0..c.w {
            if c.get(x, y)[3] > 0 {
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x);
                y1 = y1.max(y);
            }
        }
    }
    if x1 < x0 {
        return None;
    }
    let (w, h) = ((x1 - x0 + 1) as u32, (y1 - y0 + 1) as u32);
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let p = c.get(x0 + x, y0 + y);
            let k = ((y * w as i32 + x) * 4) as usize;
            rgba[k..k + 4].copy_from_slice(&p);
        }
    }
    Some(Part {
        name: name.to_string(),
        w,
        h,
        px: joint.0 - x0 as f32,
        py: joint.1 - y0 as f32,
        rgba,
        sx: 0,
        sy: 0,
    })
}

// --------------------------------------------------- bones laid out flat

/// An arm with its bones pointing right, for drawing one piece at a time.
fn flat_arm() -> Arm {
    let sh = (OX, OY);
    let elbow = (OX + UPPER, OY);
    Arm { sh, elbow, hand: (elbow.0 + FORE, OY), fore_deg: 90.0 }
}

fn flat_leg() -> Leg {
    let hip = (OX, OY);
    let knee = (OX + THIGH, OY);
    Leg { hip, knee, ankle: (knee.0 + SHIN, OY), thigh_deg: 90.0, shin_deg: 90.0, foot_deg: 0.0 }
}

fn arm_widths(fem: bool) -> (f32, f32, f32) {
    if fem {
        (4.6, 4.0, 3.4)
    } else {
        (5.4, 4.8, 4.0)
    }
}

fn leg_widths(fem: bool) -> (f32, f32, f32, f32) {
    if fem {
        (6.4, 4.2, 4.8, 3.2)
    } else {
        (6.6, 4.6, 5.2, 3.4)
    }
}

/// The top half of an arm: skin, then whatever sleeve the top has.
/// This mirrors draw_arm; the game itself is untouched.
fn piece_arm_upper(c: &mut Canvas, look: &Appearance, pal: &Pal, a: &Arm) {
    let (w_sh, w_el, _) = arm_widths(look.feminine());
    seg(c, a.sh, a.elbow, w_sh, w_el, pal.skin);
    let (uf, _, extra) = sleeve(look.top);
    let cloth = if look.top == 2 { rgb(238, 232, 218) } else { pal.top };
    if uf > 0.0 {
        let end = lerp(a.sh, a.elbow, uf);
        if uf >= 1.0 {
            seg(c, a.sh, end, w_sh + extra, w_el + extra, cloth);
        } else {
            hem_seg(c, a.sh, end, w_sh + extra, w_sh + extra * 0.8 - (1.0 - uf), cloth);
        }
    }
    if look.top == 5 {
        c.ellipse(a.sh.0, a.sh.1 + 0.5, 3.6, 2.8, rgb(168, 178, 196));
    }
    if look.top == 10 {
        c.ellipse(a.sh.0, a.sh.1 + 0.3, 3.2, 2.4, rgb(132, 84, 50));
    }
}

/// The bottom half of an arm, with the fist on the end.
fn piece_arm_fore(c: &mut Canvas, look: &Appearance, pal: &Pal, a: &Arm) {
    let (_, w_el, w_wr) = arm_widths(look.feminine());
    seg(c, a.elbow, a.hand, w_el, w_wr, pal.skin);
    let (_, ff, extra) = sleeve(look.top);
    let cloth = if look.top == 2 { rgb(238, 232, 218) } else { pal.top };
    if ff > 0.0 {
        let end = lerp(a.elbow, a.hand, ff);
        let flare = if look.top == 4 { 2.0 } else { 0.0 };
        hem_seg(c, a.elbow, end, w_el + extra, w_wr + extra + flare, cloth);
        if look.top == 3 {
            let cuff = lerp(a.elbow, a.hand, ff);
            c.disc(cuff.0, cuff.1, (w_wr + extra) * 0.5, shadow(cloth, 0.12));
        }
    }
    if look.top == 10 {
        // fighter's harness bracer (as in draw_arm)
        let b0 = lerp(a.elbow, a.hand, 0.3);
        hem_seg(c, b0, a.hand, w_el + 1.2, w_wr + 1.4, rgb(132, 84, 50));
        let strap = lerp(a.elbow, a.hand, 0.62);
        c.disc(strap.0, strap.1, (w_wr + 1.0) * 0.5, rgb(96, 58, 34));
    }
    let fist = add(a.hand, dir(a.fore_deg), 1.0);
    c.disc(fist.0, fist.1, 3.1, pal.skin);
    let k = add(fist, dir(a.fore_deg), 1.6);
    c.set(k.0.round() as i32, k.1.round() as i32, shadow(pal.skin, 0.25));
}

fn piece_thigh(c: &mut Canvas, look: &Appearance, pal: &Pal, l: &Leg) {
    let fem = look.feminine();
    let (w_hip, w_knee, _, _) = leg_widths(fem);
    seg(c, l.hip, l.knee, w_hip, w_knee, pal.skin);
    if !fem {
        let end = lerp(l.hip, l.knee, 0.4);
        hem_seg(c, l.hip, end, w_hip + 0.8, w_hip + 0.4, pal.under);
    }
    if let Some((tf, _, extra)) = pant(look.bottom) {
        let col = if look.bottom == 6 { shadow(pal.bottom, 0.45) } else { pal.bottom };
        let te = lerp(l.hip, l.knee, tf.min(1.0));
        if tf >= 1.0 {
            seg(c, l.hip, te, w_hip + extra, w_knee + extra, col);
        } else {
            hem_seg(c, l.hip, te, w_hip + extra, w_knee + extra + 0.6, col);
        }
        if look.bottom == 4 {
            let pk = lerp(l.hip, l.knee, 0.55);
            c.rect(pk.0.round() as i32 - 1, pk.1.round() as i32 - 1, 3, 3, shadow(col, 0.25));
        }
    }
}

fn piece_shin(c: &mut Canvas, look: &Appearance, pal: &Pal, l: &Leg) {
    let fem = look.feminine();
    let (_, w_knee, w_calf, w_ank) = leg_widths(fem);
    let calf = add(lerp(l.knee, l.ankle, 0.32), dir(l.shin_deg - 90.0), 0.6);
    c.taper(l.knee, calf, w_knee, w_calf, pal.skin);
    seg(c, calf, l.ankle, w_calf, w_ank, pal.skin);
    if let Some((tf, sf, extra)) = pant(look.bottom) {
        let col = if look.bottom == 6 { shadow(pal.bottom, 0.45) } else { pal.bottom };
        if tf > 1.0 {
            let past = lerp(l.knee, l.ankle, tf - 1.0);
            hem_seg(c, l.knee, past, w_knee + extra, w_calf + extra, col);
        }
        if sf > 0.0 {
            let se = lerp(l.knee, l.ankle, sf);
            hem_seg(c, l.knee, se, w_knee + extra, w_ank + extra, col);
        }
    }
}

// ------------------------------------------------------------- the rig

/// Turn an angle the game uses (0 = straight down) into the angle Spine
/// uses (0 = pointing right, counting anticlockwise).
fn sp(deg: f32) -> f32 {
    wrap(deg - 90.0)
}

struct Bone {
    name: &'static str,
    parent: &'static str,
    x: f32,
    y: f32,
    len: f32,
}

fn bones(fem: bool, hip_y: f32) -> Vec<Bone> {
    let sw = if fem { 0.0 } else { 0.6 };
    let b = |name, parent, x, y, len| Bone { name, parent, x, y, len };
    vec![
        b("hip", "root", 0.0, hip_y, 0.0),
        b("torso", "hip", 0.0, 0.0, NECK_Y * TY),
        b("head", "torso", 1.4, HEAD_Y * TY, 0.0),
        b("shoulder_far", "torso", (-2.6 - sw) * TW, 13.4 * TY, 0.0),
        b("arm_far_upper", "shoulder_far", 0.0, 0.0, UPPER),
        b("arm_far_fore", "arm_far_upper", UPPER, 0.0, FORE),
        b("hand_far", "arm_far_fore", FORE, 0.0, 0.0),
        b("weapon_far", "hand_far", 0.0, 0.0, 0.0),
        b("offhand_flat", "hand_far", 0.0, 0.0, 0.0),
        b("shoulder_near", "torso", (1.5 + sw * 0.5) * TW, 13.0 * TY, 0.0),
        b("arm_near_upper", "shoulder_near", 0.0, 0.0, UPPER),
        b("arm_near_fore", "arm_near_upper", UPPER, 0.0, FORE),
        b("hand_near", "arm_near_fore", FORE, 0.0, 0.0),
        b("weapon_near", "hand_near", 0.0, 0.0, 0.0),
        b("leg_far_thigh", "hip", -1.2, 0.0, THIGH),
        b("leg_far_shin", "leg_far_thigh", THIGH, 0.0, SHIN),
        b("foot_far", "leg_far_shin", SHIN, 0.0, 0.0),
        b("leg_near_thigh", "hip", 1.2, 0.0, THIGH),
        b("leg_near_shin", "leg_near_thigh", THIGH, 0.0, SHIN),
        b("foot_near", "leg_near_shin", SHIN, 0.0, 0.0),
    ]
}

/// Slots, back to front. The order here is the order things are drawn.
const SLOTS: [(&str, &str); 23] = [
    ("back", "torso"),
    ("scarf", "torso"),
    ("hair_back", "head"),
    ("arm_far_upper", "arm_far_upper"),
    ("arm_far_fore", "arm_far_fore"),
    ("offhand", "weapon_far"),
    ("leg_far_thigh", "leg_far_thigh"),
    ("leg_far_shin", "leg_far_shin"),
    ("foot_far", "foot_far"),
    ("torso", "torso"),
    ("leg_near_thigh", "leg_near_thigh"),
    ("leg_near_shin", "leg_near_shin"),
    ("foot_near", "foot_near"),
    ("skirt", "hip"),
    ("shield", "offhand_flat"),
    ("head", "head"),
    ("hair_front", "head"),
    ("face", "head"),
    ("hat", "head"),
    ("arm_near_upper", "arm_near_upper"),
    ("arm_near_fore", "arm_near_fore"),
    ("weapon", "weapon_near"),
    ("swoosh", "weapon_near"),
];

/// Every angle of one posed frame, as Spine wants them: an angle for each
/// bone, turned from a world angle into one measured against its parent.
fn frame_angles(p: &Pose, r: &Rig) -> Vec<(&'static str, f32)> {
    let torso = -p.lean;
    let up_far = sp(deg_of(sub(r.ba.elbow, r.ba.sh)));
    let up_near = sp(deg_of(sub(r.fa.elbow, r.fa.sh)));
    let fore_far = sp(r.ba.fore_deg);
    let fore_near = sp(r.fa.fore_deg);
    let thigh_far = sp(r.bl.thigh_deg);
    let shin_far = sp(r.bl.shin_deg);
    let thigh_near = sp(r.fl.thigh_deg);
    let shin_near = sp(r.fl.shin_deg);
    vec![
        ("torso", wrap(torso)),
        // the head is always drawn upright, however far the body leans
        ("head", wrap(-torso)),
        ("arm_far_upper", wrap(up_far - torso)),
        ("arm_far_fore", wrap(fore_far - up_far)),
        ("weapon_far", wrap(p.back_weapon)),
        ("offhand_flat", wrap(-fore_far)),
        ("arm_near_upper", wrap(up_near - torso)),
        ("arm_near_fore", wrap(fore_near - up_near)),
        ("weapon_near", wrap(p.weapon)),
        ("leg_far_thigh", wrap(thigh_far)),
        ("leg_far_shin", wrap(shin_far - thigh_far)),
        ("foot_far", wrap(-r.bl.foot_deg - shin_far)),
        ("leg_near_thigh", wrap(thigh_near)),
        ("leg_near_shin", wrap(shin_near - thigh_near)),
        ("foot_near", wrap(-r.fl.foot_deg - shin_near)),
    ]
}

fn sub(a: P2, b: P2) -> P2 {
    (a.0 - b.0, a.1 - b.1)
}

// ---------------------------------------------------------------- packing

/// Lay the pictures out on one sheet, tallest first, in rows.
fn pack(parts: &mut [Part]) -> (u32, u32, Vec<u8>) {
    let mut order: Vec<usize> = (0..parts.len()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(parts[i].h));
    let width = 512u32;
    let (mut x, mut y, mut row_h) = (1u32, 1u32, 0u32);
    for &i in &order {
        let (w, h) = (parts[i].w + 2, parts[i].h + 2);
        if x + w > width {
            x = 1;
            y += row_h;
            row_h = 0;
        }
        parts[i].sx = x;
        parts[i].sy = y;
        x += w;
        row_h = row_h.max(h);
    }
    let height = (y + row_h + 1).next_power_of_two();
    let mut sheet = vec![0u8; (width * height * 4) as usize];
    for p in parts.iter() {
        for yy in 0..p.h {
            for xx in 0..p.w {
                let s = ((yy * p.w + xx) * 4) as usize;
                let d = (((p.sy + yy) * width + p.sx + xx) * 4) as usize;
                sheet[d..d + 4].copy_from_slice(&p.rgba[s..s + 4]);
            }
        }
    }
    (width, height, sheet)
}

// ------------------------------------------------------------------ main

const EVERY_WEAPON: [(&str, Weapon); 21] = [
    ("club", Weapon::Club),
    ("stick", Weapon::Stick),
    ("wood_sword", Weapon::WoodSword),
    ("sword_shield", Weapon::SwordShield),
    ("twin_daggers", Weapon::TwinDaggers),
    ("gauntlets", Weapon::Gauntlets),
    ("bow", Weapon::Bow),
    ("mage_staff", Weapon::Staff),
    ("dual_pistols", Weapon::DualPistols),
    ("greatsword", Weapon::Greatsword),
    ("greatshield", Weapon::Greatshield),
    ("nunchucks", Weapon::Nunchucks),
    ("war_staff", Weapon::WarStaff),
    ("katana", Weapon::Katana),
    ("kusarigama", Weapon::Kusarigama),
    ("crossbow", Weapon::Crossbow),
    ("greatbow", Weapon::Greatbow),
    ("cosmic_orbs", Weapon::CosmicOrbs),
    ("deck_of_cards", Weapon::Cards),
    ("hand_cannon", Weapon::HandCannon),
    ("omni_rifle", Weapon::OmniRifle),
];

fn slug(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '_' })
        .collect::<String>()
        .trim_matches('_')
        .replace("__", "_")
}

// ------------------------------------------------------- building the parts

struct Att {
    skin: String,
    slot: &'static str,
    part: String,
}

struct Build {
    parts: Vec<Part>,
    atts: Vec<Att>,
}

impl Build {
    fn add(&mut self, part: Option<Part>, skin: &str, slot: &'static str) {
        if let Some(p) = part {
            let name = p.name.clone();
            if !self.parts.iter().any(|q| q.name == name) {
                self.parts.push(p);
            }
            self.atts.push(Att { skin: skin.to_string(), slot, part: name });
        }
    }
}

fn build_parts(body: u8, skin_tone: u8, hair_color: u8, top_dye: u8, bottom_dye: u8) -> Build {
    let fem = body == 1;
    let base = Appearance {
        body,
        hair: 0,
        hair_color,
        face: 0,
        top: 0,
        top_dye,
        bottom: 0,
        bottom_dye,
        shoes: 0,
        skin: skin_tone,
        hat: 0,
        back: 0,
    };
    let pal = palette(&base);
    let p = final_pose(&base, None, Anim::Idle, 0);
    let r = build_rig(&p, fem);
    let mut b = Build { parts: Vec::new(), atts: Vec::new() };

    // --- head, face, hair, hats, capes: drawn upright, hung off the head
    b.add(
        bake("head", r.head, true, |c| {
            let mut h = Hd { c, o: r.head, k: HEAD_K };
            draw_head(&mut h, &pal, r.head);
        }),
        "default",
        "head",
    );
    for (i, name) in FACES.iter().enumerate() {
        let n = format!("face_{}", slug(name));
        let part = bake(&n, r.head, false, |c| draw_face(c, &pal, i as u8, r.head, &p));
        let skin = if i == 0 { "default".to_string() } else { format!("face/{}", name) };
        b.add(part, &skin, "face");
    }
    for (i, name) in HAIR_STYLES.iter().enumerate() {
        let look = Appearance { hair: i as u8, ..base };
        let skin = if i == 0 { "default".to_string() } else { format!("hair/{}", name) };
        let n = format!("hair_{}_back", slug(name));
        b.add(bake(&n, r.head, true, |c| back_hair(c, &look, &r, &pal, &p)), &skin, "hair_back");
        let n = format!("hair_{}_front", slug(name));
        b.add(
            bake(&n, r.head, true, |c| {
                let mut h = Hd { c, o: r.head, k: HEAD_K };
                front_hair(&mut h, &look, &pal, &r, &p);
            }),
            &skin,
            "hair_front",
        );
    }
    for (i, name) in HATS.iter().enumerate().skip(1) {
        let look = Appearance { hat: i as u8, ..base };
        let n = format!("hat_{}", slug(name));
        b.add(
            bake(&n, r.head, true, |c| {
                let mut h = Hd { c, o: r.head, k: HEAD_K };
                draw_hat(&mut h, &look, &pal, r.head, &p);
            }),
            &format!("hat/{}", name),
            "hat",
        );
    }
    for (i, name) in BACKS.iter().enumerate().skip(1) {
        let look = Appearance { back: i as u8, ..base };
        let n = format!("back_{}", slug(name));
        b.add(
            bake(&n, r.pelvis, true, |c| draw_back(c, &look, &pal, &r, &p)),
            &format!("cape/{}", name),
            "back",
        );
    }

    // the scarf jacket has a tail that hangs behind the body
    {
        let look = Appearance { top: 6, ..base };
        let n = "scarf_tail".to_string();
        let part = bake(&n, r.pelvis, true, |c| {
            let scarf = scarf_color(&look);
            let nk = r.t(-2.0, 15.0);
            let tail = (nk.0 - 8.0 - p.hair_trail * 4.0, nk.1 + 4.0 - p.hair_lift * 5.0);
            c.taper(nk, tail, 4.0, 2.0, scarf);
        });
        b.add(part, &format!("top/{}", TOPS[6]), "scarf");
    }

    // --- body and tops: the torso and both arm bones, one set per top
    for (i, name) in TOPS.iter().enumerate().take(galebound_core::appearance::CLASS_TOPS_FROM as usize) {
        let look = Appearance { top: i as u8, ..base };
        let pal = palette(&look);
        let skin = if i == 0 { "default".to_string() } else { format!("top/{}", name) };
        let n = format!("torso_{}", slug(name));
        b.add(bake(&n, r.pelvis, true, |c| draw_torso(c, &look, &pal, &r)), &skin, "torso");
        let a = flat_arm();
        for (far, suffix, slot_u, slot_f) in [
            (false, "", "arm_near_upper", "arm_near_fore"),
            (true, "_far", "arm_far_upper", "arm_far_fore"),
        ] {
            let nu = format!("arm_upper_{}{}", slug(name), suffix);
            let nf = format!("arm_fore_{}{}", slug(name), suffix);
            let (pu, pf) = if far {
                (
                    bake_far(&nu, a.sh, |c| piece_arm_upper(c, &look, &pal, &a)),
                    bake_far(&nf, a.elbow, |c| piece_arm_fore(c, &look, &pal, &a)),
                )
            } else {
                (
                    bake(&nu, a.sh, true, |c| piece_arm_upper(c, &look, &pal, &a)),
                    bake(&nf, a.elbow, true, |c| piece_arm_fore(c, &look, &pal, &a)),
                )
            };
            b.add(pu, &skin, slot_u);
            b.add(pf, &skin, slot_f);
        }
    }

    // --- bottoms: both leg bones, plus a skirt where the style has one
    for (i, name) in BOTTOMS.iter().enumerate() {
        let look = Appearance { bottom: i as u8, ..base };
        let pal = palette(&look);
        let skin = if i == 0 { "default".to_string() } else { format!("bottom/{}", name) };
        let l = flat_leg();
        for (far, suffix, slot_t, slot_s) in [
            (false, "", "leg_near_thigh", "leg_near_shin"),
            (true, "_far", "leg_far_thigh", "leg_far_shin"),
        ] {
            let nt = format!("thigh_{}{}", slug(name), suffix);
            let ns = format!("shin_{}{}", slug(name), suffix);
            let (pt, ps) = if far {
                (
                    bake_far(&nt, l.hip, |c| piece_thigh(c, &look, &pal, &l)),
                    bake_far(&ns, l.knee, |c| piece_shin(c, &look, &pal, &l)),
                )
            } else {
                (
                    bake(&nt, l.hip, true, |c| piece_thigh(c, &look, &pal, &l)),
                    bake(&ns, l.knee, true, |c| piece_shin(c, &look, &pal, &l)),
                )
            };
            b.add(pt, &skin, slot_t);
            b.add(ps, &skin, slot_s);
        }
        let n = format!("skirt_{}", slug(name));
        if let Some(sk) = draw_skirt(&look, &pal, &r) {
            let mut out = blank();
            stamp(&mut out, sk, 0.0);
            b.add(trim(&n, r.pelvis, &out), &skin, "skirt");
        }
    }

    // --- shoes
    for (i, name) in SHOES.iter().enumerate() {
        let skin = if i == 0 { "default".to_string() } else { format!("shoes/{}", name) };
        let l = flat_leg();
        let n = format!("shoe_{}", slug(name));
        b.add(bake(&n, l.ankle, true, |c| draw_shoe(c, i as u8, &l, pal.skin)), &skin, "foot_near");
        let nf = format!("shoe_{}_far", slug(name));
        b.add(bake_far(&nf, l.ankle, |c| draw_shoe(c, i as u8, &l, pal.skin)), &skin, "foot_far");
    }

    // --- weapons, held in the near hand, pointing forward
    let hand = (OX, OY);
    let wa = Arm { sh: (OX - UPPER - FORE, OY), elbow: (OX - FORE, OY), hand, fore_deg: 90.0 };
    let ba = Arm { sh: (OX - UPPER - FORE, OY + 3.0), elbow: (OX - FORE, OY + 3.0), hand: (OX - 6.0, OY + 3.0), fore_deg: 90.0 };
    for (name, w) in EVERY_WEAPON {
        let skin = format!("weapon/{}", name);
        let n = format!("weapon_{}", name);
        let d = dir(90.0);
        b.add(bake(&n, hand, true, |c| draw_weapon(c, w, &wa, d, &ba, &p)), &skin, "weapon");
        // things the other hand holds
        let off = format!("offhand_{}", name);
        let item: Option<Part> = match w {
            Weapon::TwinDaggers => bake_far(&off, hand, |c| dagger(&mut Hd { c, o: hand, k: weapon_scale(Weapon::TwinDaggers) }, hand, dir(90.0))),
            Weapon::DualPistols => bake_far(&off, hand, |c| pistol(&mut Hd { c, o: hand, k: weapon_scale(Weapon::DualPistols) }, hand, dir(90.0))),
            Weapon::Gauntlets => bake_far(&off, hand, |c| gauntlet(c, hand)),
            _ => None,
        };
        b.add(item, &skin, "offhand");
        if w == Weapon::CosmicOrbs {
            let part = bake_far("offhand_orb", hand, |c| {
                c.disc(hand.0 - 2.0, hand.1 - 5.0, 2.6, rgb(200, 150, 255));
                c.set(hand.0.round() as i32 - 3, hand.1.round() as i32 - 6, rgb(255, 255, 255));
            });
            b.add(part, &skin, "shield");
        }
        let sh: Option<Part> = match w {
            Weapon::SwordShield => bake("shield_round", hand, true, |c| shield(c, (hand.0 + 2.0, hand.1 - 1.0))),
            Weapon::Greatshield => bake("shield_great", hand, true, |c| greatshield(c, (hand.0 + 3.0, hand.1 - 2.0))),
            _ => None,
        };
        b.add(sh, &skin, "shield");
    }
    b
}

// ------------------------------------------------------------- the writer

/// Times need more decimal places than angles, or a frame can land just
/// after the moment it belongs to.
fn ft(v: f32) -> String {
    let s = format!("{:.5}", v);
    let s = s.trim_end_matches('0').trim_end_matches('.').to_string();
    if s == "-0" { "0".into() } else { s }
}

fn f(v: f32) -> String {
    let v = if v.abs() < 0.0005 { 0.0 } else { v };
    let s = format!("{:.3}", v);
    let s = s.trim_end_matches('0').trim_end_matches('.').to_string();
    if s == "-0" { "0".into() } else { s }
}

/// Every attack and ability made for whoever carries this weapon.
fn moves_with(w: Weapon) -> Vec<Motion> {
    use galebound_core::classes::{AttackKind::*, EVERY_CLASS};
    use galebound_core::{jobs::ALL_JOBS, skills::SKILLS};
    let mut out: Vec<Motion> = Vec::new();
    let mut add = |m: Motion| {
        if !out.contains(&m) {
            out.push(m);
        }
    };
    for &class in EVERY_CLASS.iter() {
        for job in std::iter::once(None).chain(ALL_JOBS.iter().copied().filter(|j| j.info().base == class).map(Some)) {
            if crate::poses::family(job.map(|j| j.info().weapon).unwrap_or(class.info().weapon)) != crate::poses::family(w) {
                continue;
            }
            for kind in [LightNeutral, LightSide, LightDown, AirNeutral, AirSide, AirDown, HeavyNeutral, HeavySide, HeavyDown, AirHeavyNeutral, AirHeavyDown] {
                add(moves::motion_for(class, job, kind));
            }
            for s in SKILLS.iter().filter(|s| s.class == class && s.job == job) {
                moves::skill_motion(s.id).into_iter().for_each(&mut add);
            }
        }
    }
    out
}

/// "MoonArc" becomes "moon_arc".
fn motion_name(m: Motion) -> String {
    let mut out = String::new();
    for ch in format!("{:?}", m).chars() {
        if ch.is_uppercase() && !out.is_empty() {
            out.push('_');
        }
        out.push(ch.to_ascii_lowercase());
    }
    out
}

/// Every animation the rig ships with: a name, which weapon is held, and
/// which movement it is.
fn animation_list() -> Vec<(String, Option<Weapon>, Anim)> {
    let mut v: Vec<(String, Option<Weapon>, Anim)> = vec![
        ("idle".into(), None, Anim::Idle),
        ("battle".into(), None, Anim::Battle),
        ("run".into(), None, Anim::Run),
        ("jump_up".into(), None, Anim::JumpUp),
        ("fall".into(), None, Anim::Fall),
        ("dodge".into(), None, Anim::Dodge),
        ("hurt".into(), None, Anim::Hurt),
        ("talk".into(), None, Anim::Talk),
        ("climb".into(), None, Anim::Climb),
        ("block".into(), None, Anim::Block),
    ];
    for (wname, w) in EVERY_WEAPON {
        let carried = [
            ("battle", Anim::Battle), ("idle", Anim::Idle), ("run", Anim::Run), ("jump_up", Anim::JumpUp),
            ("fall", Anim::Fall), ("dodge", Anim::Dodge), ("air_jump", Anim::AirJump),
        ];
        v.extend(carried.map(|(n, a)| (format!("{}/{}", wname, n), Some(w), a)));
        for m in moves_with(w) {
            v.push((format!("{}/{}", wname, motion_name(m)), Some(w), Anim::Attack(m)));
        }
    }
    v
}

fn write_animations(look: &Appearance, fem: bool, rest: &Rig, rest_ang: &[(&str, f32)]) -> String {
    let mut out = String::from("\"animations\": {\n");
    let list = animation_list();
    for (i, (name, weapon, anim)) in list.iter().enumerate() {
        let n = anim.frames();
        let fps = anim.fps();
        let looping = !matches!(anim, Anim::Hurt | Anim::Attack(_) | Anim::JumpUp | Anim::Fall | Anim::Dodge | Anim::AirJump);
        let mut bones: Vec<(String, String, String)> = Vec::new(); // bone, rotate keys, translate keys
        let mut rot: std::collections::BTreeMap<String, Vec<String>> = Default::default();
        let mut hip: Vec<String> = Vec::new();
        let mut face: Vec<String> = Vec::new(); // which way the whole body looks
        let mut turns = false;
        let last = if looping { n } else { n - 1 };
        for fr in 0..=last {
            let frame = (fr % n) as u8;
            let t = fr as f32 / fps;
            let p = final_pose(look, *weapon, *anim, frame);
            let r = build_rig(&p, fem);
            for (bone, ang) in frame_angles(&p, &r) {
                let base = rest_ang.iter().find(|(b, _)| *b == bone).map(|(_, a)| *a).unwrap_or(0.0);
                rot.entry(bone.to_string()).or_default().push(format!(
                    "{{\"time\":{},\"angle\":{},\"curve\":\"stepped\"}}",
                    ft(t),
                    f(wrap(ang - base))
                ));
            }
            // rolls and flips turn the whole body around its middle
            rot.entry("hip".into()).or_default().push(format!("{{\"time\":{},\"angle\":{},\"curve\":\"stepped\"}}", ft(t), f(wrap(-p.spin))));
            let (sn, cs) = p.spin.to_radians().sin_cos();
            let (dx, dy) = (r.pelvis.0 - MIDDLE.0, r.pelvis.1 - MIDDLE.1);
            let hips = (MIDDLE.0 + dx * cs - dy * sn, MIDDLE.1 + dx * sn + dy * cs);
            hip.push(format!(
                "{{\"time\":{},\"x\":{},\"y\":{},\"curve\":\"stepped\"}}",
                ft(t),
                f(hips.0 - rest.pelvis.0),
                f(rest.pelvis.1 - hips.1)
            ));
            turns |= p.turn;
            face.push(format!("{{\"time\":{},\"x\":{},\"y\":1,\"curve\":\"stepped\"}}", ft(t), if p.turn { -1 } else { 1 }));
        }
        for (bone, keys) in rot {
            let moved = if bone == "hip" { hip.join(",") } else { String::new() };
            bones.push((bone, keys.join(","), moved));
        }
        let mut body = bones
            .iter()
            .map(|(b, r, t)| {
                let mut parts: Vec<String> = Vec::new();
                if !r.is_empty() {
                    parts.push(format!("\"rotate\":[{}]", r));
                }
                if !t.is_empty() {
                    parts.push(format!("\"translate\":[{}]", t));
                }
                format!("    \"{}\": {{ {} }}", b, parts.join(","))
            })
            .collect::<Vec<_>>()
            .join(",\n");
        if turns {
            body.push_str(&format!(",\n    \"root\": {{ \"scale\":[{}] }}", face.join(",")));
        }
        out.push_str(&format!("  \"{}\": {{\n   \"bones\": {{\n{}\n   }}\n  }}", name, body));
        out.push_str(if i + 1 == list.len() { "\n" } else { ",\n" });
    }
    out.push_str(" }\n");
    out
}

/// Writes the whole Spine project for one body shape.
fn export_body(dir: &str, body: u8, skin_tone: u8, hair_color: u8, top_dye: u8, bottom_dye: u8) -> String {
    let fem = body == 1;
    let name = if fem { "feminine" } else { "masculine" };
    let out_dir = format!("{}/{}", dir, name);
    std::fs::create_dir_all(format!("{}/images", out_dir)).unwrap();

    let mut b = build_parts(body, skin_tone, hair_color, top_dye, bottom_dye);
    for p in &b.parts {
        std::fs::write(
            format!("{}/images/{}.png", out_dir, p.name),
            crate::pixel::png_rgba(p.w, p.h, &p.rgba.clone()),
        )
        .unwrap();
    }
    let (aw, ah, sheet) = pack(&mut b.parts);
    std::fs::write(format!("{}/galebound.png", out_dir), crate::pixel::png_rgba(aw, ah, &sheet)).unwrap();

    // the atlas, so a game engine can read the packed sheet
    let mut atlas = format!(
        "galebound.png\nsize: {},{}\nformat: RGBA8888\nfilter: Nearest,Nearest\nrepeat: none\n",
        aw, ah
    );
    for p in &b.parts {
        atlas.push_str(&format!(
            "{}\n  rotate: false\n  xy: {}, {}\n  size: {}, {}\n  orig: {}, {}\n  offset: 0, 0\n  index: -1\n",
            p.name, p.sx, p.sy, p.w, p.h, p.w, p.h
        ));
    }
    std::fs::write(format!("{}/galebound.atlas", out_dir), atlas).unwrap();

    // the rest pose everything is measured against
    let look = Appearance {
        body,
        hair: 0,
        hair_color,
        face: 0,
        top: 0,
        top_dye,
        bottom: 0,
        bottom_dye,
        shoes: 0,
        skin: skin_tone,
        hat: 0,
        back: 0,
    };
    let rest_pose = final_pose(&look, None, Anim::Idle, 0);
    let rest = build_rig(&rest_pose, fem);
    let rest_ang = frame_angles(&rest_pose, &rest);
    let hip_y = FEET_Y as f32 - rest.pelvis.1;

    let mut json = String::from("{\n");
    json.push_str(&format!(
        "\"skeleton\": {{ \"hash\":\"galebound\", \"spine\":\"3.8.99\", \"x\":-30, \"y\":0, \"width\":60, \"height\":{}, \"images\":\"./images/\", \"audio\":\"\" }},\n",
        FEET_Y
    ));

    // bones
    let bs = bones(fem, hip_y);
    let mut lines = vec!["  { \"name\":\"root\" }".to_string()];
    for bone in &bs {
        let setup = rest_ang.iter().find(|(n, _)| *n == bone.name).map(|(_, a)| *a).unwrap_or(0.0);
        let mut s = format!("  {{ \"name\":\"{}\", \"parent\":\"{}\"", bone.name, bone.parent);
        if bone.x != 0.0 {
            s.push_str(&format!(", \"x\":{}", f(bone.x)));
        }
        if bone.y != 0.0 {
            s.push_str(&format!(", \"y\":{}", f(bone.y)));
        }
        if setup != 0.0 {
            s.push_str(&format!(", \"rotation\":{}", f(setup)));
        }
        if bone.len != 0.0 {
            s.push_str(&format!(", \"length\":{}", f(bone.len)));
        }
        s.push_str(" }");
        lines.push(s);
    }
    json.push_str(&format!("\"bones\": [\n{}\n],\n", lines.join(",\n")));

    // slots
    let dflt: std::collections::HashMap<&str, &str> = b
        .atts
        .iter()
        .filter(|a| a.skin == "default")
        .map(|a| (a.slot, a.part.as_str()))
        .collect();
    let slots = SLOTS
        .iter()
        .map(|(slot, bone)| match dflt.get(slot) {
            Some(p) => format!("  {{ \"name\":\"{}\", \"bone\":\"{}\", \"attachment\":\"{}\" }}", slot, bone, p),
            None => format!("  {{ \"name\":\"{}\", \"bone\":\"{}\" }}", slot, bone),
        })
        .collect::<Vec<_>>()
        .join(",\n");
    json.push_str(&format!("\"slots\": [\n{}\n],\n", slots));

    // skins
    let mut skin_names: Vec<String> = Vec::new();
    for a in &b.atts {
        if !skin_names.contains(&a.skin) {
            skin_names.push(a.skin.clone());
        }
    }
    skin_names.sort();
    skin_names.retain(|s| s != "default");
    skin_names.insert(0, "default".into());
    let mut skin_json: Vec<String> = Vec::new();
    for sk in &skin_names {
        let mut by_slot: Vec<String> = Vec::new();
        for a in b.atts.iter().filter(|a| &a.skin == sk) {
            let p = b.parts.iter().find(|p| p.name == a.part).unwrap();
            let (x, y) = p.offset();
            by_slot.push(format!(
                "    \"{}\": {{ \"{}\": {{ \"x\":{}, \"y\":{}, \"width\":{}, \"height\":{} }} }}",
                a.slot,
                a.part,
                f(x),
                f(y),
                p.w,
                p.h
            ));
        }
        skin_json.push(format!("  {{ \"name\":\"{}\", \"attachments\": {{\n{}\n  }} }}", sk, by_slot.join(",\n")));
    }
    json.push_str(&format!("\"skins\": [\n{}\n],\n", skin_json.join(",\n")));

    json.push_str(&write_animations(&look, fem, &rest, &rest_ang));
    json.push_str("}\n");
    let path = format!("{}/galebound-{}.json", out_dir, name);
    std::fs::write(&path, &json).unwrap();
    format!("{}: {} pictures, sheet {}x{}, {} KB of skeleton", name, b.parts.len(), aw, ah, json.len() / 1024)
}

/// Draws what the game itself makes, so the Spine rig can be held up
/// against it and checked.
fn check_sheet(dir: &str, body: u8, skin_tone: u8, hair_color: u8, top_dye: u8, bottom_dye: u8) {
    let name = if body == 1 { "feminine" } else { "masculine" };
    let look = Appearance { body, hair: 3, hair_color, face: 0, top: 6, top_dye, bottom: 1, bottom_dye, shoes: 0, skin: skin_tone, hat: 0, back: 0 };
    let shots: [(Option<Weapon>, Anim, u8); 6] = [
        (None, Anim::Idle, 0),
        (None, Anim::Run, 2),
        (Some(Weapon::SwordShield), Anim::Battle, 0),
        (Some(Weapon::SwordShield), Anim::Attack(Motion::Jab), 3),
        (Some(Weapon::Greatsword), Anim::Attack(Motion::Slam), 3),
        (Some(Weapon::Bow), Anim::Attack(Motion::Shoot), 3),
    ];
    let (cw, ch) = (SIZE, HEIGHT);
    let w = cw * shots.len() as i32;
    let mut img = vec![0u8; (w * ch * 4) as usize];
    for (i, (wp, a, fr)) in shots.iter().enumerate() {
        let s = render(&look, *wp, *a, *fr);
        for y in 0..ch {
            for x in 0..cw {
                let px = s.get(x, y);
                let k = (((y * w) + i as i32 * cw + x) * 4) as usize;
                img[k..k + 4].copy_from_slice(&px);
            }
        }
    }
    std::fs::write(format!("{}/check-{}.png", dir, name), crate::pixel::png_rgba(w as u32, ch as u32, &img)).unwrap();
}

#[test]
#[ignore]
fn export_spine() {
    let dir = std::env::var("GB_SPINE_OUT").unwrap_or("spine".into());
    let g = |k: &str, d: u8| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
    let (skin, hair, td, bd) = (g("GB_SKIN", 2), g("GB_HAIR_COLOR", 5), g("GB_TOP_DYE", 1), g("GB_BOTTOM_DYE", 4));
    for body in [0u8, 1u8] {
        println!("{}", export_body(&dir, body, skin, hair, td, bd));
        check_sheet(&dir, body, skin, hair, td, bd);
    }
    println!("wrote {}/", dir);
}

