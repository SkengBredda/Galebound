//! # Class outfits (0.20.0)
//!
//! One full outfit for each of the 18 classes you can become. (A Novice
//! wears the Adventurer's Garb.) An outfit is a `top` in the character's
//! look, from `CLASS_TOPS_FROM` on, and it covers everything: body, arms,
//! legs, boots, cape and headgear.
//!
//! Every outfit is drawn in layers, one function each, from back to front:
//!
//! | Function | What it draws |
//! |---|---|
//! | `behind` | capes, packs, banners, halos |
//! | `leg` | trousers and boots, on each leg |
//! | `chest` | the body |
//! | `hem` | coat tails, skirts and sashes, over the legs |
//! | `arm` | sleeves, shoulders and gloves, on each arm |
//! | `head` | hats, circlets, goggles, over the hair |
//! | `mask` | anything worn over the face |
//!
//! Colours: `m` is the main cloth (Top Dye), `s` the second cloth (Bottom
//! Dye). Each class has its own two dyes, listed in
//! `core/src/appearance.rs` (`CLASS_DYES`). Metal, leather and trim are fixed.
//!
//! Places on the body are measured from the hips: `r.tw(x, y)` is x forward
//! and y up, and the neck is at y 15. On the head, `(0, 0)` is the middle of
//! the face, x is forward and y is **down**; the brow is at about -4 and the
//! top of the hair at about -10.

use super::*;
use galebound_core::appearance::CLASS_TOPS_FROM;
use galebound_core::classes::ClassId::{self, *};
use galebound_core::jobs::Job::{self, *};

const STEEL: Px = [178, 192, 218, 255];
const GOLD: Px = [246, 188, 76, 255];
const LEATHER: Px = [138, 84, 58, 255];
const BONE: Px = [240, 230, 208, 255];
const WHITE: Px = [250, 248, 255, 255];
const RED: Px = [222, 56, 72, 255];
const NIGHT: Px = [52, 44, 72, 255];

/// Whose outfit this look is wearing, if any.
pub fn worn(look: &Appearance) -> Option<(ClassId, Option<Job>)> {
    look.top.checked_sub(CLASS_TOPS_FROM).and_then(|i| galebound_core::appearance::class_of_outfit(i as usize))
}

/// Everything a layer needs to know.
pub struct Fit<'a> {
    pub who: (ClassId, Option<Job>),
    m: Px,
    s: Px,
    skin: Px,
    r: &'a Rig,
    /// How far cloth streams back, and how far it lifts.
    tr: f32,
    lf: f32,
}

impl<'a> Fit<'a> {
    pub fn of(look: &Appearance, pal: &Pal, r: &'a Rig, p: &Pose) -> Option<Fit<'a>> {
        worn(look).map(|who| Fit { who, m: pal.top, s: pal.bottom, skin: pal.skin, r, tr: p.hair_trail, lf: p.hair_lift })
    }

    fn poly(&self, c: &mut Canvas, pts: &[P2], col: Px) {
        let v: Vec<P2> = pts.iter().map(|&(x, y)| self.r.tw(x, y)).collect();
        c.poly(&v, col);
    }

    /// The body's outline, grown a little, from the belt up.
    fn shirt(&self, c: &mut Canvas, grow: f32, col: Px) {
        let g = grow;
        self.poly(c, &[(-4.8 - g, -2.4), (4.8 + g, -2.4), (4.2 + g, 4.0), (4.8 + g, 10.5), (4.4 + g, 13.8), (2.0, 15.6), (-3.4, 15.6), (-5.4 - g, 13.6), (-5.0 - g, 8.0), (-4.4 - g, 4.0)], col);
    }

    fn belt(&self, c: &mut Canvas, col: Px, buckle: Px) {
        self.poly(c, &[(-5.6, -1.4), (5.6, -1.4), (5.4, 1.4), (-5.4, 1.4)], col);
        self.poly(c, &[(1.2, -1.6), (4.0, -1.6), (4.0, 1.7), (1.2, 1.7)], buckle);
    }

    /// A cape of `folds` strips hanging from the shoulders.
    fn cape(&self, c: &mut Canvas, len: f32, wide: f32, folds: i32, col: Px, lining: Px, ragged: f32) {
        let (a, b) = (self.r.tw(-4.0, 15.2), self.r.tw(2.0, 15.2));
        let blow = 5.0 + self.tr * 12.0;
        let len = len - self.lf * 9.0;
        let mid = |t: f32| (a.0 - blow * 0.55 - wide * 0.5 + t * (wide * 0.5 + 5.0), a.1 + len * 0.5 - self.tr * 2.0);
        let hem = |t: f32, i: i32| (a.0 - blow - wide + t * (wide + 6.0), a.1 + len - self.tr * 10.0 * (1.0 - t) + if i % 2 == 0 { ragged } else { -ragged * 0.6 });
        for i in 0..folds {
            let (t0, t1) = (i as f32 / folds as f32, (i + 1) as f32 / folds as f32);
            let col = shadow(col, [0.26, 0.0, 0.14][i as usize % 3]);
            c.poly(&[lerp(a, b, t0), lerp(a, b, t1), mid(t1), mid(t0)], col);
            let (h0, h1) = (hem(t0, i), hem(t1, i + 1));
            c.poly(&[mid(t0), mid(t1), h1, h0], col);
            c.poly(&[lerp(mid(t0), h0, 0.84), lerp(mid(t1), h1, 0.84), h1, h0], lining);
        }
    }

    /// Cloth hanging from the belt over both legs. `len` is measured down
    /// the leg: 1.0 is the knee, 2.0 the ankle. `open` leaves the front
    /// uncovered, like a coat.
    fn skirt(&self, c: &mut Canvas, len: f32, flare: f32, col: Px, trim: Px, open: bool) {
        let r = self.r;
        let at = |l: &Leg| if len <= 1.0 { lerp(l.hip, l.knee, len) } else { lerp(l.knee, l.ankle, len - 1.0) };
        let (f, b) = (at(&r.fl), at(&r.bl));
        let y = f.1.max(b.1) - self.lf * 3.0;
        let front = (f.0.max(b.0) + 3.0 + flare, y);
        let back = (f.0.min(b.0) - 3.0 - flare - self.tr * 4.0, y - self.tr * 2.0);
        let (wl, wr) = (r.tw(-5.6, 1.6), r.tw(5.4, 1.6));
        let (wr, front) = if open { (r.tw(0.6, 1.6), lerp(back, front, 0.42)) } else { (wr, front) };
        let mid = (lerp(front, back, 0.5).0, y + 1.0);
        c.poly(&[wl, wr, front, mid, back], col);
        c.poly(&[lerp(wl, back, 0.86), lerp(wr, front, 0.86), front, mid, back], trim);
        let fold = lerp(wl, wr, 0.45);
        c.linef(lerp(fold, mid, 0.25), lerp(fold, mid, 0.84), shadow(col, 0.3));
    }

    /// A strip of cloth streaming back from a spot.
    fn tail(&self, c: &mut Canvas, from: P2, len: f32, drop: f32, w: f32, col: Px) {
        let mid = (from.0 - len * 0.5 - self.tr * 3.0, from.1 + drop * 0.35 - self.lf * 3.0);
        let end = (from.0 - len - self.tr * 6.0, from.1 + drop - self.lf * 7.0 - self.tr * 3.0);
        c.taper(from, mid, w, w * 0.95, col);
        c.taper(mid, end, w * 0.95, w * 0.6, col);
    }

    // ------------------------------------------------------------- behind

    pub fn behind(&self, c: &mut Canvas) {
        let (r, m, s) = (self.r, self.m, self.s);
        match self.who {
            (Vanguard, None) => self.cape(c, 27.0, 7.0, 3, RED, rgb(255, 176, 84), 1.6),
            (_, Some(Paladin)) => {
                // a golden sun behind the head
                let o = (r.head.0 - 2.0, r.head.1 - 3.0);
                for i in 0..12 {
                    let d = dir(i as f32 * 30.0);
                    c.taper(add(o, d, 16.0), add(o, d, if i % 2 == 0 { 25.0 } else { 21.5 }), 4.2, 0.8, GOLD);
                }
                self.cape(c, 29.0, 7.0, 3, WHITE, GOLD, 0.8);
            }
            (_, Some(Berserker)) => self.cape(c, 17.0, 5.0, 4, rgb(126, 78, 60), rgb(196, 146, 104), 2.2),
            (_, Some(Warlord)) => {
                // two war banners
                for (dx, up, col) in [(-18.0, 25.0, shadow(m, 0.2)), (-12.0, 33.0, m)] {
                    let foot = r.tw(-3.0, 6.0);
                    let top = (foot.0 + dx - self.tr * 3.0, foot.1 - up);
                    c.capsule(foot, top, 1.6, LEATHER);
                    let w = 7.5 + self.tr * 2.0;
                    let q = |x: f32, y: f32| (top.0 - x, top.1 + y - self.lf * y * 0.2);
                    c.poly(&[q(0.0, 0.5), q(w, 1.5), q(w + 1.0, 13.0), q(w * 0.5, 10.5), q(0.5, 14.0)], col);
                    c.disc(q(w * 0.5, 6.0).0, q(w * 0.5, 6.0).1, 2.0, GOLD);
                }
            }
            (Duskblade, None) => {
                self.cape(c, 13.0, 4.0, 3, shadow(m, 0.35), shadow(m, 0.35), 2.2);
                let n = r.tw(-3.4, 15.0);
                self.tail(c, n, 17.0, 6.0, 4.2, s);
                self.tail(c, (n.0, n.1 + 1.0), 13.0, 13.0, 3.8, shadow(s, 0.2));
            }
            (_, Some(UmbralNinja)) => {
                let n = r.tw(-3.0, 15.4);
                self.tail(c, n, 22.0, 3.0, 5.0, s);
                self.tail(c, (n.0, n.1 + 1.0), 18.0, 11.0, 4.4, shadow(s, 0.2));
            }
            (_, Some(SoulReaper)) => self.cape(c, 30.0, 8.0, 5, m, shadow(m, 0.3), 3.0),
            (Stormfist, None) => {}
            (_, Some(SurgeMonk)) => {}
            (Windrunner, None) => {
                self.quiver(c, m);
                self.cape(c, 16.0, 5.0, 3, m, light(m, 0.3), 2.6);
            }
            (_, Some(WitchHunter)) => self.cape(c, 24.0, 5.0, 3, shadow(m, 0.2), s, 0.8),
            (_, Some(BeastMaster)) => {
                self.quiver(c, LEATHER);
                // a big brushy tail
                let n = r.tw(-3.0, 0.5);
                let e = (n.0 - 13.0 - self.tr * 4.0, n.1 + 4.0 - self.lf * 6.0 - self.tr * 5.0);
                let k = lerp(n, e, 0.6);
                c.taper(n, (k.0, k.1 + 1.0), 3.0, 8.0, s);
                c.taper((k.0, k.1 + 1.0), e, 8.0, 2.0, s);
                c.disc(e.0 + 1.0, e.1, 2.2, BONE);
            }
            (Aethermancer, None) => self.cape(c, 24.0, 6.0, 3, shadow(m, 0.25), s, 1.0),
            (_, Some(Oracle)) => {
                // a ring of stars
                let o = (r.head.0 - 1.0, r.head.1 - 4.0);
                for i in 0..40 {
                    let q = add(o, dir(i as f32 * 9.0), 19.0);
                    c.disc(q.0, q.1, 0.9, GOLD);
                }
                for a in [100.0, 145.0, 180.0, 215.0, 260.0] {
                    let q = add(o, dir(a), 19.0);
                    star(c, q, 3.6, GOLD);
                }
                self.cape(c, 26.0, 7.0, 3, light(m, 0.25), s, 1.0);
            }
            (_, Some(Gambler)) => {}
            (Gunslinger, None) => {}
            (_, Some(Engineer)) => {
                // a boiler with a chimney
                let q = |x: f32, y: f32| r.tw(x, y);
                c.poly(&[q(-4.0, 0.0), q(-12.5, 0.5), q(-13.0, 13.5), q(-4.0, 14.5)], rgb(196, 112, 66));
                c.poly(&[q(-4.0, 4.0), q(-12.8, 4.4), q(-12.8, 6.4), q(-4.0, 6.0)], GOLD);
                c.capsule(q(-10.6, 13.0), q(-10.6, 22.0), 3.6, rgb(112, 112, 134));
                c.capsule(q(-12.0, 22.0), q(-9.2, 22.0), 3.0, rgb(146, 146, 168));
                let g = q(-8.6, 9.8);
                c.disc(g.0, g.1, 2.8, STEEL);
                c.disc(g.0, g.1, 1.0, NIGHT);
            }
            (_, Some(Sniper)) => self.cape(c, 20.0, 5.0, 4, m, shadow(m, 0.2), 2.4),
            _ => {}
        }
    }

    fn quiver(&self, c: &mut Canvas, col: Px) {
        let (a, b) = (self.r.tw(-3.0, 2.0), self.r.tw(-9.0, 14.0));
        for (dx, col) in [(-2.2, WHITE), (0.0, RED), (2.2, WHITE)] {
            c.capsule((b.0 + dx, b.1), (b.0 + dx - 2.0, b.1 - 6.5), 2.2, col);
        }
        c.taper(a, b, 4.0, 5.6, shadow(col, 0.2));
        c.disc(b.0, b.1, 2.9, GOLD);
    }

    // --------------------------------------------------------------- legs

    pub fn leg(&self, c: &mut Canvas, l: &Leg) {
        // (trouser colour, width, down to, boot colour, boot top, cuff)
        let (m, s) = (self.m, self.s);
        let dark = shadow(s, 0.3);
        let none = [0, 0, 0, 0];
        let (cloth, w, to, boot, top, cuff) = match self.who {
            (Vanguard, None) => (s, 0.8, 0.9, STEEL, 0.05, GOLD),
            (_, Some(Paladin)) => (s, 0.8, 0.9, light(STEEL, 0.3), 0.0, GOLD),
            (_, Some(Berserker)) => (s, 1.6, 0.6, rgb(112, 70, 54), 0.35, rgb(206, 160, 118)),
            (_, Some(Warlord)) => (s, 1.4, 0.9, m, 0.1, GOLD),
            (Duskblade, None) => (dark, 0.4, 0.95, NIGHT, 0.3, s),
            (_, Some(UmbralNinja)) => (m, 2.6, 0.55, rgb(222, 216, 226), 0.5, none),
            (_, Some(SoulReaper)) => (dark, 0.8, 0.9, BONE, 0.3, NIGHT),
            (Stormfist, None) => (WHITE, 2.8, 0.72, m, 0.75, GOLD),
            (_, Some(SurgeMonk)) => (s, 3.0, 0.62, rgb(232, 222, 204), 0.6, none),
            (Windrunner, None) => (s, 0.4, 0.95, LEATHER, 0.25, light(m, 0.3)),
            (_, Some(WitchHunter)) => (dark, 0.6, 0.9, NIGHT, 0.1, STEEL),
            (_, Some(BeastMaster)) => (rgb(166, 116, 80), 1.4, 0.7, rgb(116, 74, 56), 0.45, BONE),
            (Aethermancer, None) => (dark, 0.6, 0.9, s, 0.45, GOLD),
            (_, Some(Oracle)) => (WHITE, 1.0, 0.9, GOLD, 0.7, none),
            (_, Some(Gambler)) => (shadow(s, 0.1), 0.8, 0.98, rgb(60, 40, 56), 0.75, WHITE),
            (Gunslinger, None) => (s, 0.8, 0.9, LEATHER, 0.25, GOLD),
            (_, Some(Engineer)) => (m, 2.4, 0.85, rgb(96, 88, 108), 0.55, GOLD),
            (_, Some(Sniper)) => (s, 1.4, 0.8, rgb(84, 74, 84), 0.4, m),
            _ => (s, 1.0, 0.9, LEATHER, 0.5, none),
        };
        let fem = self.r.fem;
        let (w_hip, w_knee, w_calf, w_ank) = if fem { (6.4, 4.2, 4.8, 3.2) } else { (6.6, 4.6, 5.2, 3.4) };
        c.taper(l.knee, l.ankle, w_calf, w_ank, self.skin);
        seg(c, l.hip, l.knee, w_hip + w, w_knee + w, cloth);
        hem_seg(c, l.knee, lerp(l.knee, l.ankle, to), w_knee + w, w_ank + w * 1.2, cloth);
        // the boot: a shaft and a chunky foot
        let t = lerp(l.knee, l.ankle, top);
        let foot = l.foot_deg;
        let (f, up) = (dir(90.0 + foot), dir(180.0 + foot));
        let heel = add(add(l.ankle, f, -3.2), up, -2.2);
        let toe = add(add(l.ankle, f, 6.6), up, -2.2);
        hem_seg(c, t, l.ankle, w_calf + 1.6, w_ank + 2.4, boot);
        c.poly(&[heel, toe, add(toe, up, 2.6), add(add(l.ankle, f, 2.4), up, 3.0), add(heel, up, 4.6)], boot);
        c.disc(add(toe, up, 1.4).0, add(toe, up, 1.4).1, 1.5, boot);
        if cuff[3] > 0 {
            c.capsule(add(t, dir(l.shin_deg + 90.0), 2.4), add(t, dir(l.shin_deg - 90.0), 2.4), 2.2, cuff);
        }
        match self.who {
            (Vanguard, None) | (_, Some(Paladin)) => {
                c.disc(l.knee.0 + 0.6, l.knee.1, 3.4, GOLD);
                c.disc(l.knee.0 + 0.9, l.knee.1 - 0.3, 2.1, STEEL);
            }
            (_, Some(Engineer)) => c.disc(l.knee.0 + 1.0, l.knee.1, 2.6, LEATHER),
            (_, Some(Sniper)) => c.disc(l.knee.0 + 1.0, l.knee.1, 2.6, NIGHT),
            _ => {}
        }
    }

    // -------------------------------------------------------------- chest

    pub fn chest(&self, c: &mut Canvas) {
        let (m, s) = (self.m, self.s);
        self.poly(c, &[(-1.6, 13.5), (1.8, 13.5), (1.8, NECK_Y + 3.0), (-1.6, NECK_Y + 3.0)], shadow(self.skin, 0.1));
        let plate = |c: &mut Canvas, col: Px| {
            self.poly(c, &[(-5.6, 4.0), (5.8, 4.0), (6.8, 10.0), (5.0, 14.8), (-4.0, 15.2), (-6.2, 12.0)], col);
            self.poly(c, &[(-5.6, 3.0), (5.8, 3.0), (6.0, 5.0), (-5.8, 5.0)], GOLD);
        };
        let scarf = |c: &mut Canvas, col: Px| self.poly(c, &[(-5.6, 12.4), (5.8, 12.0), (5.4, 17.0), (-5.0, 17.6)], col);
        match self.who {
            (Vanguard, None) => {
                self.shirt(c, 0.5, m);
                plate(c, STEEL);
                self.poly(c, &[(1.0, 13.4), (4.4, 9.8), (2.2, 6.0), (-0.4, 9.8)], m);
                scarf(c, RED);
                self.belt(c, LEATHER, GOLD);
            }
            (_, Some(Paladin)) => {
                self.shirt(c, 0.5, m);
                plate(c, light(STEEL, 0.45));
                self.poly(c, &[(1.2, 6.0), (3.0, 6.0), (3.0, 13.6), (1.2, 13.6)], GOLD);
                self.poly(c, &[(-0.8, 9.2), (5.4, 9.2), (5.4, 11.2), (-0.8, 11.2)], GOLD);
                self.poly(c, &[(-5.0, 13.6), (4.8, 13.6), (4.4, 16.6), (-4.6, 16.8)], GOLD);
                self.belt(c, m, GOLD);
            }
            (_, Some(Berserker)) => {
                self.shirt(c, 0.0, self.skin);
                self.poly(c, &[(-5.0, 6.0), (-4.0, 9.0), (4.6, 5.6), (4.4, 3.0)], LEATHER);
                self.poly(c, &[(3.8, 14.0), (5.2, 12.0), (-3.4, 3.0), (-5.0, 5.0)], RED);
                self.poly(c, &[(-6.8, 10.6), (-3.0, 11.6), (0.0, 10.4), (3.0, 11.8), (6.2, 10.4), (5.4, 17.0), (-5.6, 17.6)], rgb(196, 146, 104));
                self.belt(c, rgb(98, 58, 52), BONE);
            }
            (_, Some(Warlord)) => {
                self.shirt(c, 0.8, s);
                for i in 0..4 {
                    let y = 3.4 + i as f32 * 2.7;
                    self.poly(c, &[(-6.0, y), (6.4, y), (6.6, y + 2.2), (-6.0, y + 2.2)], if i % 2 == 0 { m } else { light(m, 0.2) });
                    self.poly(c, &[(-6.0, y), (6.4, y), (6.4, y + 0.8), (-6.0, y + 0.8)], GOLD);
                }
                self.belt(c, NIGHT, GOLD);
            }
            (Duskblade, None) => {
                self.shirt(c, 0.4, m);
                self.poly(c, &[(5.4, 13.0), (5.4, 10.6), (-5.0, 3.4), (-5.4, 6.0)], LEATHER);
                scarf(c, s);
                self.belt(c, LEATHER, STEEL);
            }
            (_, Some(UmbralNinja)) => {
                self.shirt(c, 0.5, m);
                self.poly(c, &[(0.6, 15.6), (3.4, 15.0), (1.4, 5.0), (-1.0, 5.0)], rgb(222, 216, 226));
                self.poly(c, &[(3.4, 15.4), (5.4, 13.0), (1.0, 3.0), (-1.2, 3.0)], light(m, 0.12));
                scarf(c, s);
                self.poly(c, &[(-5.8, -1.0), (5.8, -1.0), (5.6, 3.0), (-5.6, 3.0)], s);
            }
            (_, Some(SoulReaper)) => {
                self.shirt(c, 0.8, shadow(m, 0.15));
                for y in [4.6, 7.4, 10.2] {
                    self.poly(c, &[(0.2, y), (5.6, y + 0.8), (5.6, y + 2.4), (0.2, y + 1.6)], BONE);
                }
                self.poly(c, &[(-6.0, 12.0), (6.2, 11.6), (5.4, 17.4), (-5.6, 17.8)], m);
                self.belt(c, NIGHT, s);
            }
            (Stormfist, None) => {
                // open sleeveless jacket, lightning trim
                self.shirt(c, 0.0, self.skin);
                self.poly(c, &[(-5.8, -2.4), (0.4, -2.4), (0.8, 8.0), (1.6, 15.6), (-3.8, 16.2), (-6.4, 13.0)], m);
                self.poly(c, &[(0.4, -2.4), (2.0, 4.0), (0.8, 6.0), (3.0, 15.4), (1.4, 15.8), (-0.6, 5.6), (0.6, 3.6), (-0.8, -2.4)], GOLD);
                self.belt(c, NIGHT, GOLD);
            }
            (_, Some(SurgeMonk)) => {
                // robe over one shoulder, big prayer beads
                self.shirt(c, 0.0, self.skin);
                self.poly(c, &[(-6.0, -2.4), (5.6, -2.4), (5.4, 6.0), (-1.0, 11.0), (-3.0, 16.0), (-6.4, 13.4)], m);
                self.poly(c, &[(5.4, 6.0), (-1.0, 11.0), (-3.0, 16.0), (-1.2, 16.0), (0.8, 12.0), (5.4, 8.0)], s);
                for (x, y) in [(-3.2, 14.2), (-1.6, 11.6), (0.8, 10.0), (3.4, 10.0), (5.0, 12.2)] {
                    let q = self.r.tw(x, y);
                    c.disc(q.0, q.1, 1.7, rgb(150, 62, 52));
                }
                self.belt(c, s, GOLD);
            }
            (Windrunner, None) => {
                self.shirt(c, 0.6, m);
                self.poly(c, &[(1.0, 15.4), (3.6, 15.0), (2.4, 9.6)], BONE);
                self.poly(c, &[(5.4, 13.4), (5.4, 11.4), (-5.0, 2.4), (-5.4, 4.6)], LEATHER);
                self.poly(c, &[(-6.4, 12.4), (-1.0, 11.6), (1.4, 14.0), (0.6, 17.0), (-5.0, 17.4)], light(m, 0.3));
                self.belt(c, LEATHER, GOLD);
            }
            (_, Some(WitchHunter)) => {
                self.shirt(c, 1.0, m);
                self.poly(c, &[(1.6, 13.0), (3.4, 13.0), (3.4, 4.0), (1.6, 4.0)], STEEL);
                self.poly(c, &[(0.0, 11.0), (5.0, 11.0), (5.0, 9.2), (0.0, 9.2)], STEEL);
                self.poly(c, &[(-6.0, 12.6), (6.6, 12.0), (7.0, 18.6), (3.0, 16.6), (-5.6, 18.4)], shadow(m, 0.15));
                self.belt(c, LEATHER, STEEL);
            }
            (_, Some(BeastMaster)) => {
                self.shirt(c, 0.4, m);
                for (x, y) in [(1.0, 9.0), (3.0, 8.4), (4.8, 9.2)] {
                    self.poly(c, &[(x - 0.9, y + 1.4), (x + 0.9, y + 1.4), (x, y - 1.8)], BONE);
                }
                self.poly(c, &[(-7.0, 9.6), (-4.0, 11.4), (-1.0, 9.8), (2.0, 11.6), (5.6, 10.4), (5.6, 17.0), (-5.6, 17.8)], s);
                self.belt(c, LEATHER, BONE);
            }
            (Aethermancer, None) => {
                self.shirt(c, 1.2, m);
                self.poly(c, &[(0.8, 15.0), (3.0, 15.0), (3.4, -2.4), (1.0, -2.4)], s);
                self.poly(c, &[(-6.6, 10.4), (0.0, 9.2), (6.8, 10.4), (5.4, 16.6), (-5.4, 17.2)], s);
                self.poly(c, &[(-6.6, 10.4), (0.0, 9.2), (6.8, 10.4), (6.6, 11.8), (0.0, 10.8), (-6.4, 11.8)], GOLD);
                let q = self.r.tw(2.6, 13.4);
                c.disc(q.0, q.1, 2.1, rgb(120, 226, 250));
                self.belt(c, LEATHER, GOLD);
            }
            (_, Some(Oracle)) => {
                self.shirt(c, 0.6, m);
                self.poly(c, &[(-6.0, 9.6), (0.6, 7.4), (6.4, 10.4), (5.0, 15.6), (2.2, 13.0), (-4.4, 16.2)], WHITE);
                self.poly(c, &[(-6.0, 9.6), (0.6, 7.4), (6.4, 10.4), (6.2, 11.6), (0.6, 8.8), (-6.0, 11.0)], GOLD);
                star(c, self.r.tw(2.2, 11.6), 2.4, GOLD);
                self.belt(c, GOLD, WHITE);
            }
            (_, Some(Gambler)) => {
                self.shirt(c, 0.6, WHITE);
                self.poly(c, &[(-5.6, -2.4), (5.4, -2.4), (5.2, 8.0), (3.0, 12.4), (1.6, 8.6), (-2.0, 15.4), (-6.0, 13.6)], s);
                self.poly(c, &[(-6.0, -2.4), (-1.0, -2.4), (-0.6, 7.0), (-1.0, 15.8), (-4.0, 16.2), (-6.6, 13.4)], m);
                for y in [1.0, 4.0, 7.0] {
                    let q = self.r.tw(3.0, y);
                    c.disc(q.0, q.1, 0.8, GOLD);
                }
                self.poly(c, &[(0.6, 15.6), (3.0, 14.0), (5.6, 15.8), (5.6, 12.0), (3.0, 13.4), (0.6, 11.8)], RED);
            }
            (Gunslinger, None) => {
                self.shirt(c, 0.5, BONE);
                self.poly(c, &[(-6.2, -2.4), (0.2, -2.4), (1.0, 8.0), (0.4, 15.8), (-4.0, 16.2), (-6.6, 13.4)], m);
                self.poly(c, &[(-4.8, 12.6), (5.6, 12.6), (5.2, 16.8), (-4.6, 17.0)], RED);
                self.poly(c, &[(0.4, 13.0), (5.4, 13.0), (3.4, 8.6)], RED);
                self.poly(c, &[(-6.0, 1.0), (5.8, -2.6), (5.8, -0.2), (-6.0, 3.2)], LEATHER);
                self.belt(c, LEATHER, GOLD);
            }
            (_, Some(Engineer)) => {
                self.shirt(c, 1.0, BONE);
                self.poly(c, &[(-6.0, -2.4), (6.0, -2.4), (5.6, 8.6), (-5.6, 8.6)], m);
                self.poly(c, &[(2.6, 8.0), (4.6, 8.0), (2.0, 15.6), (0.2, 15.6)], m);
                self.poly(c, &[(0.4, 3.0), (4.6, 3.0), (4.6, 6.4), (0.4, 6.4)], shadow(m, 0.24));
                let q = self.r.tw(3.6, 8.4);
                c.disc(q.0, q.1, 1.2, GOLD);
                self.poly(c, &[(-4.8, 13.4), (4.8, 13.4), (4.4, 16.8), (-4.6, 17.0)], RED);
                self.belt(c, LEATHER, STEEL);
            }
            (_, Some(Sniper)) => {
                self.shirt(c, 0.6, s);
                self.poly(c, &[(-5.8, 3.4), (5.6, 3.4), (5.8, 12.0), (-5.8, 12.6)], shadow(m, 0.25));
                for x in [0.0, 3.0] {
                    self.poly(c, &[(x, 4.2), (x + 2.2, 4.2), (x + 2.2, 7.4), (x, 7.4)], LEATHER);
                }
                self.poly(c, &[(-6.8, 9.6), (-3.0, 11.0), (1.4, 10.0), (6.6, 12.0), (6.2, 18.0), (2.0, 16.4), (-5.6, 18.2)], m);
                self.belt(c, NIGHT, STEEL);
            }
            _ => self.shirt(c, 0.5, m),
        }
    }

    // ---------------------------------------------------------------- hem

    pub fn hem(&self, c: &mut Canvas) {
        let (m, s, r) = (self.m, self.s, self.r);
        match self.who {
            (Vanguard, None) => self.skirt(c, 0.5, 0.4, m, GOLD, false),
            (_, Some(Paladin)) => self.skirt(c, 1.25, 0.6, WHITE, GOLD, false),
            (_, Some(Berserker)) => self.skirt(c, 0.6, 1.0, rgb(196, 146, 104), rgb(126, 78, 60), false),
            (_, Some(Warlord)) => {
                self.skirt(c, 0.8, 1.8, m, GOLD, false);
                self.skirt(c, 0.45, 1.6, light(m, 0.2), GOLD, false);
            }
            (Duskblade, None) => self.skirt(c, 0.7, 0.4, shadow(m, 0.15), s, true),
            (_, Some(UmbralNinja)) => self.tail(c, r.tw(-4.0, 1.0), 9.0, 10.0, 3.4, s),
            (_, Some(SoulReaper)) => self.skirt(c, 1.5, 1.6, m, shadow(m, 0.35), true),
            (Stormfist, None) => {
                let q = r.tw(1.6, 0.0);
                self.tail(c, q, 2.0, 12.0, 3.2, NIGHT);
                self.tail(c, (q.0 - 1.0, q.1), 6.0, 10.0, 3.0, NIGHT);
            }
            (_, Some(SurgeMonk)) => self.skirt(c, 1.0, 1.2, m, s, false),
            (Windrunner, None) => self.skirt(c, 0.62, 1.0, m, light(m, 0.3), false),
            (_, Some(WitchHunter)) => self.skirt(c, 1.55, 1.2, m, STEEL, true),
            (_, Some(BeastMaster)) => self.skirt(c, 0.55, 1.0, rgb(166, 116, 80), BONE, false),
            (Aethermancer, None) => self.skirt(c, 1.5, 1.8, m, GOLD, false),
            (_, Some(Oracle)) => self.skirt(c, 1.6, 1.4, m, WHITE, false),
            (_, Some(Gambler)) => self.skirt(c, 1.45, 0.4, m, light(m, 0.2), true),
            (Gunslinger, None) => self.skirt(c, 1.5, 1.4, m, shadow(m, 0.24), true),
            (_, Some(Engineer)) => {
                let q = r.tw(-3.6, -2.0);
                c.poly(&[(q.0 - 3.0, q.1), (q.0 + 2.6, q.1), (q.0 + 2.6, q.1 + 6.0), (q.0 - 3.0, q.1 + 6.0)], LEATHER);
                c.capsule((q.0 - 0.6, q.1 + 0.6), (q.0 - 2.0, q.1 - 4.0), 1.8, STEEL);
            }
            (_, Some(Sniper)) => {
                let q = add(lerp(r.fl.hip, r.fl.knee, 0.55), dir(r.fl.thigh_deg - 90.0), 1.6);
                c.poly(&[(q.0 - 2.4, q.1 - 3.0), (q.0 + 2.4, q.1 - 3.0), (q.0 + 2.4, q.1 + 3.0), (q.0 - 2.4, q.1 + 3.0)], NIGHT);
            }
            _ => {}
        }
    }

    // --------------------------------------------------------------- arms

    pub fn arm(&self, c: &mut Canvas, a: &Arm) {
        let (m, s, skin) = (self.m, self.s, self.skin);
        let (w_sh, w_el, w_wr) = if self.r.fem { (4.6, 4.0, 3.4) } else { (5.4, 4.8, 4.0) };
        seg(c, a.sh, a.elbow, w_sh, w_el, skin);
        seg(c, a.elbow, a.hand, w_el, w_wr, skin);
        // (sleeve colour, to where along the arm 0-2, width, flare, glove colour, glove length, hand colour)
        let none = [0, 0, 0, 0];
        let (cloth, to, w, flare, glove, long, hand) = match self.who {
            (Vanguard, None) => (m, 1.9, 0.6, 0.0, STEEL, 0.75, LEATHER),
            (_, Some(Paladin)) => (m, 1.9, 0.6, 0.0, light(STEEL, 0.45), 0.85, light(STEEL, 0.2)),
            (_, Some(Berserker)) => (none, 0.0, 0.0, 0.0, LEATHER, 0.6, skin),
            (_, Some(Warlord)) => (s, 1.9, 1.2, 0.4, m, 0.6, LEATHER),
            (Duskblade, None) => (m, 1.5, 0.4, 0.0, NIGHT, 0.7, NIGHT),
            (_, Some(UmbralNinja)) => (m, 1.25, 1.2, 0.0, rgb(222, 216, 226), 0.7, skin),
            (_, Some(SoulReaper)) => (m, 1.8, 1.4, 1.8, BONE, 0.2, BONE),
            (Stormfist, None) => (none, 0.0, 0.0, 0.0, WHITE, 0.8, WHITE),
            (_, Some(SurgeMonk)) => (none, 0.0, 0.0, 0.0, rgb(150, 62, 52), 0.25, skin),
            (Windrunner, None) => (BONE, 1.3, 1.2, 0.2, LEATHER, 0.7, LEATHER),
            (_, Some(WitchHunter)) => (m, 1.8, 1.0, 1.2, NIGHT, 0.3, NIGHT),
            (_, Some(BeastMaster)) => (none, 0.0, 0.0, 0.0, LEATHER, 0.8, skin),
            (Aethermancer, None) => (m, 2.0, 1.4, 3.6, none, 0.0, skin),
            (_, Some(Oracle)) => (WHITE, 1.9, 1.0, 4.0, none, 0.0, skin),
            (_, Some(Gambler)) => (m, 1.8, 0.8, 0.6, WHITE, 0.2, WHITE),
            (Gunslinger, None) => (m, 1.85, 1.0, 1.0, LEATHER, 0.2, LEATHER),
            (_, Some(Engineer)) => (BONE, 1.3, 1.8, 0.4, LEATHER, 0.7, LEATHER),
            (_, Some(Sniper)) => (s, 1.8, 1.0, 0.2, NIGHT, 0.3, NIGHT),
            _ => (m, 1.8, 0.8, 0.0, none, 0.0, skin),
        };
        if to > 0.0 {
            seg(c, a.sh, a.elbow, w_sh + w, w_el + w, cloth);
            if to > 1.0 {
                hem_seg(c, a.elbow, lerp(a.elbow, a.hand, to - 1.0), w_el + w, w_wr + w + flare, cloth);
            }
            if flare > 1.0 {
                let e = lerp(a.elbow, a.hand, to - 1.0);
                let side = dir(a.fore_deg + 90.0);
                let trim = if matches!(self.who, (Aethermancer, None) | (_, Some(Oracle))) { GOLD } else { shadow(cloth, 0.3) };
                c.capsule(add(e, side, (w_wr + w + flare) * 0.42), add(e, side, -(w_wr + w + flare) * 0.42), 1.8, trim);
            }
        }
        let fist = add(a.hand, dir(a.fore_deg), 1.0);
        c.disc(fist.0, fist.1, 3.1, hand);
        if long > 0.0 {
            hem_seg(c, lerp(a.elbow, a.hand, 1.0 - long), a.hand, w_el + 1.4, w_wr + 2.0, glove);
        }
        self.shoulder(c, a);
    }

    fn shoulder(&self, c: &mut Canvas, a: &Arm) {
        let o = add(a.sh, dir(-60.0), 0.8);
        let plate = |c: &mut Canvas, k: f32, col: Px, rim: Px| {
            c.ellipse(o.0, o.1 + 3.2, 4.6 * k, 2.8 * k, shadow(col, 0.14));
            c.ellipse(o.0, o.1 + 0.6, 5.6 * k, 4.4 * k, rim);
            c.ellipse(o.0 + 0.2, o.1 - 0.2, 4.6 * k, 3.4 * k, col);
        };
        match self.who {
            (Vanguard, None) => plate(c, 1.0, STEEL, GOLD),
            (_, Some(Paladin)) => plate(c, 1.2, light(STEEL, 0.45), GOLD),
            (_, Some(Warlord)) => plate(c, 1.12, self.m, GOLD),
            (_, Some(Berserker)) => {
                plate(c, 1.0, rgb(108, 104, 124), rgb(70, 62, 84));
                for d in [-150.0, -110.0] {
                    c.taper(add(o, dir(d), 3.0), add(o, dir(d), 8.6), 3.0, 0.6, BONE);
                }
            }
            (_, Some(BeastMaster)) => {
                for i in 0..4 {
                    let d = dir(-100.0 + i as f32 * 46.0);
                    c.taper(o, add(o, d, 6.8), 5.0, 1.0, self.s);
                }
            }
            (_, Some(SoulReaper)) => plate(c, 0.8, BONE, shadow(BONE, 0.3)),
            (Duskblade, None) => plate(c, 0.8, NIGHT, STEEL),
            (_, Some(WitchHunter)) => plate(c, 0.86, shadow(self.m, 0.15), STEEL),
            (_, Some(Engineer)) => plate(c, 0.86, rgb(196, 112, 66), GOLD),
            _ => {}
        }
    }

    // --------------------------------------------------------------- head

    /// Does the headgear close over the top of the head? Then hair that would
    /// poke through it is tucked in: everything above this height.
    pub fn tuck_above(&self) -> Option<f32> {
        let open = matches!(self.who, (Vanguard | Stormfist | Duskblade, None) | (_, Some(Paladin | UmbralNinja | Oracle)));
        (!open).then(|| self.r.head.1 - 5.6 * HEAD_K)
    }

    /// Headgear, over the hair. Skipped when a cosmetic hat is worn.
    pub fn head(&self, h: &mut Hd) {
        let (hx, hy) = self.r.head;
        let (m, s, tr, lf) = (self.m, self.s, self.tr, self.lf);
        let q = |x: f32, y: f32| (hx + x, hy + y);
        let band = |h: &mut Hd, y: f32, w: f32, col: Px| h.poly(&[q(-8.8, y + 0.6), q(7.4, y - 0.9), q(7.6, y - 0.9 + w), q(-8.6, y + 0.6 + w)], col);
        match self.who {
            (Vanguard, None) => {
                band(h, -5.0, 1.8, GOLD);
                for (k, l) in [(0.0, 8.6), (2.2, 7.0), (4.4, 5.0)] {
                    h.taper(q(-3.4, -3.0 + k * 0.5), q(-3.4 - l, -8.2 + k * 1.7 - lf * 2.0), 3.0, 0.9, WHITE);
                }
                h.disc(hx - 3.2, hy - 3.0, 1.8, GOLD);
                h.disc(hx - 3.2, hy - 3.0, 1.0, RED);
            }
            (_, Some(Paladin)) => {
                band(h, -5.6, 2.4, light(STEEL, 0.45));
                band(h, -3.6, 0.8, GOLD);
                h.poly(&[q(2.6, -4.0), q(4.6, -9.6), q(6.8, -4.4)], GOLD);
                h.poly(&[q(-6.8, -4.0), q(-3.0, -4.4), q(-3.4, 2.6), q(-6.4, 1.6)], light(STEEL, 0.45));
            }
            (_, Some(Berserker)) => {
                let iron = rgb(120, 116, 138);
                h.poly(&[q(-9.0, -3.4), q(-7.4, -9.0), q(-1.0, -11.4), q(5.4, -9.4), q(7.8, -4.8), q(-9.0, -2.8)], iron);
                band(h, -5.0, 1.8, GOLD);
                for (x, d) in [(-6.0, -1.0), (4.0, 1.0)] {
                    h.taper(q(x, -8.4), q(x + d * 4.4, -12.0), 3.4, 2.4, BONE);
                    h.taper(q(x + d * 4.4, -12.0), q(x + d * 4.0, -16.4), 2.4, 0.6, BONE);
                }
            }
            (_, Some(Warlord)) => {
                h.poly(&[q(-9.4, -3.0), q(-7.4, -9.0), q(-1.0, -11.2), q(5.4, -9.2), q(8.0, -4.6), q(-9.4, -2.4)], m);
                band(h, -5.0, 2.0, GOLD);
                h.poly(&[q(3.0, -5.0), q(1.6, -12.4), q(4.4, -9.0), q(7.8, -12.0), q(6.6, -5.0)], GOLD);
                h.taper(q(-1.4, -10.6), q(-5.0 - tr * 2.0, -15.6), 2.6, 3.6, RED);
                h.taper(q(-5.0 - tr * 2.0, -15.6), q(-11.0 - tr * 4.0, -12.0 - lf * 2.0), 3.6, 1.0, RED);
            }
            (Duskblade, None) => {
                // hood pushed back off the hair, held by a band
                h.poly(&[q(-6.6, -8.6), q(-10.4, -4.0), q(-10.2, 4.0), q(-6.4, 6.6), q(-6.8, 0.0)], m);
                band(h, -4.8, 1.8, shadow(m, 0.2));
                h.poly(&[q(3.0, -5.6), q(4.6, -7.4), q(6.0, -5.4), q(4.6, -3.2)], s);
            }
            (_, Some(UmbralNinja)) => {
                band(h, -5.4, 2.2, s);
                h.poly(&[q(0.6, -5.8), q(7.4, -6.4), q(7.6, -3.8), q(0.8, -3.2)], STEEL);
                h.taper(q(-8.6, -3.6), q(-14.0 - tr * 4.0, -3.0 - lf * 4.0), 1.8, 1.0, s);
                h.taper(q(-8.6, -3.4), q(-12.6 - tr * 3.0, 0.4 - lf * 4.0), 1.8, 1.0, s);
            }
            (_, Some(SoulReaper)) => {
                // a hood drawn round the face, and a skull mask pushed up
                h.poly(&[q(5.8, -8.2), q(0.0, -12.0), q(-6.0, -13.0), q(-10.8, -7.0), q(-11.0, 2.0), q(-8.0, 8.4), q(-3.4, 8.0), q(-5.2, 3.0), q(-4.6, -3.4), q(0.0, -5.8), q(6.4, -6.0)], m);
                h.ellipse(hx + 1.0, hy - 8.4, 3.8, 3.2, BONE);
                h.disc(hx - 0.2, hy - 8.4, 0.9, NIGHT);
                h.disc(hx + 2.6, hy - 8.6, 0.9, NIGHT);
                h.poly(&[q(-0.8, -6.0), q(3.4, -6.4), q(3.0, -4.6), q(-0.4, -4.4)], BONE);
            }
            (Stormfist, None) => {
                band(h, -5.2, 2.0, GOLD);
                h.poly(&[q(4.4, -7.2), q(2.4, -4.6), q(4.2, -4.8), q(3.2, -2.2), q(6.6, -5.4), q(4.8, -5.4), q(6.4, -7.4)], WHITE);
                h.taper(q(-8.6, -3.8), q(-14.6 - tr * 4.0, -5.0 - lf * 4.0), 2.0, 1.0, GOLD);
                h.taper(q(-8.6, -3.4), q(-14.0 - tr * 3.0, 0.0 - lf * 4.0), 2.0, 1.0, shadow(GOLD, 0.15));
            }
            (_, Some(SurgeMonk)) => {
                // a wide straw hat
                let straw = rgb(236, 196, 116);
                h.poly(&[q(-13.6, -3.4), q(-1.0, -13.4), q(12.4, -5.0), q(6.0, -4.2), q(-6.0, -3.0)], straw);
                h.linef(q(-1.0, -12.4), q(-8.0, -4.0), shadow(straw, 0.24));
                h.linef(q(-1.0, -12.4), q(3.0, -5.0), shadow(straw, 0.24));
                h.poly(&[q(-6.0, -9.2), q(4.4, -9.8), q(5.6, -8.4), q(-7.6, -7.8)], RED);
            }
            (Windrunner, None) => {
                // a hunter's cap with a long feather
                h.poly(&[q(-9.8, -4.0), q(-7.4, -9.6), q(-0.6, -11.4), q(5.0, -9.0), q(12.2, -4.6), q(4.0, -5.0)], m);
                h.poly(&[q(-9.8, -4.0), q(-8.6, -6.6), q(5.0, -7.2), q(12.2, -4.6), q(4.0, -5.0)], shadow(m, 0.2));
                h.taper(q(-4.4, -7.0), q(-10.0 - tr * 2.0, -13.4 + lf), 1.4, 3.0, WHITE);
                h.taper(q(-10.0 - tr * 2.0, -13.4 + lf), q(-15.6 - tr * 3.0, -13.0 + lf), 3.0, 0.7, RED);
            }
            (_, Some(WitchHunter)) => {
                let hat = shadow(m, 0.12);
                h.poly(&[q(-6.8, -6.0), q(-5.8, -16.0), q(4.0, -16.4), q(5.6, -6.6)], hat);
                h.poly(&[q(-6.8, -8.4), q(5.4, -9.0), q(5.6, -6.6), q(-6.8, -6.0)], LEATHER);
                h.poly(&[q(0.4, -9.4), q(3.6, -9.6), q(3.6, -6.4), q(0.4, -6.2)], STEEL);
                h.ellipse(hx - 0.4, hy - 5.4, 12.6, 1.9, hat);
            }
            (_, Some(BeastMaster)) => {
                // a wolf's head worn as a hood
                h.poly(&[q(-10.4, 5.0), q(-10.8, -5.0), q(-6.4, -11.0), q(1.0, -11.6), q(9.6, -6.6), q(9.0, -4.8), q(-3.4, -4.6), q(-6.0, 0.0), q(-6.4, 6.6)], s);
                for x in [-6.6, -0.6] {
                    h.poly(&[q(x - 2.4, -9.4), q(x - 1.0, -16.0), q(x + 2.6, -10.4)], s);
                    h.poly(&[q(x - 1.0, -10.6), q(x - 0.6, -14.0), q(x + 1.2, -10.8)], rgb(226, 150, 150));
                }
                h.disc(hx + 2.6, hy - 8.0, 0.9, GOLD);
                h.disc(hx + 9.2, hy - 6.4, 1.0, NIGHT);
                h.poly(&[q(4.6, -4.8), q(6.2, -4.8), q(5.6, -2.8)], WHITE);
            }
            (Aethermancer, None) => {
                // a floppy starry hat
                let bend = q(-7.0 - tr * 2.0, -16.6 + lf);
                let tip = q(-14.6 - tr * 3.0, -13.6 + lf * 2.0);
                h.poly(&[q(-7.8, -5.8), q(5.8, -6.8), q(1.6, -14.0), bend, q(-5.4, -10.6)], m);
                h.taper(bend, tip, 4.4, 1.2, m);
                h.disc(tip.0, tip.1, 1.5, GOLD);
                h.poly(&[q(-7.6, -8.2), q(5.2, -9.2), q(5.8, -6.8), q(-7.8, -5.8)], s);
                h.ellipse(hx - 0.8, hy - 5.6, 13.0, 2.2, shadow(m, 0.08));
                star_h(h, q(1.4, -11.0), 1.8, GOLD);
            }
            (_, Some(Oracle)) => {
                // a veil and a star on the brow
                h.poly(&[q(-1.0, -11.0), q(-7.0, -10.2), q(-10.6, -4.0), q(-12.4 - tr * 3.0, 8.0 - lf * 4.0), q(-7.6 - tr, 10.0 - lf * 3.0), q(-6.4, 0.0), q(-3.0, -6.0)], light(m, 0.45));
                band(h, -5.0, 1.2, GOLD);
                star_h(h, q(4.6, -5.6), 2.8, GOLD);
            }
            (_, Some(Gambler)) => {
                h.poly(&[q(-6.4, -6.4), q(-7.8, -16.4), q(4.6, -17.0), q(4.8, -7.2)], m);
                h.poly(&[q(-6.6, -9.0), q(4.8, -9.6), q(4.8, -7.2), q(-6.4, -6.4)], RED);
                h.ellipse(hx - 0.8, hy - 6.0, 10.4, 1.9, m);
                h.poly(&[q(-6.4, -8.0), q(-8.6, -13.0), q(-5.4, -14.4), q(-3.4, -9.2)], WHITE);
                h.disc(hx - 6.0, hy - 11.4, 0.9, RED);
            }
            (Gunslinger, None) => {
                // a wide-brimmed hat, curled up at the sides
                h.poly(&[q(-6.6, -6.0), q(-6.0, -12.4), q(-2.4, -11.4), q(1.6, -13.0), q(5.2, -7.0)], LEATHER);
                h.poly(&[q(-6.6, -8.2), q(4.8, -8.8), q(5.2, -6.6), q(-6.6, -5.8)], RED);
                h.poly(&[q(-15.0, -8.4), q(-8.0, -5.8), q(4.0, -6.8), q(13.6, -7.8), q(9.0, -4.4), q(-1.0, -3.8), q(-10.0, -4.4)], LEATHER);
                h.disc(hx + 2.8, hy - 7.8, 1.1, GOLD);
            }
            (_, Some(Engineer)) => {
                // brass goggles pushed up on a hard cap
                h.poly(&[q(-9.0, -4.0), q(-7.2, -9.6), q(-1.0, -11.6), q(5.0, -9.6), q(7.6, -5.4), q(11.0, -4.4), q(-9.0, -3.2)], GOLD);
                h.poly(&[q(-2.0, -11.6), q(0.6, -11.8), q(2.0, -5.4), q(-0.6, -5.2)], light(GOLD, 0.35));
                h.poly(&[q(-8.8, -7.0), q(6.6, -7.8), q(7.0, -5.8), q(-9.0, -5.0)], LEATHER);
                for x in [1.0, 5.6] {
                    h.disc(hx + x, hy - 7.0, 2.4, rgb(196, 112, 66));
                    h.disc(hx + x, hy - 7.0, 1.5, rgb(130, 230, 240));
                }
            }
            (_, Some(Sniper)) => {
                h.poly(&[q(-10.8, -6.8), q(-7.0, -11.4), q(1.0, -11.6), q(6.6, -7.8), q(6.8, -5.4), q(-8.0, -3.8)], m);
                h.poly(&[q(-8.4, -5.0), q(6.8, -6.6), q(6.8, -5.2), q(-8.2, -3.4)], NIGHT);
                h.poly(&[q(2.0, -9.6), q(3.8, -10.8), q(5.4, -9.4), q(3.8, -7.4)], GOLD);
                h.disc(hx - 4.4, hy + 0.8, 2.6, NIGHT);
                h.disc(hx - 4.4, hy + 0.8, 1.3, m);
            }
            _ => {}
        }
    }

    /// Worn over the face.
    pub fn mask(&self, h: &mut Hd) -> bool {
        let (hx, hy) = self.r.head;
        let q = |x: f32, y: f32| (hx + x, hy + y);
        match self.who {
            (Duskblade, None) => h.poly(&[q(-5.4, 3.0), q(2.0, 3.6), q(7.8, 2.4), q(6.0, 6.2), q(2.2, 7.8), q(-3.0, 7.0)], self.s),
            (_, Some(UmbralNinja)) => h.poly(&[q(-5.4, 2.6), q(2.0, 3.4), q(7.6, 1.6), q(8.2, 2.8), q(6.0, 6.2), q(2.2, 7.8), q(-3.0, 7.0)], self.m),
            (_, Some(Sniper)) => {
                h.linef(q(-3.6, 2.4), q(3.0, 5.6), NIGHT);
                h.disc(hx + 3.6, hy + 5.4, 0.7, NIGHT);
            }
            (_, Some(Berserker)) => h.poly(&[q(2.2, 3.4), q(4.8, 3.2), q(4.4, 4.6), q(2.0, 4.8)], RED),
            _ => return false,
        }
        true
    }
}

fn star_points(o: P2, r: f32) -> Vec<P2> {
    (0..8).map(|i| add(o, dir(i as f32 * 45.0), if i % 2 == 0 { r } else { r * 0.38 })).collect()
}
fn star(c: &mut Canvas, o: P2, r: f32, col: Px) {
    c.poly(&star_points(o, r), col);
}
fn star_h(h: &mut Hd, o: P2, r: f32, col: Px) {
    h.poly(&star_points(o, r), col);
}
