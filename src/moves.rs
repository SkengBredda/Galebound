//! # The move book: how each class moves (0.19.0)
//!
//! `poses.rs` holds the poses everyone shares (talking, climbing, getting
//! hurt). This file holds what makes a class look like itself:
//!
//! * **`body(weapon)`**: how that weapon's owner stands, runs, jumps, falls,
//!   dodges and double-jumps.
//! * **`keys(motion)`**: each attack and ability, as four key poses:
//!   **wind-up, hit, follow-through, settle**. The game draws the
//!   in-between frames itself (8 frames an attack), so you only ever edit
//!   the four that matter.
//! * **`motion_for(class, job, attack)`** and **`skill_motion(ability)`**:
//!   which of those moves each button uses.
//!
//! ## Reading a key pose
//!
//! ```text
//! k(lean, hop, front leg, back leg, front arm, back arm, weapon)
//! ```
//!
//! * `lean`: body tilt, + forward, - backward.
//! * `hop`: how many pixels the whole body is lifted.
//! * legs and arms are `(where it points, how much it bends)`, on the dial at
//!   the top of poses.rs: 0 down, 90 forward, 180 up, -90 behind.
//! * `weapon`: where the weapon points **on the same dial** (not compared
//!   with the arm). It may go past 180: 220 is up and behind the head. A
//!   swing travels through the numbers in between, so 220 to 60 goes over
//!   the top, and -40 to 100 goes underneath.
//!
//! Extras you can add after it:
//!
//! * `.air()` feet off the ground, `.back()` stand on the back leg only
//! * `.aim(x, y)` point the arm and weapon at a hitbox spot
//! * `.spin(deg)` roll the whole body forward by that much (360 = a full flip)
//! * `.turn()` show the character's other side (for twirls)
//! * `.w2(angle)` where the off-hand weapon points
//! * `.shout()` mouth open, `.foot(deg)` front foot angle for kicks

use crate::charsprite::Motion;
use crate::poses::{limb, Plant, Pose, STAND};
use galebound_core::classes::{AttackKind, ClassId, Weapon};
use galebound_core::jobs::Job;

type L = (f32, f32);

/// One key pose. See the top of the file.
#[derive(Clone, Copy, Debug)]
pub struct Key {
    pub pose: Pose,
    /// Where the weapons point, on the dial.
    pub w: f32,
    pub w2: f32,
}

const fn k(lean: f32, hop: f32, fl: L, bl: L, fa: L, ba: L, w: f32) -> Key {
    let pose = Pose {
        lean,
        lift: hop,
        front_leg: limb(fl.0, fl.1),
        back_leg: limb(bl.0, bl.1),
        front_arm: limb(fa.0, fa.1),
        back_arm: limb(ba.0, ba.1),
        ..STAND
    };
    Key { pose, w, w2: w }
}

impl Key {
    const fn air(mut self) -> Key {
        self.pose.plant = Plant::Air;
        self
    }
    const fn back(mut self) -> Key {
        self.pose.plant = Plant::Back;
        self
    }
    const fn aim(mut self, x: f32, y: f32) -> Key {
        self.pose.aim = Some((x, y));
        self
    }
    const fn spin(mut self, deg: f32) -> Key {
        self.pose.spin = deg;
        self
    }
    const fn turn(mut self) -> Key {
        self.pose.turn = true;
        self
    }
    const fn w2(mut self, a: f32) -> Key {
        self.w2 = a;
        self
    }
    const fn shout(mut self) -> Key {
        self.pose.mouth = true;
        self
    }
    const fn shut(mut self) -> Key {
        self.pose.blink = true;
        self
    }
    const fn foot(mut self, deg: f32) -> Key {
        self.pose.front_foot = Some(deg);
        self
    }
    /// Hair: blown back, lifted up.
    const fn hair(mut self, trail: f32, lift: f32) -> Key {
        self.pose.hair_trail = trail;
        self.pose.hair_lift = lift;
        self
    }
}

/// The pose `t` of the way from `a` to `b`.
pub fn between(a: &Key, b: &Key, t: f32) -> Key {
    let m = |x: f32, y: f32| x + (y - x) * t;
    let ml = |x: crate::poses::Limb, y: crate::poses::Limb| limb(m(x.swing, y.swing), m(x.bend, y.bend));
    let near = if t < 0.5 { a } else { b };
    let (p, q) = (&a.pose, &b.pose);
    Key {
        pose: Pose {
            lean: m(p.lean, q.lean),
            lift: m(p.lift, q.lift),
            front_leg: ml(p.front_leg, q.front_leg),
            back_leg: ml(p.back_leg, q.back_leg),
            front_arm: ml(p.front_arm, q.front_arm),
            back_arm: ml(p.back_arm, q.back_arm),
            hair_trail: m(p.hair_trail, q.hair_trail),
            hair_lift: m(p.hair_lift, q.hair_lift),
            spin: m(p.spin, q.spin),
            aim: None,
            ..near.pose
        },
        w: m(a.w, b.w),
        w2: m(a.w2, b.w2),
    }
}

/// Which two key poses each of an attack's 8 frames sits between, and how
/// far along: a slow gather, a snap into the hit, a hold, a soft landing.
/// Key 0 is the wind-up, 1 the hit, 2 the follow-through, 3 the settle.
pub const TWEEN: [(usize, usize, f32); 8] = [(3, 0, 0.55), (0, 0, 0.0), (0, 1, 0.5), (1, 1, 0.0), (1, 2, 0.5), (2, 2, 0.0), (2, 3, 0.5), (3, 3, 0.0)];
/// The frame on which an attack connects.
pub const HIT_FRAME: u8 = 3;

// =================================================================== how a class carries itself

/// How the arms move while running.
#[derive(Clone, Copy, Debug)]
pub enum Arms {
    /// Swinging opposite the legs: (how far, elbow bend).
    Pump(f32, f32),
    /// Held in place: front arm, back arm, weapon angle, off-hand weapon.
    Hold(L, L, f32, f32),
}

#[derive(Clone, Copy, Debug)]
pub struct Gait {
    pub lean: f32,
    /// Stride length and knee lift (1.0 = an ordinary run).
    pub stride: f32,
    pub knee: f32,
    /// How far the body bounces at the top of each step.
    pub bounce: f32,
    /// Floating: hover this far off the ground, legs trailing.
    pub hover: f32,
    pub arms: Arms,
}

pub struct Body {
    /// Relaxed standing, and the class's little habit (two key poses) that
    /// it does now and then.
    pub idle: Key,
    pub habit: [Key; 2],
    /// How the battle stance moves: lift on each of its 4 beats, and how
    /// much it rocks forward and back.
    pub bob: [f32; 4],
    pub rock: f32,
    pub gait: Gait,
    /// Leaving the ground, near the top.
    pub up: [Key; 2],
    /// Coming down, about to land.
    pub down: [Key; 2],
    pub dodge: [Key; 3],
    /// The jump you do in mid-air.
    pub air: [Key; 4],
}

const PUMP: Gait = Gait { lean: 14.0, stride: 1.0, knee: 1.0, bounce: 1.5, hover: 0.0, arms: Arms::Pump(0.9, 100.0) };

/// Everyone starts here: an eager beginner, all elbows.
const NOVICE: Body = Body {
    idle: k(1.0, 0.0, (5.0, 6.0), (-5.0, 5.0), (8.0, 14.0), (-6.0, 10.0), 28.0),
    // rests the stick on a shoulder and looks about
    habit: [
        k(-3.0, 0.0, (7.0, 5.0), (-7.0, 5.0), (20.0, 128.0), (-20.0, 95.0), 205.0),
        k(-5.0, 0.0, (7.0, 5.0), (-7.0, 5.0), (24.0, 126.0), (-24.0, 98.0), 212.0).shut(),
    ],
    bob: [0.0, 0.5, 1.0, 0.5],
    rock: 2.0,
    gait: PUMP,
    up: [
        k(6.0, 0.0, (55.0, 95.0), (-5.0, 50.0), (150.0, 20.0), (-35.0, 60.0), 175.0).air().hair(0.2, -0.4),
        k(4.0, 0.0, (60.0, 100.0), (25.0, 90.0), (110.0, 40.0), (-60.0, 40.0), 150.0).air().hair(0.2, 0.2),
    ],
    down: [
        k(4.0, 0.0, (25.0, 45.0), (-15.0, 35.0), (95.0, 30.0), (-80.0, 25.0), 120.0).air().hair(0.3, 0.8),
        k(2.0, 0.0, (12.0, 22.0), (-10.0, 15.0), (115.0, 20.0), (-105.0, 20.0), 140.0).air().hair(0.3, 1.0),
    ],
    // a scrambling dive
    dodge: [
        k(30.0, 0.0, (55.0, 85.0), (-35.0, 40.0), (60.0, 50.0), (40.0, 60.0), 100.0).hair(1.0, 0.0),
        k(40.0, 0.0, (45.0, 95.0), (-50.0, 25.0), (70.0, 30.0), (55.0, 30.0), 105.0).hair(1.2, 0.2).shut(),
        k(20.0, 0.0, (35.0, 70.0), (-30.0, 40.0), (30.0, 80.0), (10.0, 80.0), 90.0).hair(0.6, 0.0),
    ],
    air: [
        k(8.0, 0.0, (70.0, 110.0), (30.0, 100.0), (60.0, 60.0), (-60.0, 40.0), 110.0).air(),
        k(0.0, 0.0, (40.0, 60.0), (-30.0, 50.0), (150.0, 10.0), (140.0, 10.0), 170.0).air().shout(),
        k(-4.0, 0.0, (55.0, 80.0), (-35.0, 70.0), (165.0, 10.0), (150.0, 10.0), 185.0).air(),
        k(4.0, 0.0, (40.0, 70.0), (0.0, 60.0), (110.0, 30.0), (-80.0, 30.0), 140.0).air(),
    ],
};

/// Vanguard: heavy boots, shield always between you and the world.
const VANGUARD: Body = Body {
    // sword tip resting on the ground, chest out
    idle: k(-2.0, 0.0, (12.0, 4.0), (-12.0, 4.0), (22.0, 52.0), (10.0, 62.0), 10.0),
    // raps the sword against the shield
    habit: [
        k(-4.0, 0.0, (12.0, 4.0), (-12.0, 4.0), (42.0, 100.0), (44.0, 66.0), 170.0),
        k(2.0, 0.0, (12.0, 8.0), (-12.0, 8.0), (52.0, 66.0), (50.0, 66.0), 140.0).shout(),
    ],
    bob: [0.0, 0.0, -0.8, -0.8],
    rock: 1.0,
    gait: Gait { lean: 9.0, stride: 0.82, knee: 0.85, bounce: 0.6, hover: 0.0, arms: Arms::Hold((-42.0, 18.0), (46.0, 70.0), -58.0, 0.0) },
    up: [
        k(4.0, 0.0, (62.0, 80.0), (-20.0, 30.0), (-30.0, 30.0), (60.0, 80.0), -40.0).air().hair(0.2, -0.4),
        k(2.0, 0.0, (55.0, 90.0), (5.0, 60.0), (-20.0, 50.0), (70.0, 75.0), 10.0).air(),
    ],
    down: [
        k(8.0, 0.0, (30.0, 40.0), (-10.0, 30.0), (150.0, 30.0), (50.0, 70.0), 215.0).air().hair(0.2, 0.7),
        k(12.0, 0.0, (22.0, 30.0), (-14.0, 20.0), (140.0, 30.0), (40.0, 70.0), 205.0).air().hair(0.2, 0.9),
    ],
    // a shoulder charge behind the shield
    dodge: [
        k(18.0, 0.0, (40.0, 60.0), (-40.0, 20.0), (-60.0, 20.0), (66.0, 50.0), -70.0).hair(0.8, 0.0),
        k(26.0, 0.0, (52.0, 62.0), (-52.0, 8.0), (-66.0, 14.0), (72.0, 34.0), -74.0).hair(1.2, 0.0),
        k(10.0, 0.0, (26.0, 40.0), (-26.0, 20.0), (-20.0, 40.0), (50.0, 70.0), -20.0).hair(0.4, 0.0),
    ],
    // plants a foot on thin air and heaves
    air: [
        k(14.0, -2.0, (80.0, 120.0), (45.0, 120.0), (-40.0, 30.0), (50.0, 90.0), -30.0).air(),
        k(0.0, 0.0, (30.0, 20.0), (-20.0, 20.0), (40.0, 20.0), (80.0, 60.0), 60.0).air().shout(),
        k(-4.0, 0.0, (60.0, 90.0), (-20.0, 40.0), (150.0, 10.0), (90.0, 60.0), 175.0).air(),
        k(2.0, 0.0, (45.0, 70.0), (0.0, 50.0), (140.0, 30.0), (70.0, 70.0), 200.0).air(),
    ],
};

/// Duskblade: low, quiet, blades held backward along the forearm.
const DUSKBLADE: Body = Body {
    idle: k(12.0, 0.0, (22.0, 34.0), (-16.0, 30.0), (-10.0, 22.0), (12.0, 20.0), -40.0).w2(-25.0),
    // flips a dagger and catches it
    habit: [
        k(8.0, 0.0, (22.0, 30.0), (-16.0, 28.0), (30.0, 96.0), (12.0, 20.0), 260.0).w2(-25.0),
        k(8.0, 0.0, (22.0, 30.0), (-16.0, 28.0), (36.0, 90.0), (12.0, 20.0), 480.0).w2(-25.0),
    ],
    bob: [0.0, -0.6, -1.2, -0.6],
    rock: 5.0,
    // the shadow run: chest low, arms streaming behind
    gait: Gait { lean: 34.0, stride: 1.18, knee: 0.9, bounce: 0.4, hover: 0.0, arms: Arms::Hold((-112.0, 8.0), (-98.0, 6.0), -80.0, -64.0) },
    up: [
        k(18.0, 0.0, (72.0, 120.0), (-34.0, 20.0), (-70.0, 20.0), (-60.0, 20.0), -60.0).air().hair(0.4, -0.5),
        k(24.0, 0.0, (78.0, 130.0), (50.0, 130.0), (-60.0, 30.0), (-50.0, 30.0), -50.0).air().hair(0.4, 0.1),
    ],
    down: [
        k(16.0, 0.0, (48.0, 90.0), (-28.0, 60.0), (-90.0, 14.0), (-80.0, 14.0), -90.0).air().hair(0.3, 0.8),
        k(20.0, 0.0, (40.0, 70.0), (-20.0, 60.0), (-110.0, 10.0), (-96.0, 10.0), -110.0).air().hair(0.3, 1.0),
    ],
    // slides under the blow, almost flat
    dodge: [
        k(42.0, 0.0, (60.0, 90.0), (-50.0, 30.0), (-100.0, 10.0), (-90.0, 10.0), -80.0).hair(1.2, 0.0),
        k(52.0, 0.0, (74.0, 112.0), (-66.0, 10.0), (-120.0, 6.0), (-108.0, 6.0), -96.0).hair(1.4, 0.1),
        k(34.0, 0.0, (44.0, 80.0), (-36.0, 40.0), (-70.0, 20.0), (-60.0, 20.0), -60.0).hair(0.8, 0.0),
    ],
    // a tight forward somersault
    air: [
        k(20.0, 0.0, (90.0, 130.0), (80.0, 130.0), (40.0, 60.0), (50.0, 60.0), 40.0).air().spin(40.0),
        k(34.0, 0.0, (110.0, 140.0), (104.0, 140.0), (50.0, 60.0), (56.0, 60.0), 30.0).air().spin(150.0),
        k(34.0, 0.0, (110.0, 140.0), (104.0, 140.0), (50.0, 60.0), (56.0, 60.0), 30.0).air().spin(270.0),
        k(18.0, 0.0, (60.0, 90.0), (-20.0, 60.0), (-70.0, 20.0), (-60.0, 20.0), -60.0).air().spin(360.0),
    ],
};

/// Stormfist: never still, always on the balls of the feet.
const STORMFIST: Body = Body {
    idle: k(8.0, 0.0, (18.0, 16.0), (-14.0, 20.0), (14.0, 40.0), (-20.0, 34.0), 40.0),
    // shadow-boxes: one, two
    habit: [
        k(8.0, 0.0, (18.0, 18.0), (-16.0, 18.0), (84.0, 4.0), (40.0, 130.0), 90.0).shout(),
        k(10.0, 0.0, (18.0, 18.0), (-16.0, 18.0), (36.0, 132.0), (84.0, 4.0), 90.0),
    ],
    bob: [0.0, 2.6, 0.0, 1.6],
    rock: 4.0,
    // knees high, fists up, like a sprinter out of the blocks
    gait: Gait { lean: 10.0, stride: 1.05, knee: 1.25, bounce: 2.4, hover: 0.0, arms: Arms::Pump(1.25, 118.0) },
    up: [
        k(-4.0, 0.0, (96.0, 120.0), (-14.0, 20.0), (164.0, 10.0), (20.0, 130.0), 170.0).air().hair(0.2, -0.5),
        k(2.0, 0.0, (92.0, 130.0), (20.0, 90.0), (120.0, 60.0), (30.0, 130.0), 170.0).air(),
    ],
    down: [
        k(6.0, 0.0, (70.0, 110.0), (-16.0, 60.0), (30.0, 130.0), (44.0, 126.0), 90.0).air().hair(0.2, 0.7),
        k(8.0, 0.0, (40.0, 60.0), (-10.0, 40.0), (30.0, 128.0), (44.0, 126.0), 90.0).air().hair(0.2, 0.9),
    ],
    // slips the punch: leans right back, then weaves up
    dodge: [
        k(-20.0, 0.0, (28.0, 40.0), (-24.0, 60.0), (40.0, 130.0), (50.0, 126.0), 90.0).hair(-0.3, 0.1),
        k(-34.0, 0.0, (40.0, 56.0), (-14.0, 88.0), (46.0, 132.0), (56.0, 128.0), 90.0).hair(-0.4, 0.2),
        k(14.0, 0.0, (34.0, 66.0), (-26.0, 60.0), (34.0, 134.0), (46.0, 130.0), 90.0).hair(0.6, 0.0),
    ],
    // a backflip kick
    air: [
        k(10.0, 0.0, (100.0, 110.0), (60.0, 120.0), (50.0, 100.0), (50.0, 100.0), 90.0).air().spin(-30.0),
        k(-10.0, 0.0, (110.0, 10.0), (60.0, 100.0), (-40.0, 40.0), (-50.0, 40.0), 0.0).air().spin(-130.0).shout(),
        k(0.0, 0.0, (100.0, 130.0), (90.0, 130.0), (40.0, 110.0), (40.0, 110.0), 90.0).air().spin(-250.0),
        k(4.0, 0.0, (70.0, 110.0), (0.0, 80.0), (30.0, 130.0), (44.0, 126.0), 90.0).air().spin(-360.0),
    ],
};

/// Windrunner: light and springy, bow never far from the ready.
const WINDRUNNER: Body = Body {
    idle: k(-1.0, 0.0, (9.0, 3.0), (-3.0, 12.0), (12.0, 20.0), (-10.0, 14.0), 28.0),
    // tests the wind with a raised hand
    habit: [
        k(-4.0, 0.0, (9.0, 3.0), (-3.0, 12.0), (12.0, 22.0), (118.0, 40.0), 28.0).hair(0.3, 0.1),
        k(-7.0, 0.0, (9.0, 3.0), (-3.0, 12.0), (12.0, 22.0), (138.0, 24.0), 28.0).hair(0.6, 0.2).shut(),
    ],
    bob: [0.0, 1.0, 1.4, 0.6],
    rock: 1.5,
    // long bounding strides, bow trailing low
    gait: Gait { lean: 16.0, stride: 1.28, knee: 0.8, bounce: 3.0, hover: 0.0, arms: Arms::Hold((-34.0, 14.0), (40.0, 84.0), 64.0, 0.0) },
    // a deer's leap: front leg reaching, back leg stretched
    up: [
        k(8.0, 0.0, (78.0, 34.0), (-52.0, 20.0), (40.0, 20.0), (-70.0, 20.0), 70.0).air().hair(0.4, -0.3),
        k(4.0, 0.0, (84.0, 22.0), (-66.0, 16.0), (70.0, 14.0), (-90.0, 14.0), 92.0).air().hair(0.4, 0.2),
    ],
    down: [
        k(2.0, 0.0, (50.0, 30.0), (-40.0, 40.0), (100.0, 14.0), (-100.0, 14.0), 110.0).air().hair(0.3, 0.8),
        k(0.0, 0.0, (20.0, 14.0), (-24.0, 50.0), (120.0, 14.0), (-116.0, 14.0), 120.0).air().hair(0.3, 1.0),
    ],
    // a neat forward roll
    dodge: [
        k(40.0, -2.0, (90.0, 130.0), (60.0, 120.0), (60.0, 60.0), (60.0, 50.0), 60.0).air().spin(70.0),
        k(44.0, -9.0, (108.0, 142.0), (100.0, 142.0), (60.0, 70.0), (64.0, 60.0), 40.0).air().spin(190.0),
        k(30.0, -4.0, (80.0, 120.0), (40.0, 110.0), (40.0, 60.0), (30.0, 60.0), 60.0).air().spin(330.0),
    ],
    // a pirouette on the wind
    air: [
        k(4.0, 0.0, (20.0, 60.0), (0.0, 20.0), (60.0, 60.0), (60.0, 60.0), 80.0).air(),
        k(0.0, 1.0, (30.0, 110.0), (0.0, 4.0), (150.0, 20.0), (140.0, 20.0), 170.0).air().turn(),
        k(0.0, 2.0, (30.0, 110.0), (0.0, 4.0), (165.0, 10.0), (155.0, 10.0), 180.0).air(),
        k(4.0, 0.0, (70.0, 30.0), (-50.0, 20.0), (90.0, 14.0), (-90.0, 14.0), 100.0).air(),
    ],
};

/// Aethermancer: feet barely touch the floor.
const AETHERMANCER: Body = Body {
    idle: k(-3.0, 2.0, (8.0, 14.0), (-4.0, 22.0), (16.0, 30.0), (-14.0, 16.0), 178.0).hair(0.1, 0.25),
    // lets the staff hang in the air and stirs the air under it
    habit: [
        k(-6.0, 2.6, (10.0, 18.0), (-6.0, 30.0), (60.0, 40.0), (50.0, 60.0), 160.0).hair(0.1, 0.4),
        k(-6.0, 3.0, (10.0, 18.0), (-6.0, 30.0), (66.0, 34.0), (74.0, 40.0), 200.0).hair(0.1, 0.5).shut(),
    ],
    bob: [2.0, 3.2, 4.4, 3.2],
    rock: 1.5,
    // gliding, robes and staff behind
    gait: Gait { lean: 22.0, stride: 0.0, knee: 0.0, bounce: 1.2, hover: 5.0, arms: Arms::Hold((-54.0, 20.0), (62.0, 24.0), -70.0, 0.0) },
    up: [
        k(-2.0, 0.0, (14.0, 30.0), (-10.0, 40.0), (150.0, 14.0), (-30.0, 24.0), 178.0).air().hair(0.1, -0.5),
        k(-4.0, 0.0, (24.0, 50.0), (-6.0, 60.0), (130.0, 20.0), (-60.0, 20.0), 178.0).air().hair(0.1, 0.1),
    ],
    down: [
        k(-4.0, 0.0, (16.0, 24.0), (-16.0, 30.0), (100.0, 20.0), (-100.0, 14.0), 176.0).air().hair(0.1, 0.9),
        k(-2.0, 0.0, (8.0, 12.0), (-10.0, 26.0), (90.0, 26.0), (-110.0, 12.0), 176.0).air().hair(0.1, 1.2),
    ],
    // folds in on itself and drifts away
    dodge: [
        k(16.0, 4.0, (10.0, 50.0), (-16.0, 60.0), (30.0, 100.0), (40.0, 100.0), 170.0).air().hair(1.0, 0.2).shut(),
        k(28.0, 5.0, (-6.0, 50.0), (-26.0, 60.0), (30.0, 116.0), (40.0, 112.0), 150.0).air().hair(1.5, 0.3).shut(),
        k(8.0, 3.0, (10.0, 30.0), (-10.0, 40.0), (60.0, 40.0), (-50.0, 30.0), 170.0).air().hair(0.6, 0.2),
    ],
    // staff held level, lifted by it
    air: [
        k(6.0, 0.0, (30.0, 80.0), (10.0, 80.0), (60.0, 30.0), (60.0, 30.0), 100.0).air(),
        k(-6.0, 1.0, (10.0, 20.0), (-14.0, 40.0), (172.0, 6.0), (168.0, 6.0), 92.0).air().hair(0.0, -0.8).shout(),
        k(-6.0, 2.0, (14.0, 30.0), (-10.0, 50.0), (176.0, 4.0), (170.0, 4.0), 90.0).air().hair(0.0, -0.4),
        k(-4.0, 0.0, (20.0, 40.0), (-10.0, 50.0), (130.0, 20.0), (-60.0, 20.0), 170.0).air().hair(0.0, 0.3),
    ],
};

/// Gunslinger: loose hips, big hat energy.
const GUNSLINGER: Body = Body {
    // weight on one leg, guns hanging
    idle: k(-6.0, 0.0, (16.0, 2.0), (-4.0, 8.0), (-8.0, 30.0), (-16.0, 34.0), 20.0).w2(18.0),
    // twirls a pistol
    habit: [
        k(-8.0, 0.0, (16.0, 2.0), (-4.0, 8.0), (24.0, 70.0), (-20.0, 60.0), 240.0).w2(18.0),
        k(-8.0, 0.0, (16.0, 2.0), (-4.0, 8.0), (28.0, 72.0), (-20.0, 60.0), 460.0).w2(18.0).shut(),
    ],
    bob: [0.0, 0.8, 0.0, 0.8],
    rock: 6.0,
    // a swaggering jog, both barrels up by the ears
    gait: Gait { lean: 2.0, stride: 1.1, knee: 1.1, bounce: 2.0, hover: 0.0, arms: Arms::Hold((52.0, 116.0), (30.0, 124.0), 176.0, 170.0) },
    up: [
        k(-10.0, 0.0, (80.0, 60.0), (-30.0, 70.0), (110.0, 10.0), (-100.0, 10.0), 110.0).air().w2(-90.0).hair(0.3, -0.4),
        k(-14.0, 0.0, (88.0, 80.0), (-40.0, 90.0), (120.0, 10.0), (-110.0, 10.0), 124.0).air().w2(-100.0).hair(0.3, 0.1),
    ],
    down: [
        k(-6.0, 0.0, (40.0, 40.0), (-30.0, 60.0), (50.0, 10.0), (20.0, 10.0), 40.0).air().w2(16.0).hair(0.3, 0.7),
        k(-2.0, 0.0, (30.0, 40.0), (-20.0, 50.0), (40.0, 10.0), (10.0, 10.0), 30.0).air().w2(6.0).hair(0.3, 0.9),
    ],
    // a cartwheel
    dodge: [
        k(20.0, 0.0, (70.0, 10.0), (-40.0, 10.0), (150.0, 0.0), (130.0, 0.0), 160.0).air().spin(60.0),
        k(4.0, -3.0, (40.0, 4.0), (-44.0, 4.0), (170.0, 0.0), (160.0, 0.0), 170.0).air().spin(180.0),
        k(0.0, 0.0, (40.0, 20.0), (-50.0, 20.0), (120.0, 20.0), (-90.0, 20.0), 130.0).air().spin(310.0),
    ],
    // a lazy sideways flip
    air: [
        k(-10.0, 0.0, (90.0, 60.0), (-10.0, 60.0), (100.0, 10.0), (-90.0, 10.0), 100.0).air().w2(-90.0).spin(-40.0),
        k(-10.0, 0.0, (70.0, 40.0), (-40.0, 50.0), (110.0, 0.0), (-100.0, 0.0), 110.0).air().w2(-100.0).spin(-150.0),
        k(-10.0, 0.0, (70.0, 40.0), (-40.0, 50.0), (110.0, 0.0), (-100.0, 0.0), 110.0).air().w2(-100.0).spin(-260.0).shout(),
        k(-8.0, 0.0, (60.0, 60.0), (-30.0, 70.0), (100.0, 10.0), (-90.0, 10.0), 110.0).air().w2(-90.0).spin(-360.0),
    ],
};

// ------------------------------------------------------------- advanced classes

/// Berserker: hunched under the blade.
const BERSERKER: Body = Body {
    idle: k(16.0, 0.0, (22.0, 24.0), (-20.0, 20.0), (24.0, 36.0), (32.0, 28.0), 36.0),
    habit: [
        k(24.0, 0.0, (24.0, 36.0), (-22.0, 32.0), (18.0, 40.0), (26.0, 32.0), 34.0).shut(),
        k(4.0, 0.0, (22.0, 14.0), (-20.0, 14.0), (40.0, 80.0), (30.0, 80.0), 150.0).shout(),
    ],
    bob: [0.0, -1.0, -2.0, -1.0],
    rock: 4.0,
    // drags the greatsword through the dirt
    gait: Gait { lean: 30.0, stride: 1.12, knee: 0.95, bounce: 1.2, hover: 0.0, arms: Arms::Hold((-66.0, 10.0), (-30.0, 40.0), -58.0, 0.0) },
    ..VANGUARD
};

/// Paladin: parade straight, greatshield first.
const PALADIN: Body = Body {
    idle: k(-4.0, 0.0, (6.0, 2.0), (-6.0, 2.0), (30.0, 112.0), (34.0, 52.0), 178.0),
    // bows the head over the blade
    habit: [
        k(2.0, 0.0, (6.0, 2.0), (-6.0, 2.0), (40.0, 112.0), (34.0, 52.0), 180.0).shut(),
        k(8.0, 0.0, (6.0, 6.0), (-6.0, 6.0), (44.0, 112.0), (34.0, 52.0), 182.0).shut(),
    ],
    gait: Gait { lean: 4.0, stride: 0.72, knee: 1.15, bounce: 0.4, hover: 0.0, arms: Arms::Hold((26.0, 116.0), (52.0, 50.0), 184.0, 0.0) },
    ..VANGUARD
};

/// Surge Monk: the nunchucks never stop.
const SURGE_MONK: Body = Body {
    idle: k(-2.0, 0.0, (12.0, 10.0), (-10.0, 12.0), (12.0, 48.0), (14.0, 60.0), 30.0),
    habit: [
        k(-2.0, 0.0, (14.0, 14.0), (-12.0, 14.0), (150.0, 40.0), (20.0, 90.0), 260.0),
        k(4.0, 0.0, (14.0, 14.0), (-12.0, 14.0), (50.0, 60.0), (20.0, 90.0), 20.0).shout(),
    ],
    bob: [0.0, 3.2, 0.6, 3.2],
    gait: Gait { lean: 18.0, stride: 1.2, knee: 1.1, bounce: 1.6, hover: 0.0, arms: Arms::Hold((-60.0, 40.0), (50.0, 110.0), -100.0, 0.0) },
    ..STORMFIST
};

/// Warlord: a general on the march.
const WARLORD: Body = Body {
    idle: k(-5.0, 0.0, (14.0, 2.0), (-14.0, 2.0), (56.0, 20.0), (-26.0, 100.0), 178.0),
    habit: [
        k(-7.0, 0.0, (14.0, 2.0), (-14.0, 2.0), (80.0, 40.0), (-26.0, 100.0), 178.0),
        k(-3.0, 0.0, (14.0, 6.0), (-14.0, 6.0), (54.0, 20.0), (-26.0, 100.0), 178.0).shout(),
    ],
    bob: [0.0, 0.0, -0.6, -0.6],
    rock: 1.0,
    gait: Gait { lean: 8.0, stride: 0.95, knee: 0.9, bounce: 0.8, hover: 0.0, arms: Arms::Hold((-26.0, 30.0), (30.0, 60.0), 118.0, 0.0) },
    ..STORMFIST
};

/// Umbral Ninja: one hand always on the hilt.
const NINJA: Body = Body {
    idle: k(6.0, 0.0, (16.0, 18.0), (-12.0, 16.0), (-18.0, 40.0), (16.0, 34.0), -62.0),
    habit: [
        k(12.0, 0.0, (28.0, 44.0), (-24.0, 40.0), (-26.0, 60.0), (30.0, 60.0), -72.0),
        k(14.0, 0.0, (30.0, 50.0), (-26.0, 44.0), (-20.0, 64.0), (34.0, 62.0), -66.0).shut(),
    ],
    gait: Gait { lean: 40.0, stride: 1.25, knee: 0.85, bounce: 0.2, hover: 0.0, arms: Arms::Hold((-70.0, 20.0), (-104.0, 6.0), -84.0, 0.0) },
    ..DUSKBLADE
};

/// Soul Reaper: slouches along with the sickle over a shoulder.
const REAPER: Body = Body {
    idle: k(16.0, 0.0, (14.0, 18.0), (-8.0, 14.0), (18.0, 122.0), (6.0, 8.0), 226.0),
    habit: [
        k(10.0, 0.0, (14.0, 18.0), (-8.0, 14.0), (18.0, 122.0), (60.0, 60.0), 226.0),
        k(10.0, 0.0, (14.0, 18.0), (-8.0, 14.0), (18.0, 122.0), (100.0, 30.0), 230.0).shut(),
    ],
    bob: [0.6, 1.4, 0.6, -0.4],
    gait: Gait { lean: 26.0, stride: 1.35, knee: 0.6, bounce: 2.2, hover: 0.0, arms: Arms::Hold((24.0, 116.0), (-60.0, 10.0), 232.0, 0.0) },
    ..DUSKBLADE
};

/// Witch Hunter: stalks, crossbow at the shoulder.
const WITCH_HUNTER: Body = Body {
    idle: k(2.0, 0.0, (12.0, 6.0), (-10.0, 6.0), (4.0, 64.0), (30.0, 40.0), 48.0),
    habit: [
        k(0.0, 0.0, (12.0, 6.0), (-10.0, 6.0), (24.0, 100.0), (50.0, 50.0), 150.0),
        k(6.0, 0.0, (12.0, 8.0), (-10.0, 8.0), (50.0, 60.0), (66.0, 30.0), 92.0),
    ],
    bob: [0.0, 0.0, -0.8, -0.8],
    gait: Gait { lean: 12.0, stride: 0.86, knee: 0.7, bounce: 0.3, hover: 0.0, arms: Arms::Hold((24.0, 74.0), (62.0, 30.0), 72.0, 0.0) },
    ..WINDRUNNER
};

/// Beast Master: moves like the animals do.
const BEAST_MASTER: Body = Body {
    idle: k(10.0, 0.0, (24.0, 32.0), (-20.0, 34.0), (14.0, 24.0), (20.0, 20.0), 30.0),
    habit: [
        k(22.0, 0.0, (34.0, 66.0), (-24.0, 60.0), (14.0, 24.0), (30.0, 10.0), 30.0),
        k(-8.0, 0.0, (18.0, 14.0), (-16.0, 16.0), (14.0, 24.0), (100.0, 80.0), 30.0).shout(),
    ],
    bob: [0.0, -1.0, -2.0, -1.0],
    rock: 5.0,
    // a wolf's lope, chest near the ground
    gait: Gait { lean: 46.0, stride: 1.4, knee: 1.0, bounce: 2.6, hover: 0.0, arms: Arms::Pump(1.1, 24.0) },
    ..WINDRUNNER
};

/// Oracle: sits on nothing, legs crossed.
const ORACLE: Body = Body {
    idle: k(-2.0, 1.0, (76.0, 128.0), (62.0, 140.0), (10.0, 60.0), (-20.0, 40.0), 60.0).air().hair(0.0, 0.3),
    habit: [
        k(-4.0, 2.0, (76.0, 128.0), (62.0, 140.0), (70.0, 60.0), (66.0, 60.0), 150.0).air().hair(0.0, 0.5).shut(),
        k(-6.0, 3.0, (76.0, 128.0), (62.0, 140.0), (110.0, 50.0), (106.0, 50.0), 180.0).air().hair(0.0, 0.6).shut(),
    ],
    gait: Gait { lean: 14.0, stride: 0.0, knee: 2.0, bounce: 1.4, hover: 3.0, arms: Arms::Hold((40.0, 40.0), (-70.0, 20.0), 80.0, 0.0) },
    ..AETHERMANCER
};

/// Gambler: leaning on a wall that isn't there.
const GAMBLER: Body = Body {
    idle: k(-10.0, 0.0, (18.0, 0.0), (2.0, 20.0), (30.0, 100.0), (-18.0, 60.0), 150.0),
    // riffles the deck from hand to hand
    habit: [
        k(-8.0, 0.0, (18.0, 0.0), (2.0, 20.0), (40.0, 96.0), (50.0, 70.0), 140.0),
        k(-8.0, 0.0, (18.0, 0.0), (2.0, 20.0), (84.0, 60.0), (20.0, 60.0), 170.0).shut(),
    ],
    bob: [0.0, 0.6, 0.0, 0.6],
    rock: 5.0,
    // strolls, even in a hurry
    gait: Gait { lean: -6.0, stride: 1.05, knee: 0.7, bounce: 1.6, hover: 0.0, arms: Arms::Hold((34.0, 100.0), (-30.0, 50.0), 150.0, 0.0) },
    up: GUNSLINGER.up,
    down: GUNSLINGER.down,
    dodge: [
        k(-16.0, 0.0, (40.0, 20.0), (-20.0, 30.0), (100.0, 40.0), (-60.0, 40.0), 150.0),
        k(-24.0, 2.0, (50.0, 10.0), (-10.0, 60.0), (120.0, 30.0), (-80.0, 30.0), 160.0).turn(),
        k(-10.0, 0.0, (24.0, 10.0), (-14.0, 30.0), (60.0, 80.0), (-40.0, 50.0), 150.0),
    ],
    air: WINDRUNNER.air,
};

/// Engineer: a big gun and a bigger backpack.
const ENGINEER: Body = Body {
    idle: k(-7.0, 0.0, (14.0, 8.0), (-14.0, 8.0), (-10.0, 60.0), (30.0, 40.0), 112.0),
    // thumps the cannon until it stops rattling
    habit: [
        k(-2.0, 0.0, (14.0, 10.0), (-14.0, 10.0), (36.0, 70.0), (110.0, 60.0), 96.0),
        k(6.0, 0.0, (14.0, 14.0), (-14.0, 14.0), (34.0, 68.0), (66.0, 40.0), 92.0).shut(),
    ],
    bob: [0.0, 0.0, -1.0, -1.0],
    rock: 2.0,
    // waddles under the weight
    gait: Gait { lean: -4.0, stride: 0.7, knee: 0.8, bounce: 1.4, hover: 0.0, arms: Arms::Hold((0.0, 84.0), (40.0, 60.0), 138.0, 0.0) },
    dodge: NOVICE.dodge,
    air: VANGUARD.air,
    ..GUNSLINGER
};

/// Sniper: quiet, compact, patient.
const SNIPER: Body = Body {
    idle: k(-4.0, 0.0, (6.0, 2.0), (-6.0, 2.0), (-8.0, 30.0), (6.0, 14.0), 176.0),
    habit: [
        k(8.0, 0.0, (30.0, 60.0), (-20.0, 80.0), (20.0, 90.0), (60.0, 50.0), 100.0),
        k(10.0, 0.0, (32.0, 64.0), (-20.0, 84.0), (24.0, 88.0), (64.0, 46.0), 90.0).shut(),
    ],
    bob: [0.0, 0.0, -0.4, -0.4],
    rock: 0.5,
    gait: Gait { lean: 26.0, stride: 0.95, knee: 0.75, bounce: 0.2, hover: 0.0, arms: Arms::Hold((2.0, 74.0), (40.0, 60.0), 60.0, 0.0) },
    dodge: WINDRUNNER.dodge,
    air: VANGUARD.air,
    ..GUNSLINGER
};

/// How the owner of this weapon moves.
pub fn body(w: Option<Weapon>) -> &'static Body {
    use Weapon::*;
    match w {
        None | Some(Club | Stick | WoodSword) => &NOVICE,
        Some(SwordShield) => &VANGUARD,
        Some(TwinDaggers) => &DUSKBLADE,
        Some(Gauntlets) => &STORMFIST,
        Some(Bow) => &WINDRUNNER,
        Some(Staff) => &AETHERMANCER,
        Some(DualPistols) => &GUNSLINGER,
        Some(Greatsword) => &BERSERKER,
        Some(Greatshield) => &PALADIN,
        Some(Nunchucks) => &SURGE_MONK,
        Some(WarStaff) => &WARLORD,
        Some(Katana) => &NINJA,
        Some(Kusarigama) => &REAPER,
        Some(Crossbow) => &WITCH_HUNTER,
        Some(Greatbow) => &BEAST_MASTER,
        Some(CosmicOrbs) => &ORACLE,
        Some(Cards) => &GAMBLER,
        Some(HandCannon) => &ENGINEER,
        Some(OmniRifle) => &SNIPER,
    }
}

/// Idle frames: 0-2 breathe, 3 blinks, 4-7 the class's habit.
pub fn idle(w: Option<Weapon>, frame: usize) -> Key {
    let b = body(w);
    let breathe = |t: f32| {
        let mut i = b.idle;
        i.pose.front_leg.bend += 3.0 * t;
        i.pose.back_leg.bend += 3.0 * t;
        i.pose.front_arm.swing -= t;
        i.pose.back_arm.swing += t;
        i.pose.hair_lift += 0.12 * t;
        if i.pose.lift > 0.0 {
            i.pose.lift += 0.9 * t; // hoverers bob
        }
        i
    };
    match frame % 8 {
        0 => breathe(0.0),
        1 => breathe(0.5),
        2 => breathe(1.0),
        3 => breathe(0.0).shut(),
        4 => between(&b.idle, &b.habit[0], 0.55),
        5 => b.habit[0],
        6 => b.habit[1],
        _ => between(&b.habit[1], &b.idle, 0.6),
    }
}

/// The run cycle, bent to the class's way of running.
pub fn run(w: Option<Weapon>, frame: usize) -> Key {
    const SWING: [f32; 8] = [35.0, 22.0, 5.0, -15.0, -32.0, -18.0, 15.0, 40.0];
    const KNEE: [f32; 8] = [12.0, 22.0, 25.0, 35.0, 55.0, 105.0, 100.0, 45.0];
    let g = &body(w).gait;
    let f = frame % 8;
    let b = (f + 4) % 8;
    let wave = (f as f32 / 8.0 * std::f32::consts::TAU).sin();
    let step = [0.0, 0.2, 0.7, 1.0, 0.0, 0.2, 0.7, 1.0][f];
    let (fl, bl, lift) = if g.hover > 0.0 {
        // floating: legs trail, drifting apart and together. An Oracle
        // (knee > 1) keeps them folded.
        let folded = g.knee > 1.0;
        let (a, c) = if folded { ((70.0, 126.0), (56.0, 138.0)) } else { ((-16.0 + wave * 6.0, 26.0), (-34.0 - wave * 6.0, 30.0)) };
        (a, c, g.hover + wave * g.bounce)
    } else {
        ((SWING[f] * g.stride, KNEE[f] * g.knee), (SWING[b] * g.stride, KNEE[b] * g.knee), step * g.bounce)
    };
    let (fa, ba, w1, w2) = match g.arms {
        Arms::Pump(k, bend) => {
            let (fa, ba) = ((-SWING[f] * k + 12.0, bend), (-SWING[b] * k + 12.0, bend));
            (fa, ba, g.lean + fa.0 + fa.1 + 40.0, g.lean + ba.0 + ba.1 + 40.0)
        }
        Arms::Hold(fa, ba, w1, w2) => ((fa.0 + wave * 5.0, fa.1), (ba.0 - wave * 5.0, ba.1), w1 + wave * 4.0, w2 - wave * 4.0),
    };
    let mut key = k(g.lean, lift, fl, bl, fa, ba, w1).w2(w2).hair(1.0, 0.1 + 0.2 * step);
    if g.hover > 0.0 {
        key = key.air();
    }
    key
}

pub fn jump_up(w: Option<Weapon>, frame: usize) -> Key {
    let b = body(w);
    between(&b.up[0], &b.up[1], [0.0, 0.35, 0.7, 1.0][frame % 4])
}
pub fn fall(w: Option<Weapon>, frame: usize) -> Key {
    let b = body(w);
    match frame % 4 {
        0 => between(&b.up[1], &b.down[0], 0.6),
        1 => b.down[0],
        2 => between(&b.down[0], &b.down[1], 0.5),
        _ => b.down[1],
    }
}
pub fn dodge(w: Option<Weapon>, frame: usize) -> Key {
    let d = &body(w).dodge;
    match frame % 4 {
        0 => d[0],
        1 => between(&d[0], &d[1], 0.6),
        2 => d[1],
        _ => d[2],
    }
}
pub fn air_jump(w: Option<Weapon>, frame: usize) -> Key {
    let a = &body(w).air;
    let t = (frame % 8) as f32 / 7.0 * 3.0;
    let i = (t as usize).min(2);
    between(&a[i], &a[i + 1], t - i as f32)
}

// =================================================================== attacks and abilities

/// Which move each attack button uses.
pub fn motion_for(class: ClassId, job: Option<Job>, kind: AttackKind) -> Motion {
    use AttackKind::*;
    use Motion::*;
    // An advanced class's weapon changes how the everyday attacks are done.
    if let Some(m) = job.and_then(|j| job_motion(j, kind)) {
        return m;
    }
    match class {
        ClassId::Novice => match kind {
            LightNeutral => Jab,
            LightSide | AirSide => Thrust,
            LightDown => LegSweep,
            AirNeutral => AirHew,
            AirDown => Spike,
            HeavyNeutral => Uppercut,
            HeavySide => ShoulderBash,
            HeavyDown => Slam,
            AirHeavyNeutral => Rise,
            AirHeavyDown => Dive,
        },
        ClassId::Vanguard => match kind {
            LightNeutral => Hew,
            LightSide | AirSide => Thrust,
            LightDown => ShinCut,
            AirNeutral => AirHew,
            AirDown | AirHeavyDown => Plunge,
            HeavyNeutral => ShieldUp,
            HeavySide => ChargeCleave,
            HeavyDown => Earthsplit,
            AirHeavyNeutral => Rise,
        },
        ClassId::Duskblade => match kind {
            LightNeutral => TwinCut,
            LightSide | AirSide => Dart,
            LightDown => LegSlice,
            AirNeutral => Buzzsaw,
            AirDown => Spike,
            HeavyNeutral => KnifeFan,
            HeavySide => ShadowStep,
            HeavyDown => Scatter,
            AirHeavyNeutral => Corkscrew,
            AirHeavyDown => Nightfall,
        },
        ClassId::Stormfist => match kind {
            LightNeutral => OneTwo,
            LightSide | AirSide => Elbow,
            LightDown => LegSweep,
            AirNeutral => RoundKick,
            AirDown => Stomp,
            HeavyNeutral => RisingFist,
            HeavySide => Palm,
            HeavyDown => QuakeStomp,
            AirHeavyNeutral => DragonRise,
            AirHeavyDown => CometKick,
        },
        ClassId::Windrunner => match kind {
            LightNeutral => BowCuff,
            LightSide | AirSide => Shoot,
            LightDown => SlideKick,
            AirNeutral => BowTwirl,
            AirDown => Stomp,
            HeavyNeutral => SkyShot,
            HeavySide => LongDraw,
            HeavyDown => BackflipShot,
            AirHeavyNeutral => GaleLeap,
            AirHeavyDown => RainShot,
        },
        ClassId::Aethermancer => match kind {
            LightNeutral => StaffTwirl,
            LightSide | AirSide => Cast,
            LightDown => RuneSweep,
            AirNeutral => GustRing,
            AirDown => Plunge,
            HeavyNeutral => OrbPush,
            HeavySide => ArcFlick,
            HeavyDown => RuneBurst,
            AirHeavyNeutral => Levitate,
            AirHeavyDown => StarCall,
        },
        ClassId::Gunslinger => match kind {
            LightNeutral => PistolWhip,
            LightSide => HipShot,
            LightDown => SlideKick,
            AirNeutral => GunSpin,
            AirSide => SplitShot,
            AirDown => DownShot,
            HeavyNeutral => TwinVolley,
            HeavySide => Cartwheel,
            HeavyDown => BackflipShot,
            AirHeavyNeutral => Corkscrew,
            AirHeavyDown => RainShot,
        },
    }
}

/// The attacks an advanced class does its own way (None = like its base class).
fn job_motion(job: Job, kind: AttackKind) -> Option<Motion> {
    use AttackKind::*;
    use Motion::*;
    Some(match (job, kind) {
        (Job::Berserker, LightNeutral) => BigHew,
        (Job::Berserker, LightSide | HeavySide) => BigSweep,
        (Job::Berserker, HeavyNeutral) => BigRise,
        (Job::Berserker, HeavyDown | AirHeavyDown) => Cataclysm,
        (Job::Berserker, AirHeavyNeutral) => BigRise,
        (Job::Paladin, LightNeutral) => ShieldUp,
        (Job::Paladin, LightSide | HeavySide) => ShieldRush,
        (Job::Paladin, HeavyDown | AirHeavyDown) => ShieldDrop,
        (Job::SurgeMonk, LightNeutral) => ChuckEight,
        (Job::SurgeMonk, LightSide | AirSide) => ChuckLash,
        (Job::SurgeMonk, HeavySide) => ThunderRush,
        (Job::SurgeMonk, AirNeutral) => ChuckEight,
        (Job::Warlord, LightNeutral) => StaffCrack,
        (Job::Warlord, LightSide | HeavySide) => StaffLunge,
        (Job::Warlord, LightDown) => RuneSweep,
        (Job::Warlord, HeavyNeutral) => BigRise,
        (Job::Warlord, HeavyDown) => StaffCircle,
        (Job::Warlord, AirNeutral) => StaffCrack,
        (Job::Warlord, AirDown) => Plunge,
        (Job::UmbralNinja, LightNeutral) => QuickCut,
        (Job::UmbralNinja, LightSide | AirSide) => QuickCut,
        (Job::UmbralNinja, HeavySide) => Iai,
        (Job::SoulReaper, LightNeutral) => SickleHook,
        (Job::SoulReaper, LightSide | AirSide) => ChainThrow,
        (Job::SoulReaper, HeavySide) => SickleHook,
        (Job::SoulReaper, AirNeutral) => Spiral,
        (Job::SoulReaper, HeavyNeutral) => Whirl,
        (Job::WitchHunter, LightSide | AirSide) => Shoulder,
        (Job::WitchHunter, HeavySide | HeavyNeutral) => KneelShot,
        (Job::WitchHunter, HeavyDown) => TrapToss,
        (Job::BeastMaster, LightNeutral) => ClawSwipe,
        (Job::BeastMaster, AirDown) => Spike,
        (Job::BeastMaster, AirNeutral) => ClawSwipe,
        (Job::BeastMaster, HeavySide) => StampedeDraw,
        (Job::Oracle, LightSide | AirSide) => OrbFlick,
        (Job::Oracle, LightNeutral) => OrbFlick,
        (Job::Oracle, HeavySide) => OrbPush,
        (Job::Oracle, HeavyNeutral) => Converge,
        (Job::Oracle, AirHeavyDown) => Converge,
        (Job::Gambler, LightSide | AirSide) => CardFlick,
        (Job::Gambler, HeavySide | HeavyNeutral) => CardFan,
        (Job::Gambler, LightNeutral) => CardFlick,
        (Job::Gambler, HeavyDown) => Dice,
        (Job::Gambler, AirHeavyDown) => CardFan,
        (Job::Engineer, LightSide | AirSide) => CannonShot,
        (Job::Engineer, HeavyNeutral | HeavyDown) => CannonBlast,
        (Job::Engineer, LightNeutral | AirNeutral) => StaffCrack,
        (Job::Engineer, LightDown) => ShinCut,
        (Job::Engineer, HeavySide) => ShoulderBash,
        (Job::Engineer, AirHeavyNeutral) => Rise,
        (Job::Sniper, LightSide | AirSide) => Shoulder,
        (Job::Sniper, HeavyNeutral) => KneelShot,
        (Job::Sniper, LightNeutral) => Elbow,
        (Job::Sniper, HeavySide) => VantageLeap,
        (Job::Sniper, AirHeavyNeutral) => GaleLeap,
        _ => return None,
    })
}

/// Which move an ability uses (None = the same as its attack button).
/// Abilities that don't swing anything (buffs, heals, turrets) have one too.
pub fn skill_motion(id: &str) -> Option<Motion> {
    use Motion::*;
    Some(match id {
        "power_strike" => BigHew,
        "second_wind" => Breathe,
        "brace" => Bastion,
        "shield_slam" => ShieldRush,
        "war_cry" => Roar,
        "whirlwind" => Whirl,
        "iron_bastion" => Bastion,
        "shadow_flurry" => TwinFlurry,
        "fan_of_knives" => KnifeFan,
        "nightveil" => Veil,
        "assassinate" => Assassinate,
        "thunder_palm" => Palm,
        "hundred_fists" => Flurry,
        "focus_chi" => Chi,
        "typhoon_kick" => Typhoon,
        "piercing_arrow" => LongDraw,
        "multishot" => FanShot,
        "hawkeye" => Hawkeye,
        "storm_arrow" => StormDraw,
        "arcane_bolt" => SkyCall,
        "cyclone" => Cyclone,
        "aether_ward" => Ward,
        "meteor" => MeteorCall,
        "ricochet" => BehindBack,
        "acrobats_flair" => GunTwirl,
        "bullet_dance" => BulletDance,
        "dead_eye" => DeadEye,
        "cataclysm_cleave" => Cataclysm,
        "blood_frenzy" => Frenzy,
        "sanctuary" => Sanctuary,
        "judgement_slam" => ShieldDrop,
        "chain_surge" => ChuckEight,
        "thunder_rush" => ThunderRush,
        "battle_standard" => Banner,
        "earthshaker" => StaffCircle,
        "iaido" => Iai,
        "shadow_clone" => TwinFlurry,
        "chain_reap" => ChainThrow,
        "death_spiral" => Spiral,
        "silver_volley" => Repeater,
        "hex_trap" => TrapToss,
        "spirit_hawk" => HawkCall,
        "stampede_arrow" => StampedeDraw,
        "starlight_blessing" => Blessing,
        "cosmic_convergence" => Converge,
        "wild_card" => CardFlick,
        "jackpot" => Dice,
        "sentry_turret" | "mender_turret" => Deploy,
        "headshot" => KneelShot,
        "suppressing_fire" => VantageLeap,
        _ => return None,
    })
}

/// The four key poses of a move: wind-up, hit, follow-through, settle.
/// None = drawn from the weapon's stances (stances.rs) or the animation book.
pub fn keys(m: Motion) -> Option<[Key; 4]> {
    use Motion::*;
    Some(match m {
        // ---------------------------------------------------- sword and shield
        Hew => [
            k(-6.0, 0.0, (16.0, 8.0), (-20.0, 14.0), (150.0, 40.0), (50.0, 80.0), 236.0),
            k(12.0, 0.0, (34.0, 30.0), (-30.0, 6.0), (88.0, 4.0), (10.0, 70.0), 90.0).aim(40.0, -6.0).shout(),
            k(18.0, 0.0, (36.0, 36.0), (-32.0, 6.0), (30.0, 10.0), (-10.0, 60.0), 34.0),
            k(6.0, 0.0, (18.0, 16.0), (-18.0, 14.0), (14.0, 40.0), (50.0, 74.0), 62.0),
        ],
        ShinCut => [
            k(14.0, 0.0, (44.0, 80.0), (-26.0, 60.0), (-40.0, 20.0), (50.0, 80.0), -50.0),
            k(26.0, 0.0, (58.0, 86.0), (-52.0, 20.0), (44.0, 4.0), (40.0, 60.0), 66.0).aim(38.0, 20.0),
            k(26.0, 0.0, (58.0, 86.0), (-52.0, 20.0), (84.0, 10.0), (30.0, 60.0), 120.0),
            k(12.0, 0.0, (34.0, 56.0), (-26.0, 40.0), (40.0, 50.0), (50.0, 74.0), 100.0),
        ],
        AirHew => [
            k(-10.0, 0.0, (50.0, 90.0), (-10.0, 70.0), (170.0, 20.0), (60.0, 60.0), 226.0).air(),
            k(14.0, 0.0, (40.0, 60.0), (-40.0, 50.0), (90.0, 0.0), (-40.0, 40.0), 90.0).air().aim(34.0, 0.0).shout(),
            k(22.0, 0.0, (30.0, 60.0), (-50.0, 50.0), (24.0, 8.0), (-60.0, 40.0), 14.0).air(),
            k(8.0, 0.0, (40.0, 70.0), (-10.0, 60.0), (30.0, 50.0), (40.0, 70.0), 80.0).air(),
        ],
        Plunge => [
            k(-8.0, 0.0, (70.0, 120.0), (40.0, 120.0), (160.0, 60.0), (150.0, 60.0), 30.0).air(),
            k(10.0, 0.0, (60.0, 110.0), (30.0, 120.0), (40.0, 6.0), (44.0, 10.0), 8.0).air().aim(8.0, 34.0).shout().hair(0.0, 1.0),
            k(12.0, 0.0, (56.0, 108.0), (26.0, 120.0), (34.0, 6.0), (38.0, 10.0), 6.0).air().hair(0.0, 1.0),
            k(6.0, 0.0, (40.0, 80.0), (0.0, 70.0), (50.0, 50.0), (40.0, 60.0), 60.0).air(),
        ],
        // straight up behind a raised weapon, one knee high
        Rise => [
            k(22.0, 0.0, (80.0, 124.0), (40.0, 120.0), (-30.0, 40.0), (20.0, 80.0), -20.0).air(),
            k(-6.0, 0.0, (76.0, 110.0), (-16.0, 10.0), (168.0, 4.0), (-40.0, 40.0), 178.0).air().shout().hair(0.0, -0.8),
            k(-10.0, 1.0, (84.0, 120.0), (-20.0, 14.0), (176.0, 4.0), (-60.0, 30.0), 190.0).air().hair(0.0, -0.5),
            k(4.0, 0.0, (50.0, 80.0), (0.0, 60.0), (110.0, 30.0), (30.0, 70.0), 140.0).air(),
        ],
        // the shield does the hitting: it comes up under the chin
        ShieldUp => [
            k(16.0, 0.0, (34.0, 56.0), (-26.0, 50.0), (-40.0, 40.0), (0.0, 70.0), -40.0),
            k(6.0, 2.0, (24.0, 10.0), (-24.0, 26.0), (96.0, 40.0), (110.0, 0.0), 150.0).shout(),
            k(-10.0, 2.0, (22.0, 8.0), (-26.0, 30.0), (60.0, 60.0), (140.0, 4.0), 130.0),
            k(4.0, 0.0, (18.0, 16.0), (-18.0, 14.0), (0.0, 50.0), (50.0, 74.0), 60.0),
        ],
        // shoulder down behind the shield, then the blade comes round
        ChargeCleave => [
            k(28.0, 0.0, (50.0, 60.0), (-50.0, 14.0), (-80.0, 14.0), (72.0, 36.0), -86.0).hair(0.8, 0.0),
            k(20.0, 0.0, (56.0, 54.0), (-54.0, 6.0), (86.0, 0.0), (-20.0, 50.0), 92.0).aim(56.0, -2.0).shout().hair(0.8, 0.0),
            k(14.0, 0.0, (52.0, 50.0), (-50.0, 8.0), (140.0, 10.0), (-40.0, 40.0), 160.0),
            k(6.0, 0.0, (22.0, 22.0), (-22.0, 14.0), (60.0, 60.0), (40.0, 74.0), 120.0),
        ],
        // both hands on the hilt, drives it into the floor on one knee
        Earthsplit => [
            k(-14.0, 3.0, (30.0, 50.0), (-10.0, 30.0), (172.0, 20.0), (160.0, 20.0), 220.0).shout(),
            k(30.0, 0.0, (72.0, 90.0), (-14.0, 96.0), (50.0, 6.0), (52.0, 10.0), 26.0).shout().hair(0.0, 0.8),
            k(32.0, 0.0, (74.0, 92.0), (-14.0, 98.0), (46.0, 8.0), (48.0, 12.0), 20.0),
            k(14.0, 0.0, (40.0, 56.0), (-20.0, 50.0), (40.0, 40.0), (44.0, 60.0), 50.0),
        ],
        ShieldRush => [
            k(-8.0, 0.0, (20.0, 30.0), (-30.0, 40.0), (-50.0, 40.0), (20.0, 110.0), -50.0),
            k(30.0, 0.0, (60.0, 60.0), (-58.0, 4.0), (-70.0, 14.0), (74.0, 6.0), -76.0).shout().hair(1.0, 0.0),
            k(24.0, 0.0, (56.0, 56.0), (-54.0, 8.0), (-60.0, 20.0), (78.0, 10.0), -66.0).hair(0.6, 0.0),
            k(8.0, 0.0, (24.0, 24.0), (-22.0, 16.0), (-10.0, 50.0), (50.0, 74.0), 40.0),
        ],
        ShoulderBash => [
            k(-6.0, 0.0, (16.0, 26.0), (-26.0, 34.0), (-30.0, 60.0), (30.0, 100.0), 40.0),
            k(34.0, 0.0, (58.0, 60.0), (-54.0, 6.0), (62.0, 60.0), (-60.0, 20.0), 92.0).aim(32.0, -4.0).shout().hair(0.9, 0.0),
            k(28.0, 0.0, (54.0, 56.0), (-50.0, 8.0), (20.0, 90.0), (-50.0, 30.0), 110.0).hair(0.5, 0.0),
            k(8.0, 0.0, (20.0, 20.0), (-18.0, 14.0), (20.0, 90.0), (30.0, 90.0), 120.0),
        ],
        // round and round: front, back, front, back
        Whirl => [
            k(10.0, 0.0, (30.0, 50.0), (-26.0, 44.0), (-80.0, 10.0), (60.0, 60.0), -86.0),
            k(4.0, 1.0, (30.0, 30.0), (-30.0, 30.0), (92.0, 0.0), (-92.0, 0.0), 94.0).shout().hair(0.8, 0.2),
            k(4.0, 1.0, (26.0, 34.0), (-34.0, 26.0), (88.0, 0.0), (-88.0, 0.0), 86.0).turn().shout().hair(0.8, 0.2),
            k(12.0, 0.0, (30.0, 40.0), (-26.0, 30.0), (20.0, 20.0), (50.0, 74.0), 40.0),
        ],
        // the shout: chest out, sword to the sky
        Roar => [
            k(16.0, 0.0, (24.0, 40.0), (-20.0, 36.0), (0.0, 60.0), (30.0, 90.0), 40.0).shut(),
            k(-14.0, 1.0, (24.0, 6.0), (-24.0, 6.0), (172.0, 4.0), (-60.0, 30.0), 180.0).shout().hair(0.0, 0.8),
            k(-16.0, 1.0, (26.0, 6.0), (-26.0, 6.0), (174.0, 2.0), (-70.0, 30.0), 182.0).shout().hair(0.0, 0.9),
            k(0.0, 0.0, (14.0, 8.0), (-14.0, 8.0), (60.0, 60.0), (40.0, 74.0), 120.0),
        ],
        // down on a knee behind the shield
        Bastion => [
            k(-6.0, 2.0, (40.0, 60.0), (-14.0, 30.0), (100.0, 40.0), (110.0, 40.0), 170.0),
            k(12.0, 0.0, (74.0, 92.0), (-10.0, 100.0), (10.0, 20.0), (62.0, 40.0), 24.0).shout(),
            k(14.0, 0.0, (76.0, 94.0), (-10.0, 102.0), (8.0, 22.0), (60.0, 42.0), 24.0),
            k(8.0, 0.0, (40.0, 54.0), (-16.0, 50.0), (10.0, 34.0), (52.0, 60.0), 34.0),
        ],
        // ---------------------------------------------------- greatsword
        BigHew => [
            k(-16.0, 0.0, (20.0, 10.0), (-28.0, 30.0), (166.0, 30.0), (156.0, 30.0), 246.0),
            k(20.0, 0.0, (48.0, 46.0), (-44.0, 6.0), (84.0, 2.0), (78.0, 10.0), 88.0).aim(46.0, -2.0).shout().hair(0.4, 0.4),
            k(34.0, 0.0, (52.0, 56.0), (-46.0, 8.0), (22.0, 6.0), (20.0, 14.0), 24.0),
            k(14.0, 0.0, (26.0, 30.0), (-22.0, 24.0), (10.0, 40.0), (10.0, 50.0), 10.0),
        ],
        // a full turn, blade trailing the body
        BigSweep => [
            k(18.0, 0.0, (30.0, 50.0), (-34.0, 44.0), (-96.0, 10.0), (-60.0, 40.0), -100.0).hair(0.4, 0.0),
            k(12.0, 0.0, (58.0, 60.0), (-50.0, 10.0), (90.0, 0.0), (80.0, 14.0), 92.0).aim(56.0, 0.0).shout().hair(0.8, 0.0),
            k(6.0, 0.0, (44.0, 50.0), (-46.0, 12.0), (96.0, 4.0), (86.0, 14.0), 104.0).turn().hair(0.6, 0.0),
            k(14.0, 0.0, (26.0, 30.0), (-24.0, 24.0), (-30.0, 20.0), (-10.0, 40.0), -40.0),
        ],
        BigRise => [
            k(30.0, 0.0, (48.0, 76.0), (-26.0, 60.0), (-50.0, 10.0), (-30.0, 30.0), -56.0),
            k(-12.0, 3.0, (30.0, 10.0), (-22.0, 36.0), (142.0, 4.0), (132.0, 10.0), 148.0).aim(34.0, -28.0).shout().hair(0.0, -0.5),
            k(-20.0, 3.0, (30.0, 8.0), (-22.0, 40.0), (176.0, 6.0), (166.0, 10.0), 206.0),
            k(4.0, 0.0, (20.0, 22.0), (-20.0, 20.0), (60.0, 100.0), (40.0, 90.0), 224.0),
        ],
        // leaves the ground and comes down like a tree
        Cataclysm => [
            k(-22.0, 8.0, (60.0, 90.0), (-30.0, 80.0), (178.0, 24.0), (170.0, 24.0), 250.0).shout().hair(0.0, 0.8),
            k(36.0, 0.0, (66.0, 80.0), (-52.0, 20.0), (54.0, 0.0), (50.0, 8.0), 56.0).shout().hair(0.2, 1.0),
            k(42.0, 0.0, (70.0, 88.0), (-54.0, 24.0), (30.0, 4.0), (28.0, 10.0), 32.0),
            k(20.0, 0.0, (34.0, 44.0), (-28.0, 34.0), (20.0, 30.0), (20.0, 40.0), 20.0),
        ],
        Frenzy => [
            k(40.0, 0.0, (34.0, 60.0), (-28.0, 56.0), (20.0, 70.0), (30.0, 70.0), 30.0).shut(),
            k(-24.0, 2.0, (30.0, 16.0), (-30.0, 16.0), (-60.0, 20.0), (-76.0, 20.0), -60.0).shout().hair(0.0, 1.2),
            k(-28.0, 2.0, (32.0, 16.0), (-32.0, 16.0), (-70.0, 20.0), (-86.0, 20.0), -70.0).shout().hair(0.0, 1.3),
            k(20.0, 0.0, (24.0, 34.0), (-22.0, 30.0), (-30.0, 20.0), (0.0, 40.0), -40.0).shout(),
        ],
        // ---------------------------------------------------- greatshield
        ShieldDrop => [
            k(-14.0, 6.0, (50.0, 80.0), (-10.0, 60.0), (60.0, 80.0), (168.0, 10.0), 160.0).shout(),
            k(34.0, 0.0, (72.0, 92.0), (-24.0, 80.0), (-40.0, 30.0), (46.0, 4.0), -40.0).shout().hair(0.0, 0.9),
            k(36.0, 0.0, (74.0, 94.0), (-24.0, 82.0), (-44.0, 30.0), (42.0, 6.0), -44.0),
            k(12.0, 0.0, (34.0, 44.0), (-22.0, 36.0), (10.0, 70.0), (50.0, 50.0), 120.0),
        ],
        Sanctuary => [
            k(12.0, 0.0, (40.0, 60.0), (-14.0, 70.0), (40.0, 110.0), (50.0, 50.0), 176.0).shut(),
            k(-10.0, 1.0, (10.0, 4.0), (-10.0, 4.0), (166.0, 6.0), (158.0, 6.0), 182.0).shout().hair(0.0, 0.7),
            k(-12.0, 1.0, (10.0, 4.0), (-10.0, 4.0), (170.0, 4.0), (164.0, 4.0), 184.0).shut().hair(0.0, 0.8),
            k(0.0, 0.0, (8.0, 6.0), (-8.0, 6.0), (40.0, 110.0), (40.0, 50.0), 178.0),
        ],
        // ---------------------------------------------------- twin daggers
        TwinCut => [
            k(4.0, 0.0, (24.0, 36.0), (-22.0, 34.0), (150.0, 60.0), (-50.0, 40.0), 236.0).w2(-60.0),
            k(20.0, 0.0, (40.0, 50.0), (-38.0, 20.0), (84.0, 0.0), (-60.0, 20.0), 84.0).w2(-80.0).aim(30.0, -6.0),
            k(22.0, 0.0, (42.0, 52.0), (-40.0, 20.0), (-30.0, 20.0), (96.0, 0.0), -30.0).w2(112.0),
            k(14.0, 0.0, (24.0, 36.0), (-20.0, 32.0), (-10.0, 60.0), (40.0, 60.0), 0.0).w2(40.0),
        ],
        // one long line from back toe to dagger tip
        Dart => [
            k(26.0, 0.0, (30.0, 74.0), (-20.0, 80.0), (-50.0, 50.0), (-70.0, 20.0), 10.0).w2(-70.0),
            k(46.0, 0.0, (78.0, 70.0), (-66.0, 0.0), (44.0, 0.0), (-130.0, 0.0), 92.0).w2(-96.0).aim(42.0, 0.0).hair(1.2, 0.0),
            k(42.0, 0.0, (74.0, 70.0), (-62.0, 2.0), (50.0, 6.0), (-120.0, 6.0), 100.0).w2(-90.0).hair(0.8, 0.0),
            k(20.0, 0.0, (34.0, 50.0), (-26.0, 40.0), (0.0, 50.0), (-20.0, 40.0), 10.0).w2(-30.0),
        ],
        LegSlice => [
            k(30.0, 0.0, (50.0, 100.0), (-20.0, 90.0), (-60.0, 20.0), (40.0, 60.0), -60.0).w2(60.0),
            k(44.0, 0.0, (84.0, 100.0), (-60.0, 30.0), (20.0, 0.0), (-90.0, 10.0), 62.0).w2(-90.0).aim(28.0, 15.0).hair(0.8, 0.0),
            k(40.0, 0.0, (80.0, 100.0), (-56.0, 30.0), (60.0, 10.0), (-100.0, 10.0), 130.0).w2(-100.0),
            k(20.0, 0.0, (36.0, 60.0), (-26.0, 50.0), (0.0, 50.0), (0.0, 40.0), 30.0).w2(0.0),
        ],
        // a flipping ball of knives
        Buzzsaw => [
            k(20.0, 0.0, (90.0, 130.0), (70.0, 130.0), (-60.0, 20.0), (-70.0, 20.0), -60.0).air().spin(40.0),
            k(20.0, 0.0, (100.0, 140.0), (90.0, 140.0), (70.0, 0.0), (-110.0, 0.0), 90.0).w2(-90.0).air().spin(360.0).shout(),
            k(20.0, 0.0, (100.0, 140.0), (90.0, 140.0), (70.0, 0.0), (-110.0, 0.0), 90.0).w2(-90.0).air().spin(540.0),
            k(16.0, 0.0, (60.0, 90.0), (0.0, 70.0), (-30.0, 30.0), (-20.0, 30.0), -30.0).air().spin(720.0),
        ],
        // arms crossed, then flung wide
        KnifeFan => [
            k(16.0, 0.0, (24.0, 40.0), (-24.0, 40.0), (60.0, 110.0), (70.0, 100.0), 190.0).w2(180.0),
            k(-6.0, 0.0, (36.0, 30.0), (-34.0, 20.0), (92.0, 0.0), (-86.0, 0.0), 92.0).w2(-90.0).shout().hair(0.4, 0.2),
            k(-10.0, 0.0, (36.0, 26.0), (-34.0, 18.0), (110.0, 0.0), (-104.0, 0.0), 116.0).w2(-110.0),
            k(10.0, 0.0, (24.0, 34.0), (-20.0, 30.0), (0.0, 60.0), (10.0, 50.0), 20.0).w2(20.0),
        ],
        // gone, and already past you
        ShadowStep => [
            k(30.0, 0.0, (40.0, 90.0), (-10.0, 100.0), (50.0, 120.0), (-80.0, 20.0), 260.0).w2(-80.0).shut(),
            k(54.0, 0.0, (80.0, 60.0), (-74.0, 0.0), (30.0, 0.0), (-130.0, 0.0), 96.0).w2(-110.0).aim(20.0, 0.0).hair(1.5, 0.0),
            k(40.0, 0.0, (66.0, 80.0), (-50.0, 40.0), (-100.0, 10.0), (-90.0, 10.0), -90.0).w2(-80.0).hair(1.0, 0.0),
            k(20.0, 0.0, (34.0, 60.0), (-26.0, 50.0), (-60.0, 20.0), (10.0, 40.0), -60.0).w2(0.0).hair(0.4, 0.0),
        ],
        Scatter => [
            k(-4.0, 0.0, (24.0, 40.0), (-20.0, 40.0), (40.0, 120.0), (-40.0, 40.0), 170.0),
            k(26.0, 0.0, (46.0, 70.0), (-40.0, 40.0), (50.0, 0.0), (-80.0, 20.0), 60.0).hair(0.3, 0.2),
            k(28.0, 0.0, (48.0, 74.0), (-42.0, 40.0), (20.0, 0.0), (-90.0, 20.0), 20.0),
            k(16.0, 0.0, (28.0, 44.0), (-22.0, 40.0), (0.0, 50.0), (0.0, 50.0), 20.0),
        ],
        Corkscrew => [
            k(20.0, 0.0, (40.0, 90.0), (-10.0, 90.0), (40.0, 100.0), (40.0, 100.0), 130.0).air(),
            k(-4.0, 1.0, (10.0, 20.0), (-6.0, 30.0), (170.0, 0.0), (160.0, 0.0), 176.0).air().shout().hair(0.0, -0.8),
            k(-4.0, 2.0, (30.0, 90.0), (-6.0, 10.0), (174.0, 0.0), (166.0, 0.0), 180.0).air().turn().hair(0.0, -0.6),
            k(8.0, 0.0, (50.0, 90.0), (0.0, 70.0), (100.0, 20.0), (-90.0, 20.0), 110.0).air(),
        ],
        Nightfall => [
            k(-10.0, 0.0, (70.0, 120.0), (40.0, 120.0), (160.0, 40.0), (150.0, 40.0), 220.0).air(),
            k(70.0, 0.0, (-30.0, 30.0), (-60.0, 20.0), (-10.0, 0.0), (-16.0, 6.0), 60.0).air().aim(24.0, 24.0).hair(0.6, 1.0),
            k(72.0, 0.0, (-34.0, 30.0), (-64.0, 20.0), (-12.0, 0.0), (-18.0, 6.0), 58.0).air().hair(0.6, 1.0),
            k(30.0, 0.0, (50.0, 90.0), (-10.0, 80.0), (-60.0, 20.0), (-50.0, 20.0), -30.0).air(),
        ],
        // left, right, left, right
        TwinFlurry => [
            k(24.0, 0.0, (36.0, 60.0), (-34.0, 50.0), (-70.0, 30.0), (-60.0, 30.0), -40.0).hair(0.6, 0.0),
            k(34.0, 0.0, (60.0, 60.0), (-56.0, 10.0), (76.0, 0.0), (-110.0, 10.0), 112.0).w2(-90.0).hair(1.2, 0.0),
            k(34.0, 0.0, (56.0, 64.0), (-60.0, 6.0), (-100.0, 10.0), (76.0, 0.0), -80.0).w2(112.0).hair(1.2, 0.0),
            k(18.0, 0.0, (30.0, 44.0), (-26.0, 36.0), (-30.0, 40.0), (0.0, 50.0), -20.0).w2(30.0),
        ],
        // a hand sign, and the light goes out
        Veil => [
            k(14.0, 0.0, (30.0, 60.0), (-26.0, 60.0), (-60.0, 30.0), (-50.0, 30.0), -50.0),
            k(20.0, 0.0, (56.0, 100.0), (-16.0, 104.0), (50.0, 120.0), (60.0, 112.0), 180.0).shut().hair(0.0, 0.6),
            k(22.0, 0.0, (58.0, 104.0), (-16.0, 106.0), (52.0, 120.0), (62.0, 112.0), 182.0).shut().hair(0.0, 0.8),
            k(14.0, 0.0, (28.0, 50.0), (-22.0, 46.0), (-20.0, 40.0), (0.0, 40.0), -20.0),
        ],
        Assassinate => [
            k(40.0, 0.0, (60.0, 110.0), (-10.0, 110.0), (-90.0, 30.0), (60.0, 90.0), -70.0).w2(150.0).shut(),
            k(30.0, 1.0, (70.0, 50.0), (-64.0, 4.0), (60.0, 0.0), (56.0, 0.0), 90.0).aim(40.0, -4.0).shout().hair(1.4, 0.2),
            k(10.0, 0.0, (50.0, 40.0), (-48.0, 10.0), (130.0, 10.0), (-100.0, 10.0), 150.0).w2(-100.0).hair(0.6, 0.2),
            k(24.0, 0.0, (30.0, 60.0), (-24.0, 50.0), (-60.0, 20.0), (-50.0, 20.0), -50.0).shut(),
        ],
        // ---------------------------------------------------- fists
        OneTwo => [
            k(-2.0, 0.0, (22.0, 20.0), (-20.0, 24.0), (4.0, 140.0), (40.0, 130.0), 90.0),
            k(14.0, 0.0, (34.0, 26.0), (-32.0, 14.0), (80.0, 0.0), (34.0, 134.0), 90.0).aim(36.0, -8.0).shout(),
            k(20.0, 0.0, (38.0, 30.0), (-40.0, 6.0), (16.0, 140.0), (76.0, 0.0), 90.0),
            k(6.0, 0.0, (18.0, 18.0), (-16.0, 18.0), (28.0, 130.0), (42.0, 126.0), 90.0),
        ],
        Elbow => [
            k(-8.0, 0.0, (20.0, 30.0), (-24.0, 40.0), (-40.0, 110.0), (60.0, 90.0), 60.0),
            k(24.0, 0.0, (60.0, 60.0), (-52.0, 4.0), (76.0, 10.0), (-70.0, 60.0), 100.0).aim(40.0, 0.0).shout().hair(0.8, 0.0),
            k(20.0, 0.0, (54.0, 56.0), (-48.0, 6.0), (70.0, 30.0), (-60.0, 60.0), 120.0).hair(0.4, 0.0),
            k(8.0, 0.0, (22.0, 24.0), (-18.0, 20.0), (28.0, 128.0), (42.0, 126.0), 90.0),
        ],
        // Hundred Fists: front fist, back fist, front fist...
        Flurry => [
            k(4.0, 0.0, (30.0, 40.0), (-30.0, 40.0), (0.0, 146.0), (20.0, 140.0), 90.0),
            k(16.0, 0.0, (44.0, 44.0), (-42.0, 14.0), (78.0, 0.0), (10.0, 146.0), 90.0).aim(40.0, -8.0).shout().hair(0.5, 0.1),
            k(18.0, 0.0, (44.0, 46.0), (-42.0, 14.0), (0.0, 146.0), (78.0, 0.0), 90.0).shout().hair(0.5, 0.2),
            k(8.0, 0.0, (22.0, 24.0), (-20.0, 24.0), (28.0, 130.0), (42.0, 126.0), 90.0),
        ],
        LegSweep => [
            k(16.0, 0.0, (40.0, 90.0), (-20.0, 80.0), (40.0, 80.0), (40.0, 100.0), 90.0),
            k(34.0, 0.0, (80.0, 0.0), (14.0, 124.0), (30.0, 20.0), (-60.0, 20.0), 60.0).back().foot(0.0).hair(0.3, 0.2),
            k(30.0, 0.0, (74.0, 0.0), (10.0, 122.0), (40.0, 30.0), (-80.0, 20.0), 60.0).back().foot(0.0),
            k(12.0, 0.0, (36.0, 60.0), (-14.0, 66.0), (30.0, 110.0), (40.0, 110.0), 90.0),
        ],
        RoundKick => [
            k(0.0, 0.0, (90.0, 130.0), (10.0, 80.0), (40.0, 120.0), (40.0, 120.0), 90.0).air(),
            k(-26.0, 0.0, (92.0, 0.0), (-10.0, 90.0), (0.0, 130.0), (-60.0, 60.0), 60.0).air().foot(-10.0).shout().hair(0.5, 0.2),
            k(-20.0, 0.0, (100.0, 0.0), (-10.0, 90.0), (0.0, 130.0), (-60.0, 60.0), 60.0).air().foot(-10.0).turn().hair(0.5, 0.2),
            k(4.0, 0.0, (60.0, 100.0), (0.0, 80.0), (30.0, 128.0), (42.0, 126.0), 90.0).air(),
        ],
        RisingFist => [
            k(26.0, 0.0, (40.0, 84.0), (-24.0, 76.0), (-30.0, 100.0), (50.0, 110.0), 60.0),
            k(-14.0, 4.0, (40.0, 60.0), (-14.0, 10.0), (150.0, 6.0), (-20.0, 100.0), 160.0).aim(26.0, -34.0).shout().hair(0.0, -0.6),
            k(-18.0, 6.0, (60.0, 100.0), (-14.0, 10.0), (178.0, 4.0), (-20.0, 100.0), 180.0).hair(0.0, -0.3),
            k(2.0, 0.0, (20.0, 24.0), (-18.0, 20.0), (60.0, 110.0), (42.0, 126.0), 120.0),
        ],
        // palm drawn back to the hip, then driven out from the floor up
        Palm => [
            k(-8.0, 0.0, (36.0, 46.0), (-36.0, 56.0), (-60.0, 90.0), (78.0, 10.0), 30.0),
            k(18.0, 0.0, (66.0, 66.0), (-58.0, 2.0), (76.0, 0.0), (-80.0, 80.0), 96.0).aim(48.0, -4.0).shout().hair(0.8, 0.2),
            k(16.0, 0.0, (64.0, 64.0), (-56.0, 4.0), (78.0, 4.0), (-76.0, 84.0), 96.0).hair(0.5, 0.2),
            k(6.0, 0.0, (28.0, 30.0), (-24.0, 28.0), (40.0, 100.0), (30.0, 120.0), 90.0),
        ],
        QuakeStomp => [
            k(-16.0, 2.0, (116.0, 70.0), (-8.0, 10.0), (130.0, 40.0), (-110.0, 30.0), 160.0).back().shout(),
            k(20.0, 0.0, (44.0, 66.0), (-44.0, 60.0), (-40.0, 20.0), (-60.0, 20.0), -30.0).shout().hair(0.0, 1.0),
            k(22.0, 0.0, (46.0, 70.0), (-46.0, 64.0), (-46.0, 20.0), (-66.0, 20.0), -36.0).hair(0.0, 0.6),
            k(8.0, 0.0, (24.0, 34.0), (-22.0, 34.0), (24.0, 120.0), (36.0, 120.0), 90.0),
        ],
        DragonRise => [
            k(24.0, 0.0, (60.0, 120.0), (10.0, 110.0), (-40.0, 90.0), (50.0, 110.0), 50.0).air(),
            k(-12.0, 0.0, (84.0, 130.0), (-20.0, 6.0), (160.0, 0.0), (-30.0, 110.0), 170.0).air().aim(22.0, -34.0).shout().hair(0.0, -0.9),
            k(-14.0, 1.0, (88.0, 134.0), (-22.0, 6.0), (178.0, 0.0), (-30.0, 110.0), 180.0).air().hair(0.0, -0.7),
            k(2.0, 0.0, (60.0, 100.0), (0.0, 60.0), (80.0, 90.0), (30.0, 126.0), 120.0).air(),
        ],
        CometKick => [
            k(-20.0, 0.0, (100.0, 120.0), (60.0, 120.0), (60.0, 100.0), (50.0, 100.0), 90.0).air(),
            k(-24.0, 0.0, (52.0, 0.0), (70.0, 130.0), (-50.0, 30.0), (-90.0, 20.0), 0.0).air().foot(20.0).shout().hair(0.2, 1.2),
            k(-24.0, 0.0, (50.0, 0.0), (70.0, 130.0), (-56.0, 30.0), (-96.0, 20.0), 0.0).air().foot(20.0).hair(0.2, 1.2),
            k(6.0, 0.0, (40.0, 70.0), (0.0, 70.0), (30.0, 120.0), (40.0, 120.0), 90.0).air(),
        ],
        // horse stance, palms pressed together
        Chi => [
            k(-4.0, 0.0, (40.0, 66.0), (-40.0, 66.0), (100.0, 40.0), (-100.0, 40.0), 160.0).shut(),
            k(0.0, 0.0, (52.0, 88.0), (-34.0, 60.0), (54.0, 96.0), (62.0, 88.0), 160.0).shut().hair(0.0, 0.7),
            k(0.0, 0.0, (54.0, 92.0), (-34.0, 62.0), (54.0, 98.0), (62.0, 90.0), 160.0).shut().hair(0.0, 1.0),
            k(4.0, 0.0, (22.0, 28.0), (-20.0, 28.0), (28.0, 128.0), (42.0, 126.0), 90.0).shout(),
        ],
        // helicopter kick: one leg out, body turning over it
        Typhoon => [
            k(20.0, 0.0, (50.0, 100.0), (-20.0, 90.0), (-60.0, 40.0), (60.0, 60.0), 0.0),
            k(-22.0, 5.0, (94.0, 0.0), (-4.0, 30.0), (-60.0, 20.0), (110.0, 20.0), -40.0).air().foot(-10.0).shout().hair(0.9, 0.3),
            k(-22.0, 6.0, (94.0, 0.0), (-4.0, 30.0), (-60.0, 20.0), (110.0, 20.0), -40.0).air().foot(-10.0).turn().hair(0.9, 0.3),
            k(8.0, 0.0, (28.0, 40.0), (-24.0, 40.0), (28.0, 128.0), (42.0, 126.0), 90.0),
        ],
        // ---------------------------------------------------- nunchucks
        // over one shoulder, under the other arm
        ChuckEight => [
            k(-4.0, 0.0, (20.0, 20.0), (-20.0, 22.0), (160.0, 60.0), (30.0, 110.0), 250.0),
            k(12.0, 0.0, (32.0, 30.0), (-30.0, 14.0), (80.0, 6.0), (20.0, 110.0), 100.0).aim(38.0, -8.0).shout(),
            k(10.0, 0.0, (28.0, 34.0), (-32.0, 12.0), (20.0, 100.0), (40.0, 90.0), -40.0),
            k(2.0, 0.0, (18.0, 18.0), (-16.0, 18.0), (30.0, 110.0), (40.0, 116.0), 170.0),
        ],
        ChuckLash => [
            k(-14.0, 0.0, (24.0, 20.0), (-30.0, 40.0), (190.0, 30.0), (60.0, 60.0), 280.0),
            k(24.0, 0.0, (58.0, 56.0), (-52.0, 6.0), (70.0, 0.0), (-60.0, 60.0), 92.0).aim(46.0, -2.0).shout().hair(0.8, 0.0),
            k(28.0, 0.0, (56.0, 58.0), (-50.0, 8.0), (10.0, 10.0), (-60.0, 60.0), 30.0).hair(0.4, 0.0),
            k(6.0, 0.0, (22.0, 24.0), (-18.0, 20.0), (30.0, 100.0), (40.0, 116.0), 160.0),
        ],
        // body flat out like a thrown spear
        ThunderRush => [
            k(30.0, 0.0, (40.0, 100.0), (-20.0, 100.0), (-60.0, 60.0), (40.0, 110.0), 0.0),
            k(62.0, 3.0, (50.0, 100.0), (-78.0, 0.0), (36.0, 0.0), (-130.0, 20.0), 94.0).air().shout().hair(1.5, 0.0),
            k(62.0, 4.0, (56.0, 110.0), (-80.0, 0.0), (-120.0, 20.0), (36.0, 0.0), -60.0).air().shout().hair(1.5, 0.0),
            k(20.0, 0.0, (50.0, 60.0), (-44.0, 20.0), (20.0, 100.0), (30.0, 110.0), 120.0).hair(0.6, 0.0),
        ],
        // ---------------------------------------------------- war staff
        StaffCrack => [
            k(-8.0, 0.0, (18.0, 10.0), (-24.0, 20.0), (150.0, 30.0), (120.0, 30.0), 230.0),
            k(14.0, 0.0, (40.0, 40.0), (-36.0, 6.0), (80.0, 6.0), (60.0, 20.0), 90.0).aim(42.0, -4.0).shout(),
            k(18.0, 0.0, (42.0, 44.0), (-38.0, 6.0), (56.0, 10.0), (36.0, 30.0), 60.0),
            k(4.0, 0.0, (18.0, 16.0), (-18.0, 14.0), (20.0, 70.0), (30.0, 60.0), 120.0),
        ],
        StaffLunge => [
            k(-10.0, 0.0, (14.0, 20.0), (-34.0, 50.0), (-60.0, 60.0), (40.0, 40.0), 88.0),
            k(22.0, 0.0, (66.0, 62.0), (-58.0, 0.0), (68.0, 0.0), (50.0, 10.0), 90.0).aim(48.0, -2.0).shout().hair(0.6, 0.0),
            k(20.0, 0.0, (64.0, 62.0), (-56.0, 2.0), (66.0, 6.0), (46.0, 14.0), 88.0),
            k(4.0, 0.0, (22.0, 20.0), (-20.0, 16.0), (10.0, 70.0), (30.0, 60.0), 110.0),
        ],
        // helicopters the staff overhead, then grinds it round the floor
        StaffCircle => [
            k(-8.0, 2.0, (24.0, 14.0), (-24.0, 14.0), (172.0, 6.0), (164.0, 10.0), 96.0).shout(),
            k(30.0, 0.0, (66.0, 96.0), (-46.0, 50.0), (50.0, 0.0), (40.0, 10.0), 78.0).shout().hair(0.4, 0.4),
            k(28.0, 0.0, (62.0, 96.0), (-50.0, 46.0), (50.0, 0.0), (40.0, 10.0), 78.0).turn().hair(0.4, 0.2),
            k(4.0, 0.0, (22.0, 24.0), (-22.0, 20.0), (56.0, 30.0), (-20.0, 90.0), 170.0),
        ],
        // plants the banner
        Banner => [
            k(-14.0, 2.0, (26.0, 20.0), (-20.0, 20.0), (166.0, 20.0), (150.0, 20.0), 184.0).shout(),
            k(10.0, 0.0, (50.0, 60.0), (-30.0, 30.0), (74.0, 20.0), (60.0, 30.0), 180.0).shout().hair(0.0, 0.7),
            k(-8.0, 0.0, (20.0, 6.0), (-20.0, 6.0), (70.0, 24.0), (-100.0, 10.0), 180.0).shout().hair(0.3, 0.4),
            k(-5.0, 0.0, (14.0, 4.0), (-14.0, 4.0), (56.0, 20.0), (-26.0, 100.0), 178.0),
        ],
        // ---------------------------------------------------- katana
        QuickCut => [
            k(12.0, 0.0, (30.0, 44.0), (-26.0, 40.0), (-20.0, 70.0), (30.0, 70.0), -60.0),
            k(10.0, 0.0, (46.0, 46.0), (-42.0, 10.0), (84.0, 0.0), (-60.0, 20.0), 92.0).aim(40.0, -6.0).hair(0.5, 0.0),
            k(4.0, 0.0, (44.0, 42.0), (-40.0, 10.0), (150.0, 4.0), (-70.0, 20.0), 160.0),
            k(10.0, 0.0, (22.0, 28.0), (-18.0, 24.0), (-10.0, 60.0), (20.0, 60.0), -50.0),
        ],
        // a long still crouch, one cut, and the blade is already away
        Iai => [
            k(30.0, 0.0, (56.0, 96.0), (-40.0, 70.0), (-40.0, 70.0), (20.0, 60.0), -70.0).shut(),
            k(26.0, 0.0, (74.0, 60.0), (-66.0, 0.0), (74.0, 0.0), (-120.0, 0.0), 94.0).aim(56.0, -4.0).hair(1.4, 0.0),
            k(20.0, 0.0, (70.0, 60.0), (-62.0, 2.0), (132.0, 0.0), (-110.0, 4.0), 140.0).hair(0.8, 0.0),
            k(14.0, 0.0, (40.0, 60.0), (-30.0, 50.0), (-30.0, 60.0), (24.0, 60.0), -66.0).shut(),
        ],
        // ---------------------------------------------------- kusarigama
        SickleHook => [
            k(-10.0, 0.0, (20.0, 20.0), (-28.0, 34.0), (176.0, 40.0), (50.0, 60.0), 250.0),
            k(26.0, 0.0, (48.0, 56.0), (-44.0, 10.0), (76.0, 6.0), (-60.0, 30.0), 80.0).aim(40.0, -4.0).hair(0.4, 0.2),
            k(10.0, 0.0, (34.0, 50.0), (-40.0, 20.0), (-20.0, 60.0), (-70.0, 30.0), 10.0),
            k(14.0, 0.0, (22.0, 28.0), (-18.0, 24.0), (20.0, 110.0), (20.0, 40.0), 220.0),
        ],
        // whips the chain out flat, then hauls it in
        ChainThrow => [
            k(0.0, 0.0, (20.0, 24.0), (-26.0, 30.0), (160.0, 30.0), (100.0, 60.0), 270.0),
            k(30.0, 0.0, (58.0, 60.0), (-54.0, 4.0), (62.0, 0.0), (-80.0, 30.0), 92.0).aim(50.0, -2.0).shout().hair(0.8, 0.0),
            k(-22.0, 0.0, (40.0, 14.0), (-16.0, 70.0), (20.0, 100.0), (50.0, 70.0), 100.0).hair(-0.4, 0.2),
            k(8.0, 0.0, (22.0, 28.0), (-18.0, 24.0), (20.0, 110.0), (20.0, 40.0), 220.0),
        ],
        Spiral => [
            k(20.0, 0.0, (40.0, 90.0), (-10.0, 90.0), (-70.0, 20.0), (50.0, 90.0), -60.0).air(),
            k(10.0, 4.0, (30.0, 90.0), (-10.0, 20.0), (96.0, 0.0), (-96.0, 0.0), 96.0).air().spin(18.0).hair(0.8, 0.5),
            k(10.0, 5.0, (30.0, 90.0), (-10.0, 20.0), (96.0, 0.0), (-96.0, 0.0), 96.0).air().turn().spin(-18.0).hair(0.8, 0.5),
            k(16.0, 0.0, (50.0, 90.0), (0.0, 80.0), (20.0, 90.0), (-60.0, 20.0), 210.0).air(),
        ],
        // ---------------------------------------------------- bows
        // the everyday shot: a quick half-draw, already stepping back
        Shoot => [
            k(8.0, 0.0, (26.0, 20.0), (-22.0, 20.0), (60.0, 10.0), (60.0, 90.0), 80.0),
            k(-4.0, 0.0, (32.0, 16.0), (-28.0, 18.0), (94.0, 0.0), (70.0, 158.0), 90.0).hair(0.2, 0.1),
            k(-10.0, 0.0, (34.0, 12.0), (-26.0, 26.0), (100.0, 0.0), (-60.0, 40.0), 96.0).hair(0.5, 0.2),
            k(2.0, 0.0, (16.0, 10.0), (-12.0, 14.0), (50.0, 20.0), (0.0, 40.0), 70.0),
        ],
        BowCuff => [
            k(-6.0, 0.0, (14.0, 10.0), (-20.0, 20.0), (-50.0, 60.0), (30.0, 80.0), 20.0),
            k(14.0, 0.0, (36.0, 26.0), (-34.0, 10.0), (76.0, 0.0), (-60.0, 30.0), 100.0).aim(34.0, -6.0).shout(),
            k(10.0, 0.0, (34.0, 24.0), (-32.0, 10.0), (110.0, 10.0), (-70.0, 30.0), 130.0),
            k(2.0, 0.0, (14.0, 10.0), (-12.0, 12.0), (20.0, 30.0), (0.0, 40.0), 60.0),
        ],
        // drops onto a hip and shoots a leg out
        SlideKick => [
            k(-10.0, 0.0, (60.0, 100.0), (-10.0, 80.0), (30.0, 80.0), (-60.0, 40.0), 80.0),
            k(-36.0, 0.0, (78.0, 0.0), (64.0, 130.0), (70.0, 50.0), (-10.0, 10.0), 90.0).foot(-20.0).hair(0.3, 0.3),
            k(-34.0, 0.0, (76.0, 4.0), (62.0, 130.0), (74.0, 50.0), (-8.0, 10.0), 90.0).foot(-20.0),
            k(-4.0, 0.0, (36.0, 60.0), (-10.0, 66.0), (40.0, 60.0), (-10.0, 40.0), 90.0),
        ],
        BowTwirl => [
            k(0.0, 0.0, (60.0, 100.0), (-20.0, 60.0), (-70.0, 10.0), (60.0, 40.0), -60.0).air(),
            k(4.0, 0.0, (40.0, 90.0), (-40.0, 30.0), (96.0, 0.0), (-96.0, 0.0), 180.0).air().shout().hair(0.6, 0.2),
            k(4.0, 0.0, (40.0, 90.0), (-40.0, 30.0), (96.0, 0.0), (-96.0, 0.0), 200.0).air().turn().hair(0.6, 0.2),
            k(4.0, 0.0, (50.0, 50.0), (-30.0, 50.0), (60.0, 20.0), (-60.0, 20.0), 90.0).air(),
        ],
        // bow to the sky, bent right back
        SkyShot => [
            k(-8.0, 0.0, (20.0, 16.0), (-22.0, 30.0), (110.0, 0.0), (90.0, 150.0), 110.0),
            k(-24.0, 0.0, (34.0, 10.0), (-30.0, 50.0), (164.0, 0.0), (120.0, 156.0), 140.0).hair(0.0, -0.2),
            k(-28.0, 0.0, (36.0, 10.0), (-30.0, 54.0), (168.0, 0.0), (-40.0, 40.0), 140.0).hair(0.0, 0.3),
            k(-2.0, 0.0, (16.0, 10.0), (-14.0, 14.0), (70.0, 20.0), (0.0, 40.0), 90.0),
        ],
        // down on one knee, string to the cheek
        LongDraw => [
            k(2.0, 0.0, (60.0, 80.0), (-10.0, 90.0), (80.0, 10.0), (76.0, 60.0), 90.0),
            k(-8.0, 0.0, (76.0, 88.0), (-14.0, 102.0), (98.0, 0.0), (70.0, 158.0), 90.0).hair(0.3, 0.1),
            k(-14.0, 0.0, (74.0, 84.0), (-18.0, 98.0), (104.0, 0.0), (-90.0, 20.0), 90.0).hair(0.9, 0.3),
            k(0.0, 0.0, (40.0, 50.0), (-14.0, 60.0), (60.0, 20.0), (0.0, 50.0), 80.0),
        ],
        // bow held flat, a handful of arrows
        FanShot => [
            k(-14.0, 0.0, (30.0, 16.0), (-26.0, 40.0), (100.0, 4.0), (60.0, 150.0), 90.0),
            k(12.0, 1.0, (44.0, 30.0), (-42.0, 10.0), (78.0, 0.0), (70.0, 158.0), 90.0).shout().hair(0.4, 0.1),
            k(16.0, 0.0, (46.0, 34.0), (-44.0, 8.0), (74.0, 0.0), (-110.0, 0.0), 90.0).hair(0.6, 0.2),
            k(4.0, 0.0, (18.0, 14.0), (-16.0, 14.0), (50.0, 20.0), (0.0, 50.0), 80.0),
        ],
        // over backward, shooting on the way
        BackflipShot => [
            k(16.0, -2.0, (50.0, 100.0), (30.0, 100.0), (70.0, 30.0), (60.0, 100.0), 90.0).air(),
            k(-10.0, 0.0, (80.0, 60.0), (60.0, 90.0), (100.0, 0.0), (90.0, 20.0), 90.0).air().spin(-50.0).shout().hair(0.2, 0.6),
            k(-6.0, 0.0, (90.0, 110.0), (80.0, 120.0), (70.0, 10.0), (60.0, 40.0), 80.0).air().spin(-200.0),
            k(6.0, 0.0, (40.0, 70.0), (0.0, 70.0), (60.0, 20.0), (-40.0, 30.0), 80.0).air().spin(-350.0),
        ],
        GaleLeap => [
            k(20.0, 0.0, (60.0, 120.0), (20.0, 110.0), (40.0, 60.0), (40.0, 60.0), 90.0).air(),
            k(-6.0, 1.0, (76.0, 20.0), (-60.0, 10.0), (150.0, 0.0), (-130.0, 0.0), 160.0).air().shout().hair(0.0, -0.8),
            k(-4.0, 2.0, (84.0, 14.0), (-70.0, 10.0), (130.0, 0.0), (-120.0, 0.0), 150.0).air().hair(0.0, -0.4),
            k(2.0, 0.0, (60.0, 40.0), (-40.0, 40.0), (100.0, 14.0), (-90.0, 14.0), 110.0).air(),
        ],
        // hanging upside down in the air, firing at the floor
        RainShot => [
            k(0.0, 0.0, (80.0, 120.0), (60.0, 120.0), (110.0, 20.0), (100.0, 60.0), 120.0).air().spin(60.0),
            k(0.0, 0.0, (30.0, 60.0), (-30.0, 50.0), (120.0, 0.0), (112.0, 6.0), 120.0).w2(116.0).air().spin(-110.0).shout().hair(0.0, 0.6),
            k(0.0, 0.0, (34.0, 60.0), (-34.0, 50.0), (126.0, 6.0), (118.0, 10.0), 132.0).w2(126.0).air().spin(-116.0).hair(0.0, 0.6),
            k(6.0, 0.0, (50.0, 80.0), (0.0, 70.0), (60.0, 20.0), (-40.0, 30.0), 80.0).air().spin(-340.0),
        ],
        Hawkeye => [
            k(6.0, 0.0, (20.0, 20.0), (-16.0, 20.0), (10.0, 24.0), (30.0, 100.0), 30.0).shut(),
            k(16.0, 0.0, (52.0, 60.0), (-34.0, 14.0), (0.0, 20.0), (104.0, 80.0), 24.0).hair(0.6, 0.1),
            k(18.0, 0.0, (54.0, 62.0), (-36.0, 14.0), (-4.0, 20.0), (106.0, 78.0), 24.0).hair(0.7, 0.2),
            k(2.0, 0.0, (14.0, 12.0), (-12.0, 12.0), (12.0, 20.0), (-4.0, 30.0), 28.0),
        ],
        // lifted off the floor by the wind it's drawing
        StormDraw => [
            k(-6.0, 3.0, (24.0, 40.0), (-10.0, 50.0), (90.0, 0.0), (76.0, 130.0), 90.0).air().hair(0.4, 0.6),
            k(-16.0, 7.0, (50.0, 60.0), (-40.0, 40.0), (106.0, 0.0), (72.0, 160.0), 90.0).air().shout().hair(0.8, 0.8),
            k(-26.0, 5.0, (60.0, 40.0), (-30.0, 50.0), (116.0, 0.0), (-80.0, 10.0), 90.0).air().hair(1.2, 0.6),
            k(0.0, 0.0, (30.0, 30.0), (-20.0, 30.0), (60.0, 20.0), (0.0, 50.0), 80.0),
        ],
        // one foot on the bow itself, pulling with the whole back
        StampedeDraw => [
            k(20.0, 0.0, (60.0, 70.0), (-34.0, 40.0), (60.0, 10.0), (60.0, 80.0), 90.0),
            k(-24.0, 0.0, (70.0, 46.0), (-26.0, 84.0), (114.0, 0.0), (74.0, 160.0), 90.0).shout().hair(0.2, 0.4),
            k(26.0, 0.0, (66.0, 66.0), (-54.0, 6.0), (64.0, 0.0), (-130.0, 0.0), 90.0).shout().hair(1.0, 0.2),
            k(12.0, 0.0, (26.0, 34.0), (-22.0, 34.0), (30.0, 20.0), (20.0, 30.0), 50.0),
        ],
        HawkCall => [
            k(16.0, 0.0, (30.0, 50.0), (-24.0, 46.0), (10.0, 20.0), (30.0, 120.0), 30.0).shut(),
            k(-12.0, 1.0, (20.0, 6.0), (-20.0, 8.0), (0.0, 16.0), (166.0, 4.0), 24.0).shout().hair(0.2, 0.5),
            k(-14.0, 1.0, (20.0, 6.0), (-20.0, 8.0), (0.0, 16.0), (150.0, 40.0), 24.0).hair(0.2, 0.5),
            k(6.0, 0.0, (22.0, 28.0), (-18.0, 28.0), (12.0, 22.0), (40.0, 80.0), 30.0),
        ],
        // slaps at things like a bear
        ClawSwipe => [
            k(4.0, 0.0, (28.0, 40.0), (-26.0, 40.0), (166.0, 40.0), (30.0, 60.0), 200.0),
            k(26.0, 0.0, (46.0, 54.0), (-44.0, 14.0), (70.0, 6.0), (-60.0, 20.0), 84.0).aim(34.0, -6.0).shout(),
            k(34.0, 0.0, (48.0, 58.0), (-46.0, 14.0), (0.0, 10.0), (70.0, 10.0), 0.0).shout(),
            k(12.0, 0.0, (26.0, 36.0), (-22.0, 34.0), (14.0, 24.0), (20.0, 30.0), 30.0),
        ],
        // ---------------------------------------------------- crossbow, rifle, cannon
        Shoulder => [
            k(6.0, 0.0, (24.0, 18.0), (-24.0, 14.0), (44.0, 70.0), (70.0, 20.0), 96.0),
            k(2.0, 0.0, (30.0, 20.0), (-30.0, 10.0), (62.0, 40.0), (86.0, 4.0), 90.0),
            k(-8.0, 0.0, (28.0, 12.0), (-32.0, 14.0), (52.0, 62.0), (88.0, 10.0), 106.0),
            k(4.0, 0.0, (22.0, 16.0), (-22.0, 12.0), (44.0, 70.0), (70.0, 20.0), 92.0),
        ],
        KneelShot => [
            k(12.0, 0.0, (66.0, 86.0), (-10.0, 96.0), (40.0, 74.0), (66.0, 20.0), 92.0).shut(),
            k(8.0, 0.0, (76.0, 90.0), (-14.0, 102.0), (56.0, 44.0), (82.0, 4.0), 90.0).hair(0.1, 0.0),
            k(-14.0, 0.0, (70.0, 76.0), (-18.0, 92.0), (60.0, 66.0), (100.0, 10.0), 118.0).hair(-0.4, 0.3),
            k(8.0, 0.0, (60.0, 78.0), (-12.0, 88.0), (40.0, 74.0), (66.0, 20.0), 92.0),
        ],
        // shoots as fast as the lever will go
        Repeater => [
            k(14.0, 0.0, (40.0, 46.0), (-36.0, 20.0), (36.0, 60.0), (70.0, 14.0), 90.0),
            k(10.0, 0.0, (44.0, 46.0), (-40.0, 14.0), (56.0, 36.0), (78.0, 4.0), 90.0).shout(),
            k(4.0, 0.0, (42.0, 40.0), (-40.0, 16.0), (40.0, 66.0), (80.0, 12.0), 98.0).shout(),
            k(4.0, 0.0, (22.0, 16.0), (-22.0, 12.0), (30.0, 70.0), (60.0, 24.0), 76.0),
        ],
        TrapToss => [
            k(10.0, 0.0, (26.0, 40.0), (-22.0, 36.0), (0.0, 60.0), (-70.0, 30.0), 50.0),
            k(28.0, 0.0, (54.0, 74.0), (-42.0, 30.0), (-20.0, 50.0), (60.0, 0.0), 30.0).hair(0.3, 0.2),
            k(30.0, 0.0, (56.0, 78.0), (-42.0, 34.0), (-20.0, 50.0), (90.0, 0.0), 30.0),
            k(6.0, 0.0, (22.0, 18.0), (-22.0, 14.0), (20.0, 70.0), (50.0, 30.0), 70.0),
        ],
        // the gun shoots; the Engineer hangs on
        CannonShot => [
            k(16.0, 0.0, (34.0, 36.0), (-34.0, 20.0), (40.0, 50.0), (60.0, 30.0), 92.0),
            k(4.0, 0.0, (38.0, 30.0), (-40.0, 14.0), (70.0, 14.0), (74.0, 10.0), 90.0).shout(),
            k(-26.0, 1.0, (40.0, 4.0), (-30.0, 60.0), (120.0, 20.0), (116.0, 20.0), 146.0).shut().hair(-0.5, 0.4),
            k(-4.0, 0.0, (18.0, 16.0), (-18.0, 20.0), (50.0, 60.0), (60.0, 40.0), 110.0),
        ],
        CannonBlast => [
            k(24.0, 0.0, (50.0, 66.0), (-44.0, 40.0), (10.0, 60.0), (30.0, 60.0), 80.0).shut(),
            k(10.0, 0.0, (54.0, 50.0), (-50.0, 10.0), (72.0, 6.0), (76.0, 6.0), 90.0).shout(),
            k(-40.0, 5.0, (70.0, 10.0), (20.0, 40.0), (150.0, 10.0), (146.0, 10.0), 176.0).air().shout().hair(-0.8, 0.6),
            k(6.0, 0.0, (30.0, 44.0), (-20.0, 60.0), (40.0, 50.0), (60.0, 40.0), 80.0).shut(),
        ],
        // on one knee, hammering it together
        Deploy => [
            k(20.0, 0.0, (66.0, 90.0), (-6.0, 100.0), (140.0, 40.0), (50.0, 20.0), 160.0),
            k(40.0, 0.0, (76.0, 92.0), (-10.0, 104.0), (30.0, 10.0), (40.0, 10.0), 50.0).shout(),
            k(26.0, 0.0, (72.0, 92.0), (-10.0, 104.0), (100.0, 40.0), (40.0, 20.0), 140.0),
            k(-6.0, 0.0, (16.0, 10.0), (-16.0, 10.0), (-10.0, 60.0), (130.0, 20.0), 120.0).shout(),
        ],
        // kicks off backward and fires from the air
        VantageLeap => [
            k(24.0, 0.0, (60.0, 110.0), (20.0, 100.0), (30.0, 80.0), (60.0, 40.0), 90.0),
            k(26.0, 3.0, (70.0, 40.0), (40.0, 100.0), (44.0, 40.0), (62.0, 4.0), 90.0).air().shout().hair(-0.8, 0.4),
            k(-10.0, 3.0, (80.0, 70.0), (50.0, 110.0), (70.0, 60.0), (94.0, 10.0), 116.0).air().hair(-0.8, 0.6),
            k(20.0, 0.0, (56.0, 84.0), (-20.0, 80.0), (30.0, 74.0), (60.0, 30.0), 92.0).air(),
        ],
        // ---------------------------------------------------- staff
        StaffTwirl => [
            k(-6.0, 3.0, (14.0, 30.0), (-10.0, 40.0), (110.0, 40.0), (-40.0, 30.0), 250.0),
            k(8.0, 3.0, (26.0, 30.0), (-26.0, 30.0), (80.0, 10.0), (-70.0, 10.0), 92.0).aim(32.0, -6.0).hair(0.2, 0.3),
            k(4.0, 3.0, (22.0, 30.0), (-26.0, 30.0), (70.0, 30.0), (-70.0, 10.0), -60.0).hair(0.2, 0.3),
            k(-2.0, 2.0, (10.0, 18.0), (-8.0, 26.0), (30.0, 40.0), (-20.0, 20.0), 170.0),
        ],
        // leans on the air and points; the magic does the rest
        Cast => [
            k(-8.0, 3.0, (16.0, 30.0), (-16.0, 40.0), (30.0, 90.0), (60.0, 30.0), 190.0).hair(0.0, 0.3),
            k(10.0, 3.0, (26.0, 24.0), (-34.0, 24.0), (72.0, 6.0), (-80.0, 16.0), 100.0).hair(0.3, 0.3),
            k(8.0, 3.0, (26.0, 26.0), (-32.0, 26.0), (84.0, 6.0), (-90.0, 16.0), 116.0).hair(0.3, 0.2),
            k(-2.0, 2.0, (12.0, 20.0), (-10.0, 28.0), (30.0, 40.0), (-20.0, 20.0), 170.0),
        ],
        RuneSweep => [
            k(14.0, 0.0, (40.0, 80.0), (-20.0, 70.0), (-50.0, 10.0), (50.0, 40.0), -56.0),
            k(30.0, 0.0, (64.0, 94.0), (-48.0, 40.0), (30.0, 0.0), (-80.0, 10.0), 66.0).aim(40.0, 20.0).hair(0.3, 0.2),
            k(26.0, 0.0, (60.0, 92.0), (-46.0, 40.0), (70.0, 6.0), (-90.0, 10.0), 116.0),
            k(6.0, 0.0, (28.0, 44.0), (-18.0, 40.0), (30.0, 50.0), (-10.0, 30.0), 160.0),
        ],
        // curled up, then burst open
        GustRing => [
            k(20.0, 0.0, (80.0, 120.0), (60.0, 130.0), (40.0, 110.0), (50.0, 110.0), 170.0).air().shut(),
            k(-12.0, 1.0, (24.0, 30.0), (-34.0, 30.0), (110.0, 0.0), (-110.0, 0.0), 120.0).air().shout().hair(0.0, 0.9),
            k(-12.0, 1.0, (20.0, 24.0), (-30.0, 30.0), (120.0, 0.0), (-120.0, 0.0), 130.0).air().hair(0.0, 1.0),
            k(-4.0, 0.0, (20.0, 40.0), (-10.0, 50.0), (90.0, 20.0), (-60.0, 20.0), 170.0).air(),
        ],
        // both hands shove something enormous
        OrbPush => [
            k(-14.0, 4.0, (20.0, 40.0), (-20.0, 50.0), (20.0, 110.0), (30.0, 110.0), 176.0).hair(-0.2, 0.4),
            k(18.0, 4.0, (20.0, 20.0), (-40.0, 20.0), (72.0, 0.0), (64.0, 4.0), 120.0).shout().hair(0.5, 0.3),
            k(20.0, 4.0, (20.0, 20.0), (-42.0, 20.0), (70.0, 6.0), (62.0, 8.0), 116.0).hair(0.6, 0.3),
            k(0.0, 3.0, (14.0, 24.0), (-14.0, 34.0), (50.0, 40.0), (20.0, 40.0), 160.0),
        ],
        // a flick of the wrist from over the shoulder
        ArcFlick => [
            k(-10.0, 3.0, (20.0, 30.0), (-20.0, 40.0), (170.0, 50.0), (70.0, 20.0), 240.0),
            k(14.0, 3.0, (36.0, 30.0), (-36.0, 20.0), (78.0, 0.0), (-90.0, 20.0), 92.0).shout().hair(0.4, 0.3),
            k(16.0, 3.0, (36.0, 32.0), (-36.0, 20.0), (60.0, 0.0), (-100.0, 20.0), 74.0).hair(0.4, 0.2),
            k(-2.0, 2.0, (12.0, 20.0), (-10.0, 28.0), (40.0, 40.0), (-20.0, 20.0), 160.0),
        ],
        RuneBurst => [
            k(-10.0, 7.0, (20.0, 60.0), (-6.0, 70.0), (174.0, 6.0), (166.0, 6.0), 180.0).shut().hair(0.0, 0.8),
            k(16.0, 0.0, (50.0, 80.0), (-30.0, 60.0), (56.0, 10.0), (52.0, 14.0), 6.0).shout().hair(0.0, 1.2),
            k(14.0, 0.0, (48.0, 78.0), (-30.0, 58.0), (58.0, 12.0), (-110.0, 10.0), 4.0).hair(0.0, 0.9),
            k(0.0, 2.0, (16.0, 30.0), (-12.0, 34.0), (40.0, 30.0), (-20.0, 20.0), 170.0),
        ],
        Levitate => [
            k(16.0, 0.0, (60.0, 120.0), (40.0, 120.0), (30.0, 90.0), (30.0, 90.0), 150.0).air().shut(),
            k(-10.0, 2.0, (10.0, 10.0), (-12.0, 20.0), (60.0, 0.0), (-60.0, 0.0), 30.0).air().shout().hair(0.0, -1.0),
            k(-10.0, 3.0, (14.0, 20.0), (-12.0, 30.0), (80.0, 0.0), (-80.0, 0.0), 60.0).air().hair(0.0, -0.6),
            k(-4.0, 0.0, (20.0, 40.0), (-10.0, 50.0), (110.0, 20.0), (-70.0, 20.0), 170.0).air(),
        ],
        StarCall => [
            k(-20.0, 0.0, (30.0, 70.0), (-10.0, 70.0), (178.0, 0.0), (-70.0, 20.0), 184.0).air().hair(0.0, 0.5),
            k(24.0, 0.0, (30.0, 60.0), (-30.0, 60.0), (34.0, 0.0), (-120.0, 10.0), 56.0).air().shout().hair(0.2, 0.9),
            k(26.0, 0.0, (30.0, 60.0), (-30.0, 60.0), (26.0, 0.0), (-126.0, 10.0), 48.0).air().hair(0.2, 0.9),
            k(0.0, 0.0, (20.0, 40.0), (-10.0, 50.0), (80.0, 30.0), (-60.0, 20.0), 160.0).air(),
        ],
        // finger to the sky; then the finger comes down
        SkyCall => [
            k(-16.0, 4.0, (16.0, 30.0), (-14.0, 40.0), (40.0, 40.0), (176.0, 0.0), 150.0).hair(0.0, 0.7),
            k(12.0, 4.0, (26.0, 30.0), (-30.0, 30.0), (-40.0, 20.0), (72.0, 0.0), 120.0).shout().hair(0.2, 1.0),
            k(14.0, 4.0, (26.0, 30.0), (-30.0, 30.0), (-46.0, 20.0), (60.0, 0.0), 120.0).hair(0.2, 0.7),
            k(-2.0, 2.0, (12.0, 20.0), (-10.0, 28.0), (20.0, 34.0), (10.0, 40.0), 172.0),
        ],
        Cyclone => [
            k(18.0, 2.0, (30.0, 70.0), (-10.0, 80.0), (30.0, 100.0), (40.0, 100.0), 170.0).shut(),
            k(-6.0, 7.0, (10.0, 20.0), (-12.0, 40.0), (100.0, 0.0), (-100.0, 0.0), 110.0).air().shout().hair(0.9, 0.7),
            k(-6.0, 8.0, (10.0, 20.0), (-12.0, 40.0), (100.0, 0.0), (-100.0, 0.0), 110.0).air().turn().hair(0.9, 0.7),
            k(-2.0, 2.0, (12.0, 20.0), (-10.0, 28.0), (30.0, 40.0), (-20.0, 20.0), 170.0),
        ],
        // draws a circle in front of the chest and holds it there
        Ward => [
            k(8.0, 2.0, (14.0, 30.0), (-10.0, 40.0), (0.0, 40.0), (10.0, 40.0), 150.0).shut(),
            k(-6.0, 4.0, (18.0, 20.0), (-20.0, 30.0), (92.0, 10.0), (84.0, 10.0), 178.0).shout().hair(-0.2, 0.7),
            k(-8.0, 5.0, (18.0, 20.0), (-20.0, 30.0), (100.0, 10.0), (92.0, 10.0), 178.0).shut().hair(-0.2, 0.9),
            k(-3.0, 2.0, (10.0, 18.0), (-8.0, 26.0), (40.0, 40.0), (0.0, 30.0), 176.0),
        ],
        // drags the sky down with both hands
        MeteorCall => [
            k(-26.0, 6.0, (20.0, 40.0), (-20.0, 60.0), (190.0, 0.0), (184.0, 0.0), 196.0).air().shout().hair(0.0, 1.0),
            k(30.0, 3.0, (36.0, 40.0), (-44.0, 30.0), (50.0, 0.0), (44.0, 4.0), 76.0).shout().hair(0.4, 1.0),
            k(34.0, 2.0, (38.0, 44.0), (-46.0, 30.0), (36.0, 4.0), (30.0, 8.0), 64.0).hair(0.4, 0.8),
            k(0.0, 2.0, (14.0, 24.0), (-12.0, 30.0), (30.0, 40.0), (0.0, 30.0), 168.0),
        ],
        // ---------------------------------------------------- orbs and cards
        OrbFlick => [
            k(-8.0, 3.0, (70.0, 124.0), (56.0, 136.0), (30.0, 110.0), (40.0, 90.0), 150.0).air(),
            k(8.0, 3.0, (70.0, 124.0), (56.0, 136.0), (80.0, 0.0), (-60.0, 20.0), 90.0).air().hair(0.2, 0.3),
            k(6.0, 3.0, (70.0, 124.0), (56.0, 136.0), (100.0, 0.0), (-70.0, 20.0), 110.0).air().hair(0.2, 0.3),
            k(-2.0, 2.0, (74.0, 126.0), (60.0, 138.0), (40.0, 60.0), (20.0, 60.0), 130.0).air(),
        ],
        Blessing => [
            k(10.0, 2.0, (72.0, 126.0), (58.0, 138.0), (50.0, 100.0), (56.0, 96.0), 160.0).air().shut(),
            k(-16.0, 8.0, (12.0, 20.0), (-10.0, 30.0), (150.0, 0.0), (-150.0, 0.0), 170.0).air().shut().hair(0.0, 1.0),
            k(-18.0, 9.0, (12.0, 20.0), (-10.0, 30.0), (160.0, 0.0), (-160.0, 0.0), 180.0).air().shut().hair(0.0, 1.1),
            k(-4.0, 3.0, (70.0, 120.0), (56.0, 132.0), (40.0, 60.0), (20.0, 60.0), 130.0).air(),
        ],
        // hands apart, then the stars collide
        Converge => [
            k(-14.0, 6.0, (14.0, 30.0), (-14.0, 40.0), (130.0, 0.0), (-120.0, 0.0), 140.0).air().hair(0.0, 0.8),
            k(10.0, 6.0, (20.0, 30.0), (-30.0, 30.0), (80.0, 10.0), (76.0, 10.0), 90.0).air().shout().hair(0.3, 0.8),
            k(12.0, 5.0, (20.0, 30.0), (-32.0, 30.0), (84.0, 0.0), (80.0, 0.0), 94.0).air().hair(0.4, 0.6),
            k(-2.0, 2.0, (60.0, 110.0), (46.0, 124.0), (40.0, 60.0), (20.0, 60.0), 130.0).air(),
        ],
        // backhand, like dealing to someone you don't like
        CardFlick => [
            k(-4.0, 0.0, (20.0, 6.0), (-10.0, 24.0), (60.0, 130.0), (-30.0, 70.0), 220.0),
            k(-2.0, 0.0, (34.0, 10.0), (-28.0, 16.0), (90.0, 0.0), (-40.0, 80.0), 92.0).hair(0.3, 0.1),
            k(-8.0, 0.0, (34.0, 8.0), (-28.0, 18.0), (116.0, 0.0), (-40.0, 80.0), 130.0),
            k(-9.0, 0.0, (18.0, 2.0), (0.0, 20.0), (34.0, 96.0), (-18.0, 60.0), 150.0),
        ],
        CardFan => [
            k(16.0, 0.0, (30.0, 40.0), (-26.0, 36.0), (40.0, 130.0), (56.0, 110.0), 200.0),
            k(-14.0, 1.0, (40.0, 6.0), (-26.0, 30.0), (96.0, 0.0), (-110.0, 0.0), 96.0).turn().hair(0.5, 0.3),
            k(-12.0, 1.0, (40.0, 6.0), (-26.0, 30.0), (100.0, 0.0), (-110.0, 0.0), 110.0).shout().hair(0.5, 0.3),
            k(-9.0, 0.0, (18.0, 2.0), (0.0, 20.0), (34.0, 96.0), (-18.0, 60.0), 150.0),
        ],
        // shakes, blows on them, rolls
        Dice => [
            k(6.0, 0.0, (18.0, 10.0), (-10.0, 20.0), (30.0, 130.0), (50.0, 118.0), 180.0).shut(),
            k(26.0, 0.0, (50.0, 60.0), (-36.0, 20.0), (-30.0, 60.0), (60.0, 0.0), 60.0).shout(),
            k(-16.0, 2.0, (24.0, 6.0), (-14.0, 24.0), (160.0, 10.0), (150.0, 20.0), 176.0).shout().hair(0.0, 0.5),
            k(-9.0, 0.0, (18.0, 2.0), (0.0, 20.0), (34.0, 96.0), (-18.0, 60.0), 150.0),
        ],
        // ---------------------------------------------------- pistols
        PistolWhip => [
            k(-8.0, 0.0, (20.0, 10.0), (-20.0, 20.0), (150.0, 60.0), (-40.0, 60.0), 230.0),
            k(12.0, 0.0, (36.0, 26.0), (-32.0, 10.0), (76.0, 0.0), (-60.0, 60.0), 90.0).aim(32.0, -6.0).shout(),
            k(16.0, 0.0, (36.0, 28.0), (-34.0, 10.0), (40.0, 10.0), (-60.0, 60.0), 50.0),
            k(-4.0, 0.0, (16.0, 6.0), (-8.0, 12.0), (30.0, 80.0), (0.0, 80.0), 110.0),
        ],
        // from the hip, elbow in, leaning away from it
        HipShot => [
            k(4.0, 0.0, (24.0, 14.0), (-16.0, 16.0), (-30.0, 60.0), (-30.0, 60.0), 40.0),
            k(-12.0, 0.0, (34.0, 6.0), (-18.0, 26.0), (30.0, 74.0), (-60.0, 60.0), 92.0).w2(20.0),
            k(-16.0, 0.0, (34.0, 4.0), (-18.0, 30.0), (30.0, 96.0), (-60.0, 60.0), 124.0).w2(20.0).hair(-0.2, 0.1),
            k(-6.0, 0.0, (20.0, 4.0), (-10.0, 14.0), (20.0, 80.0), (-20.0, 60.0), 110.0).w2(40.0),
        ],
        GunSpin => [
            k(10.0, 0.0, (80.0, 120.0), (50.0, 120.0), (60.0, 100.0), (60.0, 100.0), 180.0).air().spin(-20.0),
            k(-6.0, 0.0, (60.0, 20.0), (-60.0, 20.0), (92.0, 0.0), (-92.0, 0.0), 92.0).w2(-92.0).air().spin(-130.0).shout().hair(0.4, 0.4),
            k(-6.0, 0.0, (60.0, 20.0), (-60.0, 20.0), (92.0, 0.0), (-92.0, 0.0), 92.0).w2(-92.0).air().spin(-250.0).hair(0.4, 0.4),
            k(-6.0, 0.0, (50.0, 60.0), (-20.0, 60.0), (70.0, 40.0), (-60.0, 20.0), 110.0).w2(-60.0).air().spin(-360.0),
        ],
        // one leg up, one gun crossed over the other
        SplitShot => [
            k(-4.0, 0.0, (70.0, 100.0), (-10.0, 80.0), (50.0, 100.0), (50.0, 100.0), 170.0).air(),
            k(-14.0, 0.0, (84.0, 20.0), (-46.0, 60.0), (104.0, 0.0), (108.0, 0.0), 90.0).w2(96.0).air().shout().hair(-0.1, 0.3),
            k(-20.0, 0.0, (88.0, 20.0), (-46.0, 60.0), (116.0, 6.0), (90.0, 40.0), 120.0).w2(110.0).air().hair(-0.2, 0.4),
            k(-6.0, 0.0, (50.0, 60.0), (-20.0, 60.0), (60.0, 40.0), (40.0, 40.0), 110.0).air(),
        ],
        // knees up, both guns between the feet
        DownShot => [
            k(10.0, 0.0, (90.0, 120.0), (70.0, 120.0), (60.0, 80.0), (60.0, 80.0), 120.0).air(),
            k(22.0, 2.0, (100.0, 80.0), (-60.0, 80.0), (-8.0, 0.0), (-14.0, 0.0), 14.0).w2(6.0).air().shout().hair(0.0, -0.2),
            k(14.0, 4.0, (104.0, 90.0), (-64.0, 90.0), (4.0, 30.0), (-4.0, 30.0), 40.0).w2(30.0).air().hair(0.0, -0.4),
            k(0.0, 0.0, (50.0, 60.0), (-20.0, 60.0), (40.0, 40.0), (10.0, 40.0), 60.0).air(),
        ],
        TwinVolley => [
            k(6.0, 0.0, (30.0, 30.0), (-28.0, 26.0), (20.0, 120.0), (30.0, 120.0), 170.0),
            k(10.0, 0.0, (48.0, 44.0), (-44.0, 12.0), (80.0, 0.0), (70.0, 40.0), 90.0).w2(120.0).shout(),
            k(6.0, 0.0, (46.0, 42.0), (-42.0, 14.0), (66.0, 44.0), (84.0, 0.0), 122.0).w2(90.0).shout(),
            k(-2.0, 0.0, (22.0, 14.0), (-18.0, 16.0), (30.0, 90.0), (20.0, 90.0), 130.0),
        ],
        Cartwheel => [
            k(24.0, 0.0, (40.0, 60.0), (-40.0, 20.0), (120.0, 10.0), (100.0, 10.0), 130.0).spin(20.0),
            k(0.0, -2.0, (46.0, 4.0), (-46.0, 4.0), (176.0, 0.0), (90.0, 0.0), 176.0).w2(-90.0).air().spin(170.0).shout().hair(0.2, 0.3),
            k(0.0, 0.0, (50.0, 10.0), (-50.0, 10.0), (170.0, 0.0), (100.0, 0.0), 176.0).w2(90.0).air().spin(280.0).hair(0.2, 0.3),
            k(-6.0, 0.0, (30.0, 14.0), (-20.0, 20.0), (84.0, 10.0), (-60.0, 40.0), 92.0).spin(360.0),
        ],
        // not even looking
        BehindBack => [
            k(-6.0, 0.0, (20.0, 8.0), (-14.0, 16.0), (20.0, 120.0), (-40.0, 40.0), 180.0),
            k(-18.0, 0.0, (40.0, 6.0), (-10.0, 40.0), (-60.0, 30.0), (60.0, 100.0), 94.0).w2(170.0).shut().hair(0.0, 0.1),
            k(-20.0, 0.0, (40.0, 4.0), (-10.0, 44.0), (-66.0, 40.0), (60.0, 104.0), 120.0).w2(170.0).shout(),
            k(-8.0, 0.0, (18.0, 4.0), (-8.0, 12.0), (24.0, 70.0), (-20.0, 60.0), 460.0).w2(18.0),
        ],
        GunTwirl => [
            k(-6.0, 0.0, (18.0, 4.0), (-8.0, 12.0), (30.0, 70.0), (20.0, 70.0), 100.0),
            k(-14.0, 1.0, (30.0, 4.0), (-20.0, 16.0), (110.0, 20.0), (-100.0, 20.0), 330.0).w2(-330.0).shout().hair(0.1, 0.3),
            k(-10.0, 1.0, (30.0, 4.0), (-20.0, 16.0), (150.0, 20.0), (130.0, 20.0), 560.0).w2(170.0).hair(0.1, 0.3),
            k(-8.0, 0.0, (16.0, 2.0), (-4.0, 8.0), (0.0, 40.0), (-10.0, 40.0), 740.0).w2(20.0).shut(),
        ],
        // guns out both sides, spinning on a heel
        BulletDance => [
            k(14.0, 0.0, (30.0, 50.0), (-26.0, 50.0), (60.0, 120.0), (60.0, 120.0), 200.0),
            k(-6.0, 1.0, (60.0, 90.0), (-4.0, 6.0), (94.0, 0.0), (-94.0, 0.0), 90.0).w2(-90.0).shout().hair(0.8, 0.3),
            k(-6.0, 1.0, (50.0, 90.0), (-4.0, 6.0), (110.0, 0.0), (-70.0, 0.0), 110.0).w2(-70.0).turn().shout().hair(0.8, 0.3),
            k(-8.0, 0.0, (20.0, 4.0), (-10.0, 12.0), (40.0, 110.0), (30.0, 110.0), 180.0),
        ],
        // side-on, one arm, all the time in the world
        DeadEye => [
            k(-4.0, 0.0, (16.0, 4.0), (-16.0, 4.0), (120.0, 40.0), (-30.0, 90.0), 176.0).shut(),
            k(-6.0, 0.0, (22.0, 2.0), (-22.0, 2.0), (96.0, 0.0), (-34.0, 96.0), 90.0).w2(20.0),
            k(-18.0, 0.0, (24.0, 0.0), (-20.0, 16.0), (134.0, 14.0), (-34.0, 96.0), 146.0).w2(20.0).hair(-0.5, 0.3),
            k(-6.0, 0.0, (16.0, 2.0), (-6.0, 8.0), (40.0, 116.0), (-20.0, 60.0), 176.0).w2(18.0),
        ],
        // ---------------------------------------------------- everyone
        Breathe => [
            k(14.0, 0.0, (20.0, 40.0), (-14.0, 36.0), (10.0, 30.0), (16.0, 30.0), 20.0).shut(),
            k(-10.0, 0.0, (10.0, 4.0), (-10.0, 4.0), (-30.0, 30.0), (-40.0, 30.0), 10.0).shut().hair(0.0, 0.4),
            k(-12.0, 0.0, (10.0, 4.0), (-10.0, 4.0), (-36.0, 30.0), (-46.0, 30.0), 10.0).shut().hair(0.0, 0.5),
            k(4.0, 0.0, (12.0, 10.0), (-10.0, 10.0), (40.0, 100.0), (50.0, 100.0), 120.0).shout(),
        ],
        _ => return None,
    })
}
