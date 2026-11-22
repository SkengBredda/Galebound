//! Fighting stances: how the body stands at each moment of a weapon's
//! attack - the guard, the wind-up, the strike and the recovery.
//!
//! These numbers came from the weapon sprite sheets, and you can edit them
//! here. A stance says WHERE the body is, not which way each joint bends:
//! put a hand where you want it and `charsprite.rs` works out how the arm
//! has to fold to get there. That is why the same stance suits any
//! character, whatever shape they are.
//!
//! Units are pixels of the drawing the sheets were made from, measured
//! from the ground between the feet: x forward (the way the character
//! faces), y up. The game scales them to the sprite, so a hand placed too
//! far out simply ends up with a straight arm pointing at it.
//!
//! Rough sizes to steer by: hips 132 above the ground is a light crouch
//! and 118 a deep one, the shoulder sits around 230, the top of the head
//! around 340, and the feet rest about 40 apart.

/// Where a hand goes.
#[derive(Clone, Copy, Debug)]
pub enum Hand {
    /// A fixed spot: (forward, up).
    At(f32, f32),
    /// Reaching straight out from the shoulder: (angle, how far).
    /// The angle is 0 pointing forward and 90 straight up; the distance is
    /// a share of the arm's length, so 1.0 is a fully stretched arm.
    Reach(f32, f32),
    /// Holding the weapon the other hand is holding, for two-handed
    /// weapons: (how far along it from the main grip, how far below it).
    Grip(f32, f32),
    /// On the bowstring, ready to draw.
    Nock,
}
pub use Hand::{At, Grip, Nock, Reach};

#[derive(Clone, Copy, Debug)]
pub struct Stance {
    /// What this moment of the attack is, for the preview sheets.
    pub name: &'static str,
    /// Hips: how far forward of the middle, and how high off the ground.
    pub dx: f32,
    pub h: f32,
    /// How far the body leans forward, and how much the back curls on top
    /// of that (both in degrees).
    pub lean: f32,
    pub bend: f32,
    /// Feet: (how far forward, how far off the ground, heel lift in degrees).
    /// The front foot is the leading one.
    pub front_foot: (f32, f32, f32),
    pub back_foot: (f32, f32, f32),
    /// The hand holding the weapon, and the other one.
    pub front_hand: Hand,
    pub back_hand: Hand,
    /// Pull the front elbow toward this spot when the arm could fold
    /// either way (drawing a bow, mainly).
    pub elbow: Option<(f32, f32)>,
    /// The weapon's angle: 0 points forward, 90 straight up, 180 backward.
    pub a: f32,
    /// The off-hand's weapon or shield angle, measured the same way.
    pub a2: f32,
}

/// Sword & Shield: Guard, Wind-up, Slash, Follow-through, Thrust, Shield Block
pub static SWORD_SHIELD: [Stance; 6] = [
    Stance { name: "Guard", dx: 0.0, h: 132.0, lean: 4.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(-8.0, 178.0), back_hand: At(58.0, 212.0), elbow: None, a: 50.0, a2: -6.0 },
    Stance { name: "Wind-up", dx: -8.0, h: 134.0, lean: -2.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(-58.0, 268.0), back_hand: At(60.0, 222.0), elbow: None, a: 125.0, a2: -6.0 },
    Stance { name: "Slash", dx: 14.0, h: 128.0, lean: 10.0, bend: 0.0, front_foot: (50.0, 0.0, 0.0), back_foot: (-46.0, 0.0, 22.0), front_hand: Reach(-4.0, 0.9), back_hand: At(34.0, 196.0), elbow: None, a: 8.0, a2: 16.0 },
    Stance { name: "Follow-through", dx: 18.0, h: 124.0, lean: 18.0, bend: 0.0, front_foot: (52.0, 0.0, 0.0), back_foot: (-46.0, 0.0, 30.0), front_hand: At(70.0, 140.0), back_hand: At(44.0, 204.0), elbow: None, a: -48.0, a2: 14.0 },
    Stance { name: "Thrust", dx: 22.0, h: 120.0, lean: 14.0, bend: 0.0, front_foot: (66.0, 0.0, 0.0), back_foot: (-52.0, 0.0, 38.0), front_hand: Reach(-3.0, 1.0), back_hand: At(40.0, 204.0), elbow: None, a: 0.0, a2: 12.0 },
    Stance { name: "Shield Block", dx: -4.0, h: 122.0, lean: 6.0, bend: 0.0, front_foot: (40.0, 0.0, 0.0), back_foot: (-44.0, 0.0, 0.0), front_hand: At(-20.0, 160.0), back_hand: At(70.0, 238.0), elbow: None, a: -15.0, a2: -12.0 },
];

/// Greatsword: Tail Guard, Wind-up, Overhead Chop, Follow-through, Sweep Wind-up, Sweep
pub static GREATSWORD: [Stance; 6] = [
    Stance { name: "Tail Guard", dx: 0.0, h: 138.0, lean: 2.0, bend: 0.0, front_foot: (30.0, 0.0, 0.0), back_foot: (-34.0, 0.0, 0.0), front_hand: At(40.0, 162.0), back_hand: Grip(-20.0, 0.0), elbow: None, a: -140.0, a2: 0.0 },
    Stance { name: "Wind-up", dx: -6.0, h: 136.0, lean: -6.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(-16.0, 338.0), back_hand: Grip(-20.0, 0.0), elbow: None, a: 160.0, a2: 0.0 },
    Stance { name: "Overhead Chop", dx: 12.0, h: 128.0, lean: 12.0, bend: 0.0, front_foot: (50.0, 0.0, 0.0), back_foot: (-44.0, 0.0, 20.0), front_hand: At(96.0, 230.0), back_hand: Grip(-20.0, 0.0), elbow: None, a: 12.0, a2: 0.0 },
    Stance { name: "Follow-through", dx: 16.0, h: 118.0, lean: 24.0, bend: 0.0, front_foot: (54.0, 0.0, 0.0), back_foot: (-46.0, 0.0, 30.0), front_hand: At(58.0, 128.0), back_hand: Grip(-20.0, 0.0), elbow: None, a: -28.0, a2: 0.0 },
    Stance { name: "Sweep Wind-up", dx: -8.0, h: 126.0, lean: 4.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(-40.0, 185.0), back_hand: Grip(-20.0, 0.0), elbow: None, a: 178.0, a2: 0.0 },
    Stance { name: "Sweep", dx: 14.0, h: 124.0, lean: 10.0, bend: 0.0, front_foot: (50.0, 0.0, 0.0), back_foot: (-46.0, 0.0, 25.0), front_hand: At(82.0, 190.0), back_hand: Grip(-20.0, 0.0), elbow: None, a: -6.0, a2: 0.0 },
];

/// Greatshield: Guard, Brace, Bash Wind-up, Shield Bash, Slam Wind-up, Shield Slam
pub static GREATSHIELD: [Stance; 6] = [
    Stance { name: "Guard", dx: 0.0, h: 126.0, lean: 8.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(48.0, 205.0), back_hand: At(62.0, 125.0), elbow: None, a: 0.0, a2: 0.0 },
    Stance { name: "Brace", dx: 0.0, h: 108.0, lean: 14.0, bend: 0.0, front_foot: (44.0, 0.0, 0.0), back_foot: (-50.0, 0.0, 20.0), front_hand: At(54.0, 188.0), back_hand: At(66.0, 100.0), elbow: None, a: 0.0, a2: 0.0 },
    Stance { name: "Bash Wind-up", dx: -12.0, h: 124.0, lean: -2.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(20.0, 200.0), back_hand: At(38.0, 140.0), elbow: None, a: 0.0, a2: -8.0 },
    Stance { name: "Shield Bash", dx: 22.0, h: 122.0, lean: 16.0, bend: 0.0, front_foot: (62.0, 0.0, 0.0), back_foot: (-50.0, 0.0, 35.0), front_hand: At(92.0, 215.0), back_hand: At(112.0, 160.0), elbow: None, a: 0.0, a2: 10.0 },
    Stance { name: "Slam Wind-up", dx: 0.0, h: 138.0, lean: -8.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(-6.0, 300.0), back_hand: At(40.0, 312.0), elbow: None, a: 0.0, a2: 75.0 },
    Stance { name: "Shield Slam", dx: 14.0, h: 114.0, lean: 26.0, bend: 0.0, front_foot: (56.0, 0.0, 0.0), back_foot: (-48.0, 0.0, 30.0), front_hand: At(92.0, 192.0), back_hand: At(98.0, 100.0), elbow: None, a: 0.0, a2: 6.0 },
];

/// Twin Daggers: Guard, Wind-up, Lunging Stab, Off-hand Slash, Overhand Stab, Cross Guard
pub static TWIN_DAGGERS: [Stance; 6] = [
    Stance { name: "Guard", dx: 0.0, h: 130.0, lean: 6.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(8.0, 208.0), back_hand: At(58.0, 226.0), elbow: None, a: 35.0, a2: 55.0 },
    Stance { name: "Wind-up", dx: -6.0, h: 130.0, lean: 0.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(-48.0, 232.0), back_hand: At(62.0, 232.0), elbow: None, a: 20.0, a2: 70.0 },
    Stance { name: "Lunging Stab", dx: 20.0, h: 122.0, lean: 12.0, bend: 0.0, front_foot: (62.0, 0.0, 0.0), back_foot: (-50.0, 0.0, 36.0), front_hand: Reach(-3.0, 1.0), back_hand: At(30.0, 206.0), elbow: None, a: 0.0, a2: 40.0 },
    Stance { name: "Off-hand Slash", dx: 16.0, h: 124.0, lean: 10.0, bend: 0.0, front_foot: (58.0, 0.0, 0.0), back_foot: (-48.0, 0.0, 25.0), front_hand: At(4.0, 200.0), back_hand: Reach(-10.0, 0.9), elbow: None, a: 30.0, a2: -12.0 },
    Stance { name: "Overhand Stab", dx: 18.0, h: 120.0, lean: 18.0, bend: 0.0, front_foot: (60.0, 0.0, 0.0), back_foot: (-50.0, 0.0, 35.0), front_hand: At(92.0, 170.0), back_hand: At(46.0, 204.0), elbow: None, a: -80.0, a2: 40.0 },
    Stance { name: "Cross Guard", dx: 0.0, h: 128.0, lean: 2.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(74.0, 236.0), back_hand: At(66.0, 228.0), elbow: None, a: 115.0, a2: 60.0 },
];

/// Katana: Chudan Guard, Jodan Wind-up, Men Cut, Follow-through, Waki Wind-up, Do Cut
pub static KATANA: [Stance; 6] = [
    Stance { name: "Chudan Guard", dx: 0.0, h: 134.0, lean: 2.0, bend: 0.0, front_foot: (30.0, 0.0, 0.0), back_foot: (-30.0, 0.0, 12.0), front_hand: At(46.0, 182.0), back_hand: Grip(-30.0, 0.0), elbow: None, a: 22.0, a2: 0.0 },
    Stance { name: "Jodan Wind-up", dx: 0.0, h: 138.0, lean: -3.0, bend: 0.0, front_foot: (30.0, 0.0, 0.0), back_foot: (-30.0, 0.0, 12.0), front_hand: At(-4.0, 340.0), back_hand: Grip(-30.0, 0.0), elbow: None, a: 135.0, a2: 0.0 },
    Stance { name: "Men Cut", dx: 14.0, h: 130.0, lean: 8.0, bend: 0.0, front_foot: (50.0, 0.0, 0.0), back_foot: (-36.0, 0.0, 25.0), front_hand: At(104.0, 234.0), back_hand: Grip(-30.0, 0.0), elbow: None, a: 8.0, a2: 0.0 },
    Stance { name: "Follow-through", dx: 16.0, h: 126.0, lean: 12.0, bend: 0.0, front_foot: (52.0, 0.0, 0.0), back_foot: (-36.0, 0.0, 25.0), front_hand: At(60.0, 158.0), back_hand: Grip(-30.0, 0.0), elbow: None, a: -28.0, a2: 0.0 },
    Stance { name: "Waki Wind-up", dx: -6.0, h: 128.0, lean: 4.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(-28.0, 168.0), back_hand: Grip(-30.0, 0.0), elbow: None, a: -155.0, a2: 0.0 },
    Stance { name: "Do Cut", dx: 18.0, h: 122.0, lean: 12.0, bend: 0.0, front_foot: (60.0, 0.0, 0.0), back_foot: (-48.0, 0.0, 32.0), front_hand: At(112.0, 196.0), back_hand: Grip(-30.0, 0.0), elbow: None, a: -4.0, a2: 0.0 },
];

/// Kusarigama: Guard, Weight Spin, Weight Throw, Snare & Pull, Kama Strike, Follow-through
pub static KUSARIGAMA: [Stance; 6] = [
    Stance { name: "Guard", dx: 0.0, h: 130.0, lean: 4.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(-48.0, 262.0), back_hand: At(62.0, 206.0), elbow: None, a: 75.0, a2: 0.0 },
    Stance { name: "Weight Spin", dx: 0.0, h: 130.0, lean: 2.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(-18.0, 192.0), back_hand: At(88.0, 292.0), elbow: None, a: 35.0, a2: 0.0 },
    Stance { name: "Weight Throw", dx: 14.0, h: 126.0, lean: 10.0, bend: 0.0, front_foot: (52.0, 0.0, 0.0), back_foot: (-44.0, 0.0, 20.0), front_hand: At(-14.0, 200.0), back_hand: Reach(2.0, 1.0), elbow: None, a: 60.0, a2: 0.0 },
    Stance { name: "Snare & Pull", dx: -10.0, h: 128.0, lean: -8.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(-60.0, 264.0), back_hand: At(26.0, 214.0), elbow: None, a: 100.0, a2: 0.0 },
    Stance { name: "Kama Strike", dx: 22.0, h: 122.0, lean: 14.0, bend: 0.0, front_foot: (62.0, 0.0, 0.0), back_foot: (-50.0, 0.0, 36.0), front_hand: Reach(-4.0, 0.9), back_hand: At(20.0, 196.0), elbow: None, a: 15.0, a2: 0.0 },
    Stance { name: "Follow-through", dx: 22.0, h: 120.0, lean: 20.0, bend: 0.0, front_foot: (62.0, 0.0, 0.0), back_foot: (-50.0, 0.0, 36.0), front_hand: At(60.0, 138.0), back_hand: At(5.0, 200.0), elbow: None, a: -55.0, a2: 0.0 },
];

/// Gauntlets: Guard, Jab, Cross, Body Hook, Uppercut, High Block
pub static GAUNTLETS: [Stance; 6] = [
    Stance { name: "Guard", dx: 0.0, h: 130.0, lean: 6.0, bend: 0.0, front_foot: (36.0, 0.0, 0.0), back_foot: (-38.0, 0.0, 14.0), front_hand: At(22.0, 232.0), back_hand: At(64.0, 238.0), elbow: None, a: 0.0, a2: 0.0 },
    Stance { name: "Jab", dx: 6.0, h: 130.0, lean: 8.0, bend: 0.0, front_foot: (46.0, 0.0, 0.0), back_foot: (-38.0, 0.0, 14.0), front_hand: At(20.0, 232.0), back_hand: Reach(3.0, 1.0), elbow: None, a: 0.0, a2: 0.0 },
    Stance { name: "Cross", dx: 14.0, h: 126.0, lean: 14.0, bend: 0.0, front_foot: (46.0, 0.0, 0.0), back_foot: (-44.0, 0.0, 40.0), front_hand: Reach(3.0, 1.0), back_hand: At(40.0, 224.0), elbow: None, a: 0.0, a2: 0.0 },
    Stance { name: "Body Hook", dx: 8.0, h: 120.0, lean: 12.0, bend: 0.0, front_foot: (46.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 20.0), front_hand: At(20.0, 234.0), back_hand: At(94.0, 196.0), elbow: None, a: 0.0, a2: 0.0 },
    Stance { name: "Uppercut", dx: 10.0, h: 138.0, lean: -2.0, bend: 0.0, front_foot: (42.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 35.0), front_hand: At(78.0, 266.0), back_hand: At(30.0, 236.0), elbow: None, a: 0.0, a2: 0.0 },
    Stance { name: "High Block", dx: 0.0, h: 124.0, lean: 10.0, bend: 0.0, front_foot: (36.0, 0.0, 0.0), back_foot: (-38.0, 0.0, 14.0), front_hand: At(52.0, 262.0), back_hand: At(72.0, 268.0), elbow: None, a: 0.0, a2: 0.0 },
];

/// Nunchucks: Underarm Guard, Shoulder Wind-up, Downward Strike, Follow-through, Low Whip, Chain Block
pub static NUNCHUCKS: [Stance; 6] = [
    Stance { name: "Underarm Guard", dx: 0.0, h: 132.0, lean: 4.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(22.0, 222.0), back_hand: At(60.0, 240.0), elbow: None, a: 175.0, a2: 185.0 },
    Stance { name: "Shoulder Wind-up", dx: -6.0, h: 132.0, lean: 0.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(-34.0, 266.0), back_hand: At(58.0, 232.0), elbow: None, a: 115.0, a2: -85.0 },
    Stance { name: "Downward Strike", dx: 14.0, h: 126.0, lean: 10.0, bend: 0.0, front_foot: (50.0, 0.0, 0.0), back_foot: (-44.0, 0.0, 25.0), front_hand: Reach(2.0, 0.9), back_hand: At(24.0, 218.0), elbow: None, a: 25.0, a2: 5.0 },
    Stance { name: "Follow-through", dx: 14.0, h: 124.0, lean: 14.0, bend: 0.0, front_foot: (50.0, 0.0, 0.0), back_foot: (-44.0, 0.0, 25.0), front_hand: At(60.0, 165.0), back_hand: At(18.0, 215.0), elbow: None, a: -50.0, a2: -95.0 },
    Stance { name: "Low Whip", dx: 12.0, h: 112.0, lean: 20.0, bend: 0.0, front_foot: (54.0, 0.0, 0.0), back_foot: (-48.0, 0.0, 30.0), front_hand: At(74.0, 118.0), back_hand: At(10.0, 190.0), elbow: None, a: -12.0, a2: 6.0 },
    Stance { name: "Chain Block", dx: 0.0, h: 128.0, lean: 2.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(-12.0, 334.0), back_hand: At(75.0, 334.0), elbow: None, a: 0.0, a2: 0.0 },
];

/// War Staff: Guard, Wind-up, Overhead Strike, Thrust, Low Sweep, High Block
pub static WAR_STAFF: [Stance; 6] = [
    Stance { name: "Guard", dx: 0.0, h: 132.0, lean: 4.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(-6.0, 172.0), back_hand: Grip(72.0, 0.0), elbow: None, a: 32.0, a2: 0.0 },
    Stance { name: "Wind-up", dx: -6.0, h: 136.0, lean: -4.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(-18.0, 214.0), back_hand: Grip(72.0, 0.0), elbow: None, a: 108.0, a2: 0.0 },
    Stance { name: "Overhead Strike", dx: 14.0, h: 126.0, lean: 12.0, bend: 0.0, front_foot: (52.0, 0.0, 0.0), back_foot: (-44.0, 0.0, 25.0), front_hand: At(40.0, 204.0), back_hand: Grip(72.0, 0.0), elbow: None, a: 12.0, a2: 0.0 },
    Stance { name: "Thrust", dx: 22.0, h: 122.0, lean: 14.0, bend: 0.0, front_foot: (64.0, 0.0, 0.0), back_foot: (-50.0, 0.0, 36.0), front_hand: At(48.0, 214.0), back_hand: Grip(72.0, 0.0), elbow: None, a: 2.0, a2: 0.0 },
    Stance { name: "Low Sweep", dx: 10.0, h: 110.0, lean: 22.0, bend: 0.0, front_foot: (56.0, 0.0, 0.0), back_foot: (-50.0, 0.0, 30.0), front_hand: At(20.0, 150.0), back_hand: Grip(72.0, 0.0), elbow: None, a: -22.0, a2: 0.0 },
    Stance { name: "High Block", dx: 0.0, h: 128.0, lean: 0.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(-34.0, 334.0), back_hand: Grip(84.0, 0.0), elbow: None, a: 3.0, a2: 0.0 },
];

/// Bow: Ready, Raise, Full Draw, Release, Follow-through, Nock Arrow
pub static BOW: [Stance; 6] = [
    Stance { name: "Ready", dx: 0.0, h: 136.0, lean: 0.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: Nock, back_hand: At(48.0, 170.0), elbow: None, a: -50.0, a2: 0.0 },
    Stance { name: "Raise", dx: 0.0, h: 136.0, lean: 0.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: Nock, back_hand: At(120.0, 236.0), elbow: None, a: 2.0, a2: 0.0 },
    Stance { name: "Full Draw", dx: 0.0, h: 136.0, lean: -3.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(-25.0, 245.0), back_hand: At(106.0, 240.0), elbow: Some((-90.0, 240.0)), a: 2.0, a2: 0.0 },
    Stance { name: "Release", dx: 0.0, h: 136.0, lean: -3.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(-40.0, 247.0), back_hand: At(106.0, 240.0), elbow: Some((-98.0, 252.0)), a: 2.0, a2: 0.0 },
    Stance { name: "Follow-through", dx: 0.0, h: 136.0, lean: 0.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(-22.0, 236.0), back_hand: At(132.0, 226.0), elbow: None, a: -14.0, a2: 0.0 },
    Stance { name: "Nock Arrow", dx: 0.0, h: 136.0, lean: 2.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: Nock, back_hand: At(70.0, 200.0), elbow: None, a: -20.0, a2: 0.0 },
];

/// Crossbow: Low Ready, Aim, Fire, Recoil, Span String, Load Bolt
pub static CROSSBOW: [Stance; 6] = [
    Stance { name: "Low Ready", dx: 0.0, h: 134.0, lean: 4.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(8.0, 188.0), back_hand: Grip(70.2, 8.1), elbow: None, a: -32.0, a2: 0.0 },
    Stance { name: "Aim", dx: 0.0, h: 132.0, lean: 6.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(6.0, 238.0), back_hand: Grip(70.2, 8.1), elbow: None, a: 0.0, a2: 0.0 },
    Stance { name: "Fire", dx: -2.0, h: 132.0, lean: 6.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(6.0, 238.0), back_hand: Grip(70.2, 8.1), elbow: None, a: 0.0, a2: 0.0 },
    Stance { name: "Recoil", dx: -4.0, h: 132.0, lean: 2.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(2.0, 240.0), back_hand: Grip(70.2, 8.1), elbow: None, a: 7.0, a2: 0.0 },
    Stance { name: "Span String", dx: 0.0, h: 104.0, lean: 40.0, bend: 22.0, front_foot: (44.0, 0.0, 0.0), back_foot: (-44.0, 0.0, 0.0), front_hand: At(74.0, 94.0), back_hand: At(84.0, 90.0), elbow: None, a: -90.0, a2: 0.0 },
    Stance { name: "Load Bolt", dx: 0.0, h: 134.0, lean: 4.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(10.0, 196.0), back_hand: Grip(59.4, -12.2), elbow: None, a: -12.0, a2: 0.0 },
];

/// Greatbow: Ready, Raise, Full Draw, Release, Follow-through, Nock Arrow
pub static GREATBOW: [Stance; 6] = [
    Stance { name: "Ready", dx: 0.0, h: 138.0, lean: 0.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: Nock, back_hand: At(84.0, 162.0), elbow: None, a: 0.0, a2: 0.0 },
    Stance { name: "Raise", dx: 0.0, h: 136.0, lean: -4.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: Nock, back_hand: At(108.0, 240.0), elbow: None, a: 10.0, a2: 0.0 },
    Stance { name: "Full Draw", dx: -6.0, h: 128.0, lean: -10.0, bend: 0.0, front_foot: (46.0, 0.0, 0.0), back_foot: (-44.0, 0.0, 0.0), front_hand: At(-43.0, 230.0), back_hand: At(81.0, 261.0), elbow: Some((-100.0, 224.0)), a: 14.0, a2: 0.0 },
    Stance { name: "Release", dx: -6.0, h: 128.0, lean: -10.0, bend: 0.0, front_foot: (46.0, 0.0, 0.0), back_foot: (-44.0, 0.0, 0.0), front_hand: At(-58.0, 228.0), back_hand: At(81.0, 261.0), elbow: Some((-108.0, 236.0)), a: 14.0, a2: 0.0 },
    Stance { name: "Follow-through", dx: 0.0, h: 132.0, lean: -4.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(-44.0, 226.0), back_hand: At(112.0, 250.0), elbow: Some((-100.0, 200.0)), a: 0.0, a2: 0.0 },
    Stance { name: "Nock Arrow", dx: 0.0, h: 136.0, lean: 2.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: Nock, back_hand: At(74.0, 206.0), elbow: None, a: -25.0, a2: 0.0 },
];

/// Cosmic Orbs: Channel, Gather, Star Push, Raise, Meteor Slam, Orbit Guard
pub static COSMIC_ORBS: [Stance; 6] = [
    Stance { name: "Channel", dx: 0.0, h: 134.0, lean: 2.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(34.0, 200.0), back_hand: At(70.0, 228.0), elbow: None, a: 0.0, a2: 0.0 },
    Stance { name: "Gather", dx: -8.0, h: 126.0, lean: 4.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(-34.0, 178.0), back_hand: At(-2.0, 196.0), elbow: None, a: 0.0, a2: 0.0 },
    Stance { name: "Star Push", dx: 18.0, h: 124.0, lean: 12.0, bend: 0.0, front_foot: (60.0, 0.0, 0.0), back_foot: (-48.0, 0.0, 32.0), front_hand: At(110.0, 222.0), back_hand: At(116.0, 240.0), elbow: None, a: 0.0, a2: 0.0 },
    Stance { name: "Raise", dx: 0.0, h: 140.0, lean: -6.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(-10.0, 330.0), back_hand: At(40.0, 332.0), elbow: None, a: 0.0, a2: 0.0 },
    Stance { name: "Meteor Slam", dx: 14.0, h: 118.0, lean: 22.0, bend: 0.0, front_foot: (56.0, 0.0, 0.0), back_foot: (-48.0, 0.0, 30.0), front_hand: At(84.0, 150.0), back_hand: At(98.0, 164.0), elbow: None, a: 0.0, a2: 0.0 },
    Stance { name: "Orbit Guard", dx: 0.0, h: 130.0, lean: 4.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(44.0, 230.0), back_hand: At(70.0, 240.0), elbow: None, a: 0.0, a2: 0.0 },
];

/// Deck of Cards: Ready, Draw Card, Wind-up, Flick Throw, Fan, Fan Throw
pub static DECK_OF_CARDS: [Stance; 6] = [
    Stance { name: "Ready", dx: 0.0, h: 136.0, lean: 2.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(56.0, 228.0), back_hand: At(60.0, 208.0), elbow: None, a: 0.0, a2: 20.0 },
    Stance { name: "Draw Card", dx: 0.0, h: 136.0, lean: 2.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(40.0, 236.0), back_hand: At(60.0, 208.0), elbow: None, a: 60.0, a2: 20.0 },
    Stance { name: "Wind-up", dx: -4.0, h: 134.0, lean: 0.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(22.0, 232.0), back_hand: At(58.0, 204.0), elbow: None, a: 150.0, a2: 20.0 },
    Stance { name: "Flick Throw", dx: 10.0, h: 130.0, lean: 8.0, bend: 0.0, front_foot: (48.0, 0.0, 0.0), back_foot: (-42.0, 0.0, 22.0), front_hand: Reach(2.0, 1.0), back_hand: At(44.0, 200.0), elbow: None, a: 0.0, a2: 20.0 },
    Stance { name: "Fan", dx: 0.0, h: 136.0, lean: 0.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(78.0, 244.0), back_hand: At(44.0, 192.0), elbow: None, a: 75.0, a2: 20.0 },
    Stance { name: "Fan Throw", dx: 12.0, h: 128.0, lean: 10.0, bend: 0.0, front_foot: (50.0, 0.0, 0.0), back_foot: (-44.0, 0.0, 25.0), front_hand: Reach(-8.0, 0.9), back_hand: At(40.0, 196.0), elbow: None, a: 0.0, a2: 20.0 },
];

/// Mage Staff: Ready, Channel, Bolt Cast, Sweep Cast, Invoke, Ground Slam
pub static MAGE_STAFF: [Stance; 6] = [
    Stance { name: "Ready", dx: 0.0, h: 138.0, lean: 0.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(60.0, 194.0), back_hand: At(24.0, 172.0), elbow: None, a: 88.0, a2: 0.0 },
    Stance { name: "Channel", dx: 0.0, h: 132.0, lean: 2.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(58.0, 204.0), back_hand: Grip(-46.0, 0.0), elbow: None, a: 80.0, a2: 0.0 },
    Stance { name: "Bolt Cast", dx: 14.0, h: 126.0, lean: 10.0, bend: 0.0, front_foot: (54.0, 0.0, 0.0), back_foot: (-46.0, 0.0, 28.0), front_hand: At(72.0, 232.0), back_hand: Grip(-52.0, 0.0), elbow: None, a: 18.0, a2: 0.0 },
    Stance { name: "Sweep Cast", dx: 10.0, h: 124.0, lean: 12.0, bend: 0.0, front_foot: (54.0, 0.0, 0.0), back_foot: (-46.0, 0.0, 28.0), front_hand: At(70.0, 190.0), back_hand: Grip(-50.0, 0.0), elbow: None, a: -12.0, a2: 0.0 },
    Stance { name: "Invoke", dx: 0.0, h: 140.0, lean: -5.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(66.0, 272.0), back_hand: At(100.0, 304.0), elbow: None, a: 80.0, a2: 0.0 },
    Stance { name: "Ground Slam", dx: 0.0, h: 118.0, lean: 14.0, bend: 0.0, front_foot: (50.0, 0.0, 0.0), back_foot: (-46.0, 0.0, 20.0), front_hand: At(88.0, 190.0), back_hand: Grip(32.0, 0.0), elbow: None, a: 90.0, a2: 0.0 },
];

/// Hand Cannon: Low Ready, Aim, Fire, Recoil, Recover, Reload
pub static HAND_CANNON: [Stance; 6] = [
    Stance { name: "Low Ready", dx: 0.0, h: 134.0, lean: 4.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(22.0, 186.0), back_hand: Grip(29.9, 6.9), elbow: None, a: -38.0, a2: 0.0 },
    Stance { name: "Aim", dx: 6.0, h: 128.0, lean: 10.0, bend: 0.0, front_foot: (46.0, 0.0, 0.0), back_foot: (-44.0, 0.0, 12.0), front_hand: At(92.0, 224.0), back_hand: Grip(29.9, 6.9), elbow: None, a: 0.0, a2: 0.0 },
    Stance { name: "Fire", dx: 5.0, h: 128.0, lean: 9.0, bend: 0.0, front_foot: (46.0, 0.0, 0.0), back_foot: (-44.0, 0.0, 12.0), front_hand: At(88.0, 226.0), back_hand: Grip(29.9, 6.9), elbow: None, a: 6.0, a2: 0.0 },
    Stance { name: "Recoil", dx: -4.0, h: 130.0, lean: -4.0, bend: 0.0, front_foot: (46.0, 0.0, 0.0), back_foot: (-44.0, 0.0, 0.0), front_hand: At(70.0, 256.0), back_hand: Grip(29.9, 6.9), elbow: None, a: 38.0, a2: 0.0 },
    Stance { name: "Recover", dx: 2.0, h: 130.0, lean: 4.0, bend: 0.0, front_foot: (46.0, 0.0, 0.0), back_foot: (-44.0, 0.0, 6.0), front_hand: At(80.0, 234.0), back_hand: Grip(29.9, 6.9), elbow: None, a: 14.0, a2: 0.0 },
    Stance { name: "Reload", dx: 0.0, h: 134.0, lean: 2.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(44.0, 204.0), back_hand: Grip(-16.1, -16.1), elbow: None, a: 65.0, a2: 0.0 },
];

/// Omni-Rifle: Low Ready, Shouldered Aim, Fire, Recoil, Kneeling Aim, Cycle Bolt
pub static OMNI_RIFLE: [Stance; 6] = [
    Stance { name: "Low Ready", dx: 0.0, h: 134.0, lean: 4.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(0.0, 196.0), back_hand: Grip(77.0, 5.5), elbow: None, a: -34.0, a2: 0.0 },
    Stance { name: "Shouldered Aim", dx: 0.0, h: 132.0, lean: 6.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(4.0, 238.0), back_hand: Grip(77.0, 5.5), elbow: None, a: 0.0, a2: 0.0 },
    Stance { name: "Fire", dx: -2.0, h: 132.0, lean: 5.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(4.0, 238.0), back_hand: Grip(77.0, 5.5), elbow: None, a: 0.0, a2: 0.0 },
    Stance { name: "Recoil", dx: -5.0, h: 132.0, lean: 1.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(0.0, 241.0), back_hand: Grip(77.0, 5.5), elbow: None, a: 5.0, a2: 0.0 },
    Stance { name: "Kneeling Aim", dx: 0.0, h: 72.0, lean: 4.0, bend: 0.0, front_foot: (74.0, 0.0, 0.0), back_foot: (-121.0, 0.0, 90.0), front_hand: At(4.0, 178.0), back_hand: Grip(77.0, 5.5), elbow: None, a: 0.0, a2: 0.0 },
    Stance { name: "Cycle Bolt", dx: 0.0, h: 134.0, lean: 4.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: Grip(28.6, -13.2), back_hand: At(70.0, 196.0), elbow: None, a: -14.0, a2: 77.0 },
];

/// Dual Pistols: Ready, Twin Aim, Fire Left, Fire Right, Hip Fire, Reload
pub static DUAL_PISTOLS: [Stance; 6] = [
    Stance { name: "Ready", dx: 0.0, h: 132.0, lean: 4.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(6.0, 214.0), back_hand: At(52.0, 224.0), elbow: None, a: 62.0, a2: 70.0 },
    Stance { name: "Twin Aim", dx: 0.0, h: 130.0, lean: 6.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(104.0, 230.0), back_hand: At(128.0, 242.0), elbow: None, a: 0.0, a2: 0.0 },
    Stance { name: "Fire Left", dx: 0.0, h: 130.0, lean: 5.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(104.0, 230.0), back_hand: At(120.0, 247.0), elbow: None, a: 0.0, a2: 14.0 },
    Stance { name: "Fire Right", dx: 0.0, h: 130.0, lean: 5.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(96.0, 236.0), back_hand: At(128.0, 242.0), elbow: None, a: 14.0, a2: 0.0 },
    Stance { name: "Hip Fire", dx: 0.0, h: 116.0, lean: 12.0, bend: 0.0, front_foot: (46.0, 0.0, 0.0), back_foot: (-46.0, 0.0, 10.0), front_hand: At(40.0, 160.0), back_hand: At(86.0, 178.0), elbow: None, a: 0.0, a2: 0.0 },
    Stance { name: "Reload", dx: 0.0, h: 134.0, lean: 2.0, bend: 0.0, front_foot: (38.0, 0.0, 0.0), back_foot: (-40.0, 0.0, 0.0), front_hand: At(-14.0, 226.0), back_hand: At(64.0, 232.0), elbow: None, a: 95.0, a2: 85.0 },
];
