//! # Attack effects, class by class (0.19.0)
//!
//! The painted shape that flashes up when somebody attacks: a Berserker
//! tears a ragged red arc, an Umbral Ninja leaves one hair-thin white line,
//! a Gambler scatters card suits. It always fills the attack's real hitbox,
//! so what you see is what hits.
//!
//! * **`style(class, job)`** picks the look and the colours.
//! * **`paint(...)`** draws one of the 6 frames (0 = just struck,
//!   5 = nearly gone). Everything is drawn by code, once, and then kept.
//!
//! To recolour a class, change its four colours in `style`: hottest,
//! bright, main, dark.

use crate::pixel::{Canvas, Px};
use galebound_core::classes::{AttackKind, ClassId};
use galebound_core::jobs::Job;

type P2 = (f32, f32);

pub const FRAMES: u8 = 6;

/// How a class's strikes look.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Look {
    /// Novice: a plain, slightly wobbly whoosh.
    Whoosh,
    /// Vanguard: a broad polished arc.
    Steel,
    /// Duskblade: two thin cuts that cross.
    Cross,
    /// Stormfist: a spiky impact with sparks flying off.
    Impact,
    /// Windrunner: ribbons of wind.
    Wind,
    /// Aethermancer: a turning rune circle.
    Rune,
    /// Gunslinger: a star of muzzle fire and smoke.
    Muzzle,
    /// Berserker: a heavy, ragged gash.
    Gash,
    /// Paladin: a golden arc with a cross of light.
    Light,
    /// Surge Monk: a loop of lightning.
    Surge,
    /// Warlord: a fan of kicked-up earth.
    Quake,
    /// Umbral Ninja: one line, hair thin.
    Hairline,
    /// Soul Reaper: a hooked sickle trail and loose souls.
    Hook,
    /// Witch Hunter: silver crosses.
    Silver,
    /// Beast Master: claw marks.
    Claws,
    /// Oracle: a constellation.
    Stars,
    /// Gambler: card suits.
    Suits,
    /// Engineer: a cog-shaped blast.
    Cog,
    /// Sniper: a scope ring and a long thin line.
    Scope,
}

/// Which way the effect travels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Shape {
    /// Over the top and down.
    Down,
    /// From the floor to overhead.
    Up,
    /// Straight ahead.
    Ahead,
    /// Along the floor.
    Low,
    /// Straight down, under the feet.
    Below,
    /// All the way round.
    Around,
    /// Shooting something: at the muzzle.
    Shot,
    /// A buff, heal or summon: rising around the body.
    Cast,
}

pub fn shape_of(kind: AttackKind) -> Shape {
    use AttackKind::*;
    match kind {
        LightNeutral | AirNeutral | HeavyDown => Shape::Down,
        HeavyNeutral | AirHeavyNeutral => Shape::Up,
        LightSide | HeavySide | AirSide => Shape::Ahead,
        LightDown => Shape::Low,
        AirDown | AirHeavyDown => Shape::Below,
    }
}

const fn c(r: u8, g: u8, b: u8) -> Px {
    [r, g, b, 255]
}

/// The look, and its four colours: hottest, bright, main, dark.
pub fn style(class: ClassId, job: Option<Job>) -> (Look, [Px; 4]) {
    const HOT: Px = c(255, 255, 255);
    if let Some(j) = job {
        return match j {
            Job::Berserker => (Look::Gash, [c(255, 240, 190), c(255, 150, 60), c(222, 50, 40), c(110, 16, 34)]),
            Job::Paladin => (Look::Light, [HOT, c(255, 240, 160), c(246, 196, 70), c(178, 116, 34)]),
            Job::SurgeMonk => (Look::Surge, [HOT, c(255, 246, 130), c(80, 224, 240), c(30, 110, 190)]),
            Job::Warlord => (Look::Quake, [c(255, 246, 214), c(236, 190, 116), c(184, 124, 66), c(100, 62, 42)]),
            Job::UmbralNinja => (Look::Hairline, [HOT, c(236, 232, 255), c(150, 120, 230), c(50, 30, 90)]),
            Job::SoulReaper => (Look::Hook, [c(230, 255, 240), c(130, 244, 190), c(52, 164, 140), c(26, 58, 76)]),
            Job::WitchHunter => (Look::Silver, [HOT, c(222, 232, 246), c(150, 168, 206), c(104, 44, 76)]),
            Job::BeastMaster => (Look::Claws, [c(255, 250, 220), c(250, 206, 96), c(214, 122, 44), c(104, 54, 30)]),
            Job::Oracle => (Look::Stars, [HOT, c(214, 226, 255), c(134, 140, 250), c(70, 46, 150)]),
            Job::Gambler => (Look::Suits, [HOT, c(255, 224, 128), c(224, 48, 70), c(40, 32, 54)]),
            Job::Engineer => (Look::Cog, [c(255, 250, 210), c(255, 200, 84), c(236, 118, 44), c(86, 74, 88)]),
            Job::Sniper => (Look::Scope, [HOT, c(196, 250, 255), c(84, 206, 236), c(30, 88, 130)]),
        };
    }
    match class {
        ClassId::Novice => (Look::Whoosh, [HOT, c(244, 248, 255), c(204, 218, 236), c(140, 156, 184)]),
        ClassId::Vanguard => (Look::Steel, [HOT, c(226, 238, 255), c(120, 164, 230), c(48, 74, 140)]),
        ClassId::Duskblade => (Look::Cross, [c(255, 240, 255), c(224, 160, 255), c(150, 74, 220), c(62, 24, 104)]),
        ClassId::Stormfist => (Look::Impact, [HOT, c(188, 236, 255), c(70, 160, 255), c(36, 62, 160)]),
        ClassId::Windrunner => (Look::Wind, [HOT, c(216, 255, 220), c(112, 216, 150), c(38, 120, 98)]),
        ClassId::Aethermancer => (Look::Rune, [HOT, c(186, 246, 255), c(96, 178, 255), c(96, 70, 200)]),
        ClassId::Gunslinger => (Look::Muzzle, [HOT, c(255, 236, 130), c(255, 150, 50), c(120, 96, 100)]),
    }
}

/// A steady pseudo-random number, 0..1, for spot (a, b).
fn noise(a: i32, b: i32) -> f32 {
    let mut h = (a.wrapping_mul(374_761_393)).wrapping_add(b.wrapping_mul(668_265_263)) as u32;
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    ((h ^ (h >> 16)) & 0xffff) as f32 / 65535.0
}

/// An arc to paint: centre and radii in pixels, start and end angle
/// (degrees, 0 = ahead, 90 = down).
#[derive(Clone, Copy)]
struct Arc {
    o: P2,
    r: P2,
    a0: f32,
    a1: f32,
}

impl Arc {
    fn new(shape: Shape, w: f32, h: f32) -> Arc {
        // the hitbox is w x h in the middle of the canvas, which is bigger
        let (cx, cy) = (canvas_size(w) as f32 * 0.5, canvas_size(h) as f32 * 0.5);
        let (o, r, a0, a1) = match shape {
            Shape::Down => ((cx - w * 0.38, cy), (w * 0.88, h * 0.56), -112.0, 72.0),
            Shape::Up => ((cx - w * 0.38, cy), (w * 0.88, h * 0.56), 80.0, -112.0),
            Shape::Ahead => ((cx - w * 0.55, cy), (w * 1.05, h * 0.5), -62.0, 62.0),
            Shape::Low => ((cx - w * 0.5, cy - h * 0.25), (w, h * 0.75), 96.0, -14.0),
            Shape::Below => ((cx, cy - h * 0.45), (w * 0.52, h * 0.95), -10.0, 172.0),
            _ => ((cx, cy), (w * 0.5, h * 0.5), -180.0, 180.0),
        };
        Arc { o, r, a0, a1 }
    }
    fn at(&self, f: f32, k: f32) -> P2 {
        let a = (self.a0 + (self.a1 - self.a0) * f).to_radians();
        (self.o.0 + a.cos() * self.r.0 * k, self.o.1 + a.sin() * self.r.1 * k)
    }
}

/// How a crescent is painted.
#[derive(Clone, Copy)]
struct Brush {
    /// Thickness, as a share of the radius.
    thick: f32,
    /// How ragged the edges are (0 = clean).
    rough: f32,
    /// Shrinks the whole arc (for several arcs side by side).
    size: f32,
}

/// Paints a crescent: hottest along the leading edge, darker inside, thin at
/// both ends. As `t` goes 0 to 1 it sweeps in, then wears away from the tail.
fn crescent(cv: &mut Canvas, arc: &Arc, b: Brush, pal: &[Px; 4], t: f32) {
    let head = (0.45 + t * 2.2).min(1.0);
    let tail = ((t - 0.25) / 0.75).max(0.0);
    let span = arc.a1 - arc.a0;
    for y in 0..cv.h {
        for x in 0..cv.w {
            let (dx, dy) = ((x as f32 + 0.5 - arc.o.0) / arc.r.0 / b.size, (y as f32 + 0.5 - arc.o.1) / arc.r.1 / b.size);
            let rho = (dx * dx + dy * dy).sqrt();
            if !(0.2..1.1).contains(&rho) {
                continue;
            }
            let mut a = dy.atan2(dx).to_degrees();
            // measure the angle from the arc's start, the way it sweeps
            a = (a - arc.a0) * span.signum();
            let f = a.rem_euclid(360.0) / span.abs();
            if f > head || f < tail * 0.9 {
                continue;
            }
            // widest two thirds of the way along
            let along = ((f - tail * 0.9) / (head - tail * 0.9)).clamp(0.0, 1.0);
            let belly = (along.powf(1.3) * std::f32::consts::PI).sin().max(0.0).powf(0.7);
            let wobble = if b.rough > 0.0 { (noise((f * 26.0) as i32, 7) - 0.4) * b.rough } else { 0.0 };
            let thick = b.thick * belly * (1.0 - t * 0.55) * (1.0 + wobble);
            let depth = (1.0 - rho) / thick.max(0.001);
            if !(0.0..1.0).contains(&depth) {
                continue;
            }
            // wearing away: holes open from the inside out
            if t > 0.45 && noise(x / 2, y / 2) < (t - 0.45) * 1.5 * (0.35 + depth) {
                continue;
            }
            let shade = depth + t * 0.35;
            let col = if shade < 0.22 { pal[0] } else if shade < 0.5 { pal[1] } else if shade < 0.8 { pal[2] } else { pal[3] };
            cv.set(x, y, col);
        }
    }
}

/// A many-pointed star, hot in the middle.
fn star(cv: &mut Canvas, o: P2, r: f32, points: i32, turn: f32, pal: &[Px; 4], t: f32, squash: f32) {
    let grow = 0.55 + 0.45 * (t * 2.5).min(1.0);
    for (size, col) in [(1.0, pal[3]), (0.86, pal[2]), (0.62, pal[1]), (0.4, pal[0])] {
        // the middle goes out first
        let hollow = (t - 0.35).max(0.0) * 1.4;
        let mut pts = Vec::new();
        for i in 0..points * 2 {
            let a = turn + i as f32 * std::f32::consts::PI / points as f32;
            let long = if i % 2 == 0 { 0.78 + 0.32 * noise(i, points) } else { 0.42 };
            let k = r * grow * size * long * (1.0 - t * 0.25);
            pts.push((o.0 + a.cos() * k, o.1 + a.sin() * k * squash));
        }
        cv.poly(&pts, col);
        if hollow > 0.0 && size < 0.5 {
            erase(cv, o, r * hollow, squash);
        }
    }
}

fn erase(cv: &mut Canvas, o: P2, r: f32, squash: f32) {
    for y in 0..cv.h {
        for x in 0..cv.w {
            let (dx, dy) = (x as f32 + 0.5 - o.0, (y as f32 + 0.5 - o.1) / squash);
            if dx * dx + dy * dy < r * r {
                cv.px[(y * cv.w + x) as usize] = [0, 0, 0, 0];
            }
        }
    }
}

/// A thin ring.
fn ring(cv: &mut Canvas, o: P2, rx: f32, ry: f32, w: f32, col: Px, gaps: i32) {
    let n = ((rx + ry) * 3.2) as i32;
    for i in 0..n {
        let f = i as f32 / n as f32;
        if gaps > 0 && (f * gaps as f32).fract() > 0.72 {
            continue;
        }
        let a = f * std::f32::consts::TAU;
        cv.disc(o.0 + a.cos() * rx, o.1 + a.sin() * ry, w, col);
    }
}

/// Small shapes thrown outward: `each(canvas, spot, index, size)`.
fn scatter(cv: &mut Canvas, o: P2, r: P2, n: i32, t: f32, seed: i32, mut each: impl FnMut(&mut Canvas, P2, i32, f32)) {
    for i in 0..n {
        let a = (i as f32 + noise(i, seed)) / n as f32 * std::f32::consts::TAU;
        let far = (0.45 + 0.6 * noise(i, seed + 1)) * (0.45 + t * 0.7);
        let p = (o.0 + a.cos() * r.0 * far, o.1 + a.sin() * r.1 * far);
        each(cv, p, i, 1.0 - t * 0.7);
    }
}

fn spark(cv: &mut Canvas, p: P2, s: f32, col: Px, hot: Px) {
    let r = (3.4 * s).max(1.0);
    cv.linef((p.0 - r, p.1), (p.0 + r, p.1), col);
    cv.linef((p.0, p.1 - r), (p.0, p.1 + r), col);
    cv.disc(p.0, p.1, 1.0, hot);
}

fn cross(cv: &mut Canvas, p: P2, s: f32, pal: &[Px; 4]) {
    for (g, col) in [(1.0, pal[3]), (0.0, pal[0])] {
        cv.capsule((p.0, p.1 - 5.0 * s), (p.0, p.1 + 6.5 * s), 1.8 * s + g * 2.0, col);
        cv.capsule((p.0 - 4.0 * s, p.1 - 1.5 * s), (p.0 + 4.0 * s, p.1 - 1.5 * s), 1.8 * s + g * 2.0, col);
    }
}

/// Hearts, spades, diamonds, clubs.
fn suit(cv: &mut Canvas, p: P2, which: i32, s: f32, pal: &[Px; 4]) {
    let (x, y) = p;
    let r = 3.0 * s;
    let red = which % 2 == 0;
    for (g, col) in [(1.3, pal[0]), (0.0, if red { pal[2] } else { pal[3] })] {
        match which % 4 {
            0 => {
                cv.disc(x - r * 0.62, y - r * 0.4, r * 0.78 + g, col);
                cv.disc(x + r * 0.62, y - r * 0.4, r * 0.78 + g, col);
                cv.poly(&[(x - r * 1.35 - g, y), (x + r * 1.35 + g, y), (x, y + r * 1.6 + g)], col);
            }
            1 => {
                cv.disc(x - r * 0.62, y + r * 0.3, r * 0.75 + g, col);
                cv.disc(x + r * 0.62, y + r * 0.3, r * 0.75 + g, col);
                cv.poly(&[(x - r * 1.3 - g, y + r * 0.1), (x + r * 1.3 + g, y + r * 0.1), (x, y - r * 1.6 - g)], col);
                cv.capsule((x, y), (x, y + r * 1.6), 1.4 + g, col);
            }
            2 => cv.poly(&[(x, y - r * 1.6 - g), (x + r * 1.15 + g, y), (x, y + r * 1.6 + g), (x - r * 1.15 - g, y)], col),
            _ => {
                cv.disc(x, y - r * 0.7, r * 0.72 + g, col);
                cv.disc(x - r * 0.75, y + r * 0.35, r * 0.72 + g, col);
                cv.disc(x + r * 0.75, y + r * 0.35, r * 0.72 + g, col);
                cv.capsule((x, y), (x, y + r * 1.6), 1.4 + g, col);
            }
        }
    }
}

/// A jagged bolt between two points.
fn bolt(cv: &mut Canvas, a: P2, b: P2, seed: i32, w: f32, pal: &[Px; 4]) {
    let n = 5;
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len = (dx * dx + dy * dy).sqrt().max(1.0);
    let pt = |i: i32| {
        let f = i as f32 / n as f32;
        let j = if i == 0 || i == n { 0.0 } else { (noise(i, seed) - 0.5) * len * 0.34 };
        (a.0 + dx * f - dy / len * j, a.1 + dy * f + dx / len * j)
    };
    for (g, col) in [(2.0, pal[2]), (0.0, pal[0])] {
        for i in 0..n {
            cv.capsule(pt(i), pt(i + 1), w + g, col);
        }
    }
}

/// A cog: a disc with teeth and a hole.
fn cog(cv: &mut Canvas, o: P2, r: f32, turn: f32, pal: &[Px; 4]) {
    for (g, col) in [(1.6, pal[3]), (0.0, pal[1])] {
        for i in 0..8 {
            let a = turn + i as f32 * std::f32::consts::TAU / 8.0;
            cv.capsule(o, (o.0 + a.cos() * r, o.1 + a.sin() * r), r * 0.3 + g, col);
        }
        cv.disc(o.0, o.1, r * 0.76 + g * 0.5, col);
    }
    erase(cv, o, r * 0.42, 1.0);
}

/// Canvas size for a hitbox side of `v` pixels: room for bits flying off.
fn canvas_size(v: f32) -> i32 {
    (v * 1.5) as i32 + 24
}

/// One frame. `w` and `h` are the hitbox in sprite pixels, `big` marks heavy
/// attacks and abilities, `tint` is an ability's own colour.
pub fn paint(look: Look, pal: &[Px; 4], shape: Shape, w: f32, h: f32, frame: u8, big: bool, tint: Option<Px>) -> Canvas {
    let mut cv = Canvas::new(canvas_size(w), canvas_size(h));
    let t = frame as f32 / FRAMES as f32;
    let mid = (cv.w as f32 * 0.5, cv.h as f32 * 0.5);
    let arc = Arc::new(shape, w, h);
    let seed = shape as i32 * 13 + 3;
    // where the strike lands
    let hit = match shape {
        Shape::Up => (mid.0 + w * 0.1, mid.1 - h * 0.25),
        Shape::Low => (mid.0 + w * 0.2, mid.1 + h * 0.2),
        Shape::Below => (mid.0, mid.1 + h * 0.2),
        Shape::Around | Shape::Cast | Shape::Shot => mid,
        _ => (mid.0 + w * 0.2, mid.1),
    };
    let r = (w * 0.5, h * 0.5);
    let short = r.0.min(r.1);
    let k = if big { 1.25 } else { 1.0 };
    // an ability adds its own colour as a second, wider sweep behind
    if let (Some(col), false) = (tint, matches!(shape, Shape::Shot | Shape::Cast)) {
        let p2 = [col, col, crate::pixel::shadow(col, 0.25), crate::pixel::shadow(col, 0.5)];
        crescent(&mut cv, &arc, Brush { thick: 0.3, rough: 0.6, size: 1.08 }, &p2, t);
    }
    if shape == Shape::Cast {
        cast(&mut cv, look, pal, tint.unwrap_or(pal[1]), mid, r, t, seed);
        return cv;
    }
    if shape == Shape::Shot {
        shot(&mut cv, look, pal, mid, r, t, seed, k);
        return cv;
    }
    let sweep = |thick: f32, rough: f32, size: f32| Brush { thick: thick * k, rough, size };
    match look {
        Look::Whoosh => crescent(&mut cv, &arc, sweep(0.3, 0.5, 0.95), pal, t),
        Look::Steel => {
            crescent(&mut cv, &arc, sweep(0.46, 0.0, 1.0), pal, t);
            if (0.1..0.6).contains(&t) {
                let p = arc.at(0.62, 0.97);
                spark(&mut cv, p, 2.4 * (1.0 - t), pal[1], pal[0]);
            }
        }
        Look::Cross => {
            crescent(&mut cv, &arc, sweep(0.2, 0.0, 1.0), pal, t);
            let other = if shape == Shape::Around {
                Arc { a0: 0.0, a1: 360.0, ..arc }
            } else {
                Arc { a0: arc.a1, a1: arc.a0, o: (arc.o.0 + w * 0.06, arc.o.1), ..arc }
            };
            crescent(&mut cv, &other, sweep(0.2, 0.0, 0.8), pal, (t - 0.12).max(0.0));
            scatter(&mut cv, hit, r, 5, t, seed, |c, p, _, s| c.disc(p.0, p.1, 2.2 * s, pal[3]));
        }
        Look::Impact => {
            let o = if shape == Shape::Around { mid } else { hit };
            star(&mut cv, o, short * 0.95 * k.min(1.1), 7, 0.3, pal, t, 1.0);
            if shape == Shape::Around {
                ring(&mut cv, mid, r.0 * (0.6 + t * 0.4), r.1 * (0.6 + t * 0.4), 1.4, pal[1], 6);
            }
            for i in 0..if big { 4 } else { 2 } {
                let a = -0.9 + i as f32 * 0.62;
                let (d, e) = (short * (0.5 + t * 0.4), short * (1.0 + t * 0.45));
                bolt(&mut cv, (o.0 + a.cos() * d, o.1 + a.sin() * d), (o.0 + a.cos() * e, o.1 + a.sin() * e), i + frame as i32, 1.2, pal);
            }
        }
        Look::Wind => {
            for (i, size) in [1.0f32, 0.82, 0.62].iter().enumerate() {
                let shifted = Arc { a0: arc.a0 - 12.0 * i as f32, a1: arc.a1 + 14.0 * i as f32, ..arc };
                crescent(&mut cv, &shifted, sweep(0.12, 0.0, *size), pal, (t + i as f32 * 0.06).min(1.0));
            }
            // leaves caught in it
            scatter(&mut cv, hit, r, 4, t, seed, |c, p, i, s| c.ellipse(p.0, p.1, 2.6 * s, 1.4 * s, pal[2 + i as usize % 2]));
        }
        Look::Rune => {
            let o = if shape == Shape::Around { mid } else { hit };
            let g = short * (0.6 + 0.35 * (t * 2.0).min(1.0));
            rune_circle(&mut cv, o, g, g, t, frame, pal);
        }
        Look::Muzzle => {
            crescent(&mut cv, &arc, sweep(0.22, 0.4, 0.95), pal, t);
            star(&mut cv, hit, short * 0.5, 5, 0.0, pal, t, 1.0);
        }
        Look::Gash => {
            crescent(&mut cv, &arc, sweep(0.6, 1.3, 1.04), pal, t);
            scatter(&mut cv, hit, (r.0 * 1.2, r.1 * 1.2), if big { 9 } else { 5 }, t, seed, |c, p, i, s| {
                c.poly(&[(p.0 - 2.5 * s, p.1 + 2.0 * s), (p.0 + 3.5 * s, p.1), (p.0 - s, p.1 - 2.5 * s)], pal[1 + i as usize % 2])
            });
        }
        Look::Light => {
            crescent(&mut cv, &arc, sweep(0.4, 0.0, 1.0), pal, t);
            if t < 0.8 {
                cross(&mut cv, hit, short / 11.0 * (0.7 + t * 0.5), pal);
            }
            scatter(&mut cv, hit, r, 5, t, seed, |c, p, _, s| spark(c, p, 0.8 * s, pal[2], pal[0]));
        }
        Look::Surge => {
            // a loop of lightning along the sweep
            let head = (0.4 + t * 2.0).min(1.0);
            let tail = (t * 1.2 - 0.3).max(0.0);
            for lap in 0..2 {
                let size = 0.95 - lap as f32 * 0.24;
                for i in 0..6 {
                    let (f0, f1) = (i as f32 / 6.0, (i + 1) as f32 / 6.0);
                    if f0 >= tail && f1 <= head + 0.05 {
                        bolt(&mut cv, arc.at(f0, size), arc.at(f1, size), i + lap * 9 + frame as i32 * 5, (1.8 - t) * k, pal);
                    }
                }
            }
            scatter(&mut cv, hit, r, 5, t, seed, |c, p, _, s| spark(c, p, s, pal[1], pal[0]));
        }
        Look::Quake => {
            crescent(&mut cv, &arc, sweep(0.34, 0.9, 0.94), pal, t);
            // lumps of earth and puffs of dust
            scatter(&mut cv, hit, (r.0 * 1.15, r.1 * 1.1), if big { 12 } else { 7 }, t, seed, |c, p, i, s| {
                if i % 3 == 0 {
                    let q = (3.4 * s).max(1.0);
                    c.poly(&[(p.0 - q, p.1 + q * 0.4), (p.0 - q * 0.3, p.1 - q), (p.0 + q, p.1 - q * 0.2), (p.0 + q * 0.5, p.1 + q)], pal[3]);
                } else {
                    c.disc(p.0, p.1, 4.4 * s, pal[2]);
                    c.disc(p.0 - 0.8, p.1 - 0.8, 2.8 * s, pal[1]);
                }
            });
        }
        Look::Hairline => {
            crescent(&mut cv, &arc, Brush { thick: 0.1 * k, rough: 0.0, size: 1.04 }, &[pal[0], pal[0], pal[1], pal[2]], t * 0.8);
            // the cut itself, straight through
            if shape != Shape::Around && t < 0.7 {
                let long = 0.62 + t * 0.2;
                let tilt = match shape { Shape::Up => -0.7, Shape::Below => 1.3, Shape::Down => 0.45, _ => -0.06 };
                let (dx, dy) = (f32::cos(tilt) * w * long, f32::sin(tilt) * h * long);
                let thin = (2.0 - t * 2.4).max(0.6);
                cv.taper((hit.0 - dx, hit.1 - dy), (hit.0 + dx, hit.1 + dy), thin + 2.0, 0.6, pal[2]);
                cv.taper((hit.0 - dx, hit.1 - dy), (hit.0 + dx, hit.1 + dy), thin, 0.6, pal[0]);
            }
        }
        Look::Hook => {
            crescent(&mut cv, &arc, sweep(0.3, 0.0, 1.0), pal, t);
            // the barb at the end of the sickle's path
            let (tip, back) = (arc.at((0.45 + t * 2.2).min(1.0), 0.95), arc.at((0.3 + t * 2.2).min(0.85), 0.6));
            cv.taper(tip, back, 4.0 * (1.0 - t), 0.8, pal[1]);
            // loose souls: a round head and a wisp of tail
            scatter(&mut cv, (hit.0, hit.1 - h * 0.12 * t), r, 4, t, seed, |c, p, _, s| {
                c.taper(p, (p.0 - 6.0 * s, p.1 + 7.0 * s), 4.0 * s, 0.8, pal[2]);
                c.disc(p.0, p.1, 3.0 * s, pal[1]);
                c.disc(p.0 + 0.8, p.1, 0.8, pal[3]);
            });
        }
        Look::Silver => {
            crescent(&mut cv, &arc, sweep(0.18, 0.0, 0.95), pal, t);
            if t < 0.85 {
                cross(&mut cv, hit, short / 14.0 * (1.1 - t * 0.5), pal);
            }
        }
        Look::Claws => {
            // three slashes side by side
            for i in 0..3 {
                let size = 1.04 - i as f32 * 0.24;
                crescent(&mut cv, &arc, Brush { thick: 0.17 * k, rough: 0.5, size }, pal, (t + i as f32 * 0.05).min(1.0));
            }
        }
        Look::Stars => constellation(&mut cv, hit, r, t, seed, pal, if big { 8 } else { 6 }),
        Look::Suits => {
            crescent(&mut cv, &arc, sweep(0.16, 0.0, 0.95), pal, t);
            scatter(&mut cv, hit, r, if big { 7 } else { 4 }, t, seed, |c, p, i, s| suit(c, p, i, 1.25 * s + 0.2, pal));
        }
        Look::Cog => {
            let o = if shape == Shape::Around { mid } else { hit };
            star(&mut cv, o, short * k.min(1.1), 9, 0.2, pal, t, 1.0);
            if t < 0.75 {
                cog(&mut cv, o, short * (0.42 + t * 0.3), t * 2.5, pal);
            }
        }
        Look::Scope => {
            crescent(&mut cv, &arc, sweep(0.14, 0.0, 1.0), pal, t);
            scope(&mut cv, hit, short * (0.75 - t * 0.35), pal);
        }
    }
    cv
}

fn rune_circle(cv: &mut Canvas, o: P2, rx: f32, ry: f32, t: f32, frame: u8, pal: &[Px; 4]) {
    let gaps = if t > 0.5 { 9 } else { 0 };
    ring(cv, o, rx, ry, 1.5, pal[2], gaps);
    ring(cv, o, rx * 0.74, ry * 0.74, 0.9, pal[1], gaps);
    // two triangles turning opposite ways
    for (turn, col) in [(t * 1.6, pal[1]), (-t * 1.6 + 1.05, pal[2])] {
        let p = |i: i32| {
            let a = turn + i as f32 * std::f32::consts::TAU / 3.0;
            (o.0 + a.cos() * rx * 0.74, o.1 + a.sin() * ry * 0.74)
        };
        for i in 0..3 {
            if t < 0.7 || i as u8 != frame % 3 {
                cv.linef(p(i), p(i + 1), col);
            }
        }
    }
    for i in 0..6 {
        let a = -t * 1.2 + i as f32 * std::f32::consts::TAU / 6.0;
        let q = (o.0 + a.cos() * rx * 0.88, o.1 + a.sin() * ry * 0.88);
        cv.disc(q.0, q.1, 1.6 - t, pal[0]);
    }
    cv.disc(o.0, o.1, 3.6 * (1.0 - t), pal[0]);
}

fn constellation(cv: &mut Canvas, o: P2, r: P2, t: f32, seed: i32, pal: &[Px; 4], n: i32) {
    let p = |i: i32| {
        let a = i as f32 * 2.4 + seed as f32;
        let d = (0.35 + 0.6 * noise(i, seed)) * (0.75 + t * 0.35);
        (o.0 + a.cos() * r.0 * d, o.1 + a.sin() * r.1 * d)
    };
    let lit = ((0.4 + t * 2.5) * n as f32) as i32;
    if t < 0.75 {
        for i in 1..n.min(lit) {
            cv.linef(p(i - 1), p(i), pal[2]);
        }
    }
    for i in 0..n.min(lit) {
        let q = p(i);
        let s = (1.5 + noise(i, 5)) * (1.0 - t * 0.6);
        cv.disc(q.0, q.1, 3.0 * s * 0.8, pal[3]);
        spark(cv, q, s * 1.1, pal[1], pal[0]);
        cv.disc(q.0, q.1, 1.1 * s * 0.8, pal[0]);
    }
}

fn scope(cv: &mut Canvas, o: P2, r: f32, pal: &[Px; 4]) {
    ring(cv, o, r, r, 1.0, pal[2], 0);
    for (dx, dy) in [(1.0f32, 0.0f32), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
        cv.linef((o.0 + dx * r * 0.45, o.1 + dy * r * 0.45), (o.0 + dx * r * 1.35, o.1 + dy * r * 1.35), pal[1]);
    }
    cv.disc(o.0, o.1, 1.2, pal[0]);
}

/// At the muzzle, the bowstring or the palm when something is fired.
#[allow(clippy::too_many_arguments)]
fn shot(cv: &mut Canvas, look: Look, pal: &[Px; 4], o: P2, r: P2, t: f32, seed: i32, k: f32) {
    let short = r.0.min(r.1) * k.min(1.15);
    let smoke = |cv: &mut Canvas, n: i32, col: Px, light: Px| {
        scatter(cv, (o.0 - short * 0.2, o.1 - short * 0.4 * t), (short * 0.9, short * 0.7), n, t, seed, |c, p, _, s| {
            c.disc(p.0, p.1, 5.0 * s + 1.0, col);
            c.disc(p.0 - 1.0, p.1 - 1.0, 3.4 * s, light);
        })
    };
    match look {
        Look::Muzzle => {
            if t > 0.2 {
                smoke(cv, 5, pal[3], [186, 170, 172, 255]);
            }
            if t < 0.6 {
                star(cv, o, short * 0.9, 5, 0.0, pal, t, 0.9);
            }
        }
        Look::Cog => {
            smoke(cv, 7, pal[3], [150, 138, 150, 255]);
            if t < 0.7 {
                star(cv, o, short * 1.1, 9, 0.2, pal, t, 1.0);
                cog(cv, o, short * (0.45 + t * 0.4), t * 2.5, pal);
            }
        }
        Look::Scope => {
            // a ring of pressed air and a long thin flash
            let g = 0.4 + t * 0.7;
            ring(cv, o, short * 0.3 * g, short * g, 1.3, pal[1], if t > 0.5 { 7 } else { 0 });
            ring(cv, (o.0 + short * 0.5, o.1), short * 0.18 * g, short * 0.62 * g, 1.0, pal[2], 0);
            cv.taper((o.0 - short * 0.3, o.1), (o.0 + short * 1.5, o.1), 5.0 * (1.0 - t), 0.6, pal[0]);
        }
        Look::Silver => {
            cv.taper((o.0 - short * 0.4, o.1), (o.0 + short * 1.2, o.1), 3.4 * (1.0 - t), 0.6, pal[1]);
            if t < 0.85 {
                cross(cv, o, short / 10.0 * (1.0 - t * 0.4), pal);
            }
        }
        Look::Wind => {
            for i in 0..3 {
                let x = o.0 + (i as f32 - 0.6) * short * (0.35 + t * 0.4);
                let g = short * (0.75 - i as f32 * 0.17) * (0.6 + t * 0.6);
                ring(cv, (x, o.1), g * 0.3, g, 1.2 - t * 0.6, pal[1 + (i as usize + 1) % 2], if t > 0.45 { 5 } else { 0 });
            }
        }
        Look::Claws => {
            for i in 0..3 {
                let y = o.1 + (i as f32 - 1.0) * short * 0.5;
                let x = o.0 + t * short * 0.6 - (i as f32 - 1.0).abs() * 5.0;
                cv.taper((x + short * 0.7, y), (x - short * (0.8 - t * 0.5), y - 3.0), 5.5 * (1.0 - t * 0.7), 0.8, pal[3]);
                cv.taper((x + short * 0.65, y), (x - short * (0.7 - t * 0.5), y - 2.5), 3.4 * (1.0 - t * 0.7), 0.8, pal[1]);
            }
        }
        Look::Rune => rune_circle(cv, o, short * 0.42 * (0.7 + t * 0.4), short * (0.7 + t * 0.4), t, (t * 6.0) as u8, pal),
        Look::Stars => constellation(cv, o, (short, short), t, seed, pal, 5),
        Look::Suits => scatter(cv, (o.0 + t * short * 0.5, o.1), (short, short), 4, t, seed, |c, p, i, s| suit(c, p, i, 1.3 * s + 0.2, pal)),
        Look::Impact | Look::Surge => {
            star(cv, o, short * 0.8, 6, 0.3, pal, t, 1.0);
            bolt(cv, o, (o.0 + short * 1.2, o.1 - short * 0.4), (t * 6.0) as i32, 1.4, pal);
        }
        // thrown blades: thin lines flicked forward
        _ => {
            for i in 0..3 {
                let y = o.1 + (i as f32 - 1.0) * short * 0.4;
                let x = o.0 + t * short * 0.8;
                cv.taper((x + short * 0.6, y), (x - short * 0.6, y), (3.4 * (1.0 - t)).max(1.4), 1.0, pal[1 + i as usize % 2]);
            }
        }
    }
}

/// A buff, heal or summon: a circle on the floor and the class's own signs
/// rising out of it.
#[allow(clippy::too_many_arguments)]
fn cast(cv: &mut Canvas, look: Look, pal: &[Px; 4], tint: Px, o: P2, r: P2, t: f32, seed: i32) {
    let floor = (o.0, o.1 + r.1 * 0.82);
    let g = 0.45 + 0.55 * (t * 2.2).min(1.0);
    ring(cv, floor, r.0 * g, r.1 * 0.24 * g, 1.6 - t, tint, if t > 0.5 { 11 } else { 0 });
    ring(cv, floor, r.0 * 0.72 * g, r.1 * 0.17 * g, 1.0, pal[1], if t > 0.4 { 7 } else { 0 });
    for i in 0..9 {
        let x = o.0 + (i as f32 / 8.0 - 0.5) * r.0 * 1.7;
        let start = noise(i, seed) * 0.35;
        let up = ((t - start) / 0.65).clamp(0.0, 1.0);
        if up <= 0.0 || up >= 1.0 {
            continue;
        }
        let y = floor.1 - up * r.1 * 1.7;
        let s = 1.0 - up * 0.6;
        // a streak of light under each sign
        cv.taper((x, y), (x, y + r.1 * 0.45 * s), 2.6 * s, 0.6, tint);
        match look {
            Look::Suits => suit(cv, (x, y), i, s, pal),
            Look::Light | Look::Silver => {
                if i % 2 == 0 {
                    cross(cv, (x, y), 0.8 * s, pal)
                } else {
                    spark(cv, (x, y), s, pal[1], pal[0])
                }
            }
            Look::Cog if i % 2 == 0 => cog(cv, (x, y), 5.5 * s, up * 3.0, pal),
            Look::Gash => cv.poly(&[(x - 3.5 * s, y + 3.0 * s), (x, y - 6.0 * s), (x + 3.5 * s, y + 3.0 * s)], pal[1 + i as usize % 2]),
            Look::Claws => cv.taper((x - 3.0 * s, y - 5.0 * s), (x + 2.0 * s, y + 5.0 * s), 3.0 * s, 0.8, pal[1]),
            Look::Wind => cv.ellipse(x, y, 3.6 * s, 1.8 * s, pal[1 + i as usize % 2]),
            Look::Hook | Look::Cross | Look::Hairline => {
                cv.disc(x, y, 4.0 * s, pal[3]);
                cv.disc(x, y, 2.4 * s, pal[2]);
            }
            Look::Surge | Look::Impact => bolt(cv, (x, y - 5.0 * s), (x + 1.0, y + 7.0 * s), i + (t * 6.0) as i32, 1.2, pal),
            _ => spark(cv, (x, y), 1.4 * s, pal[1], pal[0]),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use galebound_core::classes::EVERY_CLASS;
    use galebound_core::jobs::ALL_JOBS;

    fn everyone() -> Vec<(ClassId, Option<Job>)> {
        EVERY_CLASS.iter().map(|&c| (c, None)).chain(ALL_JOBS.iter().map(|&j| (j.info().base, Some(j)))).collect()
    }
    const SHAPES: [Shape; 8] = [Shape::Down, Shape::Up, Shape::Ahead, Shape::Low, Shape::Below, Shape::Around, Shape::Shot, Shape::Cast];

    /// Every class has its own look and colours, and every frame of every
    /// effect draws something.
    #[test]
    fn every_class_has_its_own_effects() {
        let mut seen = std::collections::HashSet::new();
        for (class, job) in everyone() {
            let (look, pal) = style(class, job);
            assert!(seen.insert(look), "{:?} {:?} shares its look with another class", class, job);
            for shape in SHAPES {
                for f in 0..FRAMES {
                    let c = paint(look, &pal, shape, 60.0, 44.0, f, f % 2 == 0, None);
                    let n = c.px.iter().filter(|p| p[3] > 0).count();
                    assert!(n > 12, "{:?} {:?} frame {} is empty ({} pixels)", look, shape, f, n);
                }
            }
        }
    }

    /// Draws every class's effects into effects_preview.png: one row per
    /// class, one group of frames per direction (run it with preview-moves.bat).
    #[test]
    #[ignore]
    fn effects_preview() {
        let path = std::env::var("GB_EFFECTS").unwrap_or("effects_preview.png".into());
        let (cw, ch) = (112, 92);
        let picks = [0u8, 2, 4];
        let all = everyone();
        let (w, h) = (cw * (SHAPES.len() * picks.len()) as i32, ch * all.len() as i32);
        let mut out = Canvas::new(w, h);
        out.rect(0, 0, w, h, [96, 124, 150, 255]);
        for (row, &(class, job)) in all.iter().enumerate() {
            let (look, pal) = style(class, job);
            for (si, &shape) in SHAPES.iter().enumerate() {
                for (fi, &f) in picks.iter().enumerate() {
                    let (hw, hh) = if shape == Shape::Shot { (34.0, 34.0) } else { (54.0, 42.0) };
                    let c = paint(look, &pal, shape, hw, hh, f, si % 2 == 1, None);
                    let x = (si * picks.len() + fi) as i32 * cw + (cw - c.w) / 2;
                    out.draw(&c, x, row as i32 * ch + (ch - c.h) / 2);
                }
            }
        }
        std::fs::write(&path, crate::pixel::png_rgba(w as u32, h as u32, &out.px.iter().flatten().copied().collect::<Vec<u8>>())).unwrap();
    }
}
