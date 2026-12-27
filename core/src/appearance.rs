//! Character appearance: indices into option lists. The renderer turns these
//! into shapes; this module only holds the data and the option names.

use crate::classes::ClassId;
use crate::jobs::Job;

pub const HAIR_STYLES: &[&str] = &[
    "Windswept Spikes",
    "Short Bob",
    "High Ponytail",
    "Long & Flowing",
    "Side Swoop",
    "Twin Buns",
    "Shaggy Layers",
    "Braided Crown",
    "Long Locs",
    "Short Curls",
    // 0.18.0 (new options always go on the end, so saved characters keep theirs)
    "Layered Side-Sweep",
];

/// Body types (affect shoulders, hips and the underwear base layer).
pub const BODIES: &[&str] = &["Masculine", "Feminine"];

pub const HAIR_COLORS: &[(&str, [u8; 3])] = &[
    ("Coal", [38, 34, 40]),
    ("Chestnut", [110, 62, 34]),
    ("Honey", [214, 160, 72]),
    ("Ember", [196, 70, 44]),
    ("Frost", [222, 230, 240]),
    ("Sky", [92, 160, 230]),
    ("Moss", [86, 150, 84]),
    ("Plum", [140, 78, 168]),
    ("Ash Pink", [222, 178, 190]),
    ("Espresso", [64, 42, 34]),
    // 0.18.0
    ("Sakura", [226, 132, 200]),
];

pub const FACES: &[&str] = &["Calm", "Determined", "Cheerful", "Sleepy", "Fierce", "Sly Wink"];

/// Index 0 = none (the character's underwear shows).
pub const TOPS: &[&str] = &[
    "None",
    "Traveller's Tunic",
    "Leather Vest",
    "Cosy Hoodie",
    "Apprentice Robe",
    "Iron Breastplate",
    "Scarf Jacket",
    "Sport Crop Top",
    "Adventurer's Garb",
    // 0.18.0
    "Training Tee",
    "Fighter's Harness",
    // 0.20.0: one whole outfit per class (src/outfits.rs draws them), worn
    // automatically and never offered in the creator
    "Vanguard's Plate",
    "Duskblade's Leathers",
    "Stormfist's Vest",
    "Windrunner's Greens",
    "Aethermancer's Robe",
    "Gunslinger's Duster",
    "Berserker's Pelts",
    "Paladin's Holy Plate",
    "Surge Monk's Robe",
    "Warlord's Lamellar",
    "Umbral Shinobi Garb",
    "Soul Reaper's Shroud",
    "Witch Hunter's Greatcoat",
    "Beast Master's Furs",
    "Oracle's Vestments",
    "Gambler's Tailcoat",
    "Engineer's Overalls",
    "Sniper's Field Gear",
];

/// Where the class outfits start in `TOPS`.
pub const CLASS_TOPS_FROM: u8 = 11;

/// Who each class outfit belongs to, in the order they have in `TOPS`, and
/// the dyes it comes in: (main cloth, second cloth), as positions in `DYES`.
pub const CLASS_OUTFITS: [(ClassId, Option<Job>, u8, u8); 18] = [
    (ClassId::Vanguard, None, 1, 4),
    (ClassId::Duskblade, None, 6, 2),
    (ClassId::Stormfist, None, 1, 10),
    (ClassId::Windrunner, None, 0, 5),
    (ClassId::Aethermancer, None, 6, 7),
    (ClassId::Gunslinger, None, 2, 4),
    (ClassId::Vanguard, Some(Job::Berserker), 2, 8),
    (ClassId::Vanguard, Some(Job::Paladin), 1, 5),
    (ClassId::Stormfist, Some(Job::SurgeMonk), 3, 2),
    (ClassId::Stormfist, Some(Job::Warlord), 2, 8),
    (ClassId::Duskblade, Some(Job::UmbralNinja), 8, 2),
    (ClassId::Duskblade, Some(Job::SoulReaper), 8, 6),
    (ClassId::Windrunner, Some(Job::WitchHunter), 8, 2),
    (ClassId::Windrunner, Some(Job::BeastMaster), 0, 9),
    (ClassId::Aethermancer, Some(Job::Oracle), 6, 10),
    (ClassId::Aethermancer, Some(Job::Gambler), 6, 8),
    (ClassId::Gunslinger, Some(Job::Engineer), 7, 3),
    (ClassId::Gunslinger, Some(Job::Sniper), 0, 4),
];

/// Whose outfit is number `i`?
pub fn class_of_outfit(i: usize) -> Option<(ClassId, Option<Job>)> {
    CLASS_OUTFITS.get(i).map(|o| (o.0, o.1))
}

/// The `top` that is this class's outfit (Novices have none of their own).
pub fn outfit_index(class: ClassId, job: Option<Job>) -> Option<u8> {
    CLASS_OUTFITS.iter().position(|o| (o.0, o.1) == (class, job)).map(|i| CLASS_TOPS_FROM + i as u8)
}

/// Index 0 = none (underwear).
pub const BOTTOMS: &[&str] = &[
    "None",
    "Trail Trousers",
    "Ranger Shorts",
    "Pleated Skirt",
    "Cargo Pants",
    "Wide Hakama",
    "Fitted Leggings",
    "Baggy Shorts",
    // 0.18.0
    "Training Shorts",
];

pub const SHOES: &[&str] = &[
    "Leather Boots",
    "Sneakers",
    "Sandals",
    "Steel Greaves",
    "Soft Slippers",
    "Tall Riding Boots",
    "High-top Sneakers",
    // 0.18.0
    "Barefoot",
];

pub const SKIN_TONES: &[(&str, [u8; 3])] = &[
    ("Porcelain", [255, 228, 212]),
    ("Peach", [250, 210, 180]),
    ("Sand", [234, 192, 150]),
    ("Honey", [214, 162, 116]),
    ("Caramel", [180, 124, 84]),
    ("Umber", [140, 92, 62]),
    ("Cocoa", [106, 68, 46]),
    ("Ebony", [72, 46, 34]),
    // 0.18.0
    ("Warm Tan", [206, 146, 100]),
];

/// Headwear (from helmets or cosmetics). Index 0 = none.
pub const HATS: &[&str] = &[
    "None",
    "Bandana",
    "Leather Cap",
    "Pointed Hat",
    "Iron Sallet",
    "Feathered Hat",
    "Hood",
    "Circlet",
    // exclusive cosmetics
    "Cat Ears",
    "Flower Crown",
    "Starry Halo",
    "Crown of Gales",
];

/// Worn on the back (from back gear or cosmetics). Index 0 = none.
pub const BACKS: &[&str] = &[
    "None",
    "Short Cloak",
    "Long Cape",
    "Feather Wings",
    "Travel Pack",
    // exclusive cosmetics
    "Angel Wings",
    "Bat Wings",
    "Star Mantle",
];

/// How many dyes there were before 0.18.0. Colours worked out from a dye
/// index (the scarf on the Scarf Jacket) keep using this, so appending dyes
/// never changes what an existing character looks like.
pub const ORIGINAL_DYES: usize = 10;

/// Dye colours available for the top and bottom.
pub const DYES: &[(&str, [u8; 3])] = &[
    ("Forest", [70, 128, 86]),
    ("Navy", [56, 78, 140]),
    ("Crimson", [168, 56, 64]),
    ("Saffron", [222, 168, 64]),
    ("Slate", [96, 104, 118]),
    ("Ivory", [232, 226, 210]),
    ("Violet", [118, 82, 160]),
    ("Teal", [52, 146, 150]),
    ("Charcoal", [40, 38, 44]),
    ("Ash Grey", [140, 140, 146]),
    // 0.18.0
    ("Snow", [246, 244, 240]),
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Appearance {
    /// 0 = masculine (boxers), 1 = feminine (underwear + bra).
    pub body: u8,
    pub hair: u8,
    pub hair_color: u8,
    pub face: u8,
    pub top: u8,
    pub top_dye: u8,
    pub bottom: u8,
    pub bottom_dye: u8,
    pub shoes: u8,
    pub skin: u8,
    /// Gear and cosmetics only (not chosen in the creator): 0 = none.
    pub hat: u8,
    pub back: u8,
}

/// One editable slot in the character creator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Body,
    Hair,
    HairColor,
    Face,
    Top,
    TopDye,
    Bottom,
    BottomDye,
    Shoes,
    Skin,
}

pub const SLOTS: &[Slot] = &[
    Slot::Body,
    Slot::Hair,
    Slot::HairColor,
    Slot::Face,
    Slot::Top,
    Slot::TopDye,
    Slot::Bottom,
    Slot::BottomDye,
    Slot::Shoes,
    Slot::Skin,
];

impl Slot {
    pub fn label(self) -> &'static str {
        match self {
            Slot::Body => "Body Type",
            Slot::Hair => "Hairstyle",
            Slot::HairColor => "Hair Colour",
            Slot::Face => "Face",
            Slot::Top => "Top",
            Slot::TopDye => "Top Dye",
            Slot::Bottom => "Bottom",
            Slot::BottomDye => "Bottom Dye",
            Slot::Shoes => "Shoes",
            Slot::Skin => "Skin Tone",
        }
    }
    pub fn count(self) -> usize {
        match self {
            Slot::Body => BODIES.len(),
            Slot::Hair => HAIR_STYLES.len(),
            Slot::HairColor => HAIR_COLORS.len(),
            Slot::Face => FACES.len(),
            Slot::Top => TOPS.len(),
            Slot::TopDye | Slot::BottomDye => DYES.len(),
            Slot::Bottom => BOTTOMS.len(),
            Slot::Shoes => SHOES.len(),
            Slot::Skin => SKIN_TONES.len(),
        }
    }
    /// How many of them the creator offers.
    pub fn choices(self) -> usize {
        match self {
            Slot::Top => CLASS_TOPS_FROM as usize,
            _ => self.count(),
        }
    }
    pub fn option_name(self, i: usize) -> &'static str {
        match self {
            Slot::Body => BODIES[i],
            Slot::Hair => HAIR_STYLES[i],
            Slot::HairColor => HAIR_COLORS[i].0,
            Slot::Face => FACES[i],
            Slot::Top => TOPS[i],
            Slot::TopDye | Slot::BottomDye => DYES[i].0,
            Slot::Bottom => BOTTOMS[i],
            Slot::Shoes => SHOES[i],
            Slot::Skin => SKIN_TONES[i].0,
        }
    }
}

impl Appearance {
    pub fn get(&self, s: Slot) -> u8 {
        match s {
            Slot::Body => self.body,
            Slot::Hair => self.hair,
            Slot::HairColor => self.hair_color,
            Slot::Face => self.face,
            Slot::Top => self.top,
            Slot::TopDye => self.top_dye,
            Slot::Bottom => self.bottom,
            Slot::BottomDye => self.bottom_dye,
            Slot::Shoes => self.shoes,
            Slot::Skin => self.skin,
        }
    }
    pub fn set(&mut self, s: Slot, v: u8) {
        let v = (v as usize % s.count()) as u8;
        match s {
            Slot::Body => self.body = v,
            Slot::Hair => self.hair = v,
            Slot::HairColor => self.hair_color = v,
            Slot::Face => self.face = v,
            Slot::Top => self.top = v,
            Slot::TopDye => self.top_dye = v,
            Slot::Bottom => self.bottom = v,
            Slot::BottomDye => self.bottom_dye = v,
            Slot::Shoes => self.shoes = v,
            Slot::Skin => self.skin = v,
        }
    }
    pub fn cycle(&mut self, s: Slot, delta: i32) {
        let n = s.choices() as i32;
        let v = (self.get(s) as i32 + delta).rem_euclid(n);
        self.set(s, v as u8);
    }
    /// Clamp every index into range (protects against hand-edited save files).
    pub fn sanitized(mut self) -> Self {
        for &s in SLOTS {
            let v = self.get(s);
            self.set(s, v);
        }
        if self.hat as usize >= HATS.len() {
            self.hat = 0;
        }
        if self.back as usize >= BACKS.len() {
            self.back = 0;
        }
        self
    }
    /// Random look. Body type is kept; clothes are always worn (never "None").
    pub fn randomize(&mut self, rng: &mut crate::math::Rng) {
        for &s in SLOTS {
            if s == Slot::Body {
                continue;
            }
            let v = (rng.next_u32() as usize % s.choices()) as u8;
            self.set(s, v);
        }
        if self.top == 0 {
            self.top = 1 + (rng.next_u32() % (CLASS_TOPS_FROM as u32 - 1)) as u8;
        }
        if self.bottom == 0 {
            self.bottom = 1 + (rng.next_u32() % (BOTTOMS.len() as u32 - 1)) as u8;
        }
    }

    pub fn feminine(&self) -> bool {
        self.body == 1
    }

    /// Encode as comma-separated indices (10 numbers, plus hat and back
    /// when either is worn).
    pub fn encode(&self) -> String {
        let mut s = format!(
            "{},{},{},{},{},{},{},{},{},{}",
            self.body, self.hair, self.hair_color, self.face, self.top, self.top_dye, self.bottom, self.bottom_dye, self.shoes, self.skin
        );
        if self.hat != 0 || self.back != 0 {
            s.push_str(&format!(",{},{}", self.hat, self.back));
        }
        s
    }

    /// Decode either format: 10 numbers (v2) or the original 9 numbers (v1,
    /// before body types and the "None" clothing option were added).
    pub fn decode(s: &str) -> Option<Appearance> {
        let n: Vec<u8> = s.split(',').map(|x| x.trim().parse().unwrap_or(0)).collect();
        let a = match n.len() {
            10 | 12 => Appearance {
                body: n[0],
                hair: n[1],
                hair_color: n[2],
                face: n[3],
                top: n[4],
                top_dye: n[5],
                bottom: n[6],
                bottom_dye: n[7],
                shoes: n[8],
                skin: n[9],
                hat: n.get(10).copied().unwrap_or(0),
                back: n.get(11).copied().unwrap_or(0),
            },
            9 => Appearance {
                body: 0,
                hair: n[0],
                hair_color: n[1],
                face: n[2],
                top: n[3].saturating_add(1), // "None" was inserted at index 0
                top_dye: n[4],
                bottom: n[5].saturating_add(1),
                bottom_dye: n[6],
                shoes: n[7],
                skin: n[8],
                hat: 0,
                back: 0,
            },
            _ => return None,
        };
        Some(a.sanitized())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn old_saves_keep_their_outfit() {
        // v1 "Leather Vest" (old index 1) + "Ranger Shorts" (old index 1)
        let a = Appearance::decode("3,4,0,1,2,1,4,4,2").unwrap();
        assert_eq!(TOPS[a.top as usize], "Leather Vest");
        assert_eq!(BOTTOMS[a.bottom as usize], "Ranger Shorts");
        assert_eq!(a.body, 0);
        let b = Appearance::decode(&a.encode()).unwrap();
        assert_eq!(a, b);
    }
    #[test]
    fn randomize_always_dresses() {
        let mut r = crate::math::Rng::new(5);
        for _ in 0..200 {
            let mut a = Appearance { body: 1, ..Default::default() };
            a.randomize(&mut r);
            assert!(a.top != 0 && a.bottom != 0 && a.body == 1);
            assert!(a.top < CLASS_TOPS_FROM, "class outfits are earned, not picked");
        }
    }

    /// Every class and advanced class has exactly one outfit.
    #[test]
    fn every_class_has_an_outfit() {
        assert_eq!(CLASS_TOPS_FROM as usize + CLASS_OUTFITS.len(), TOPS.len());
        for &c in crate::classes::ALL_CLASSES {
            assert_eq!(outfit_index(c, None).is_some(), c != ClassId::Novice, "{:?}", c);
        }
        for &j in crate::jobs::ALL_JOBS {
            assert!(outfit_index(j.info().base, Some(j)).is_some(), "{:?}", j);
        }
        let mut seen = std::collections::HashSet::new();
        for o in CLASS_OUTFITS {
            assert!(seen.insert((o.0, o.1)) && (o.2 as usize) < DYES.len() && (o.3 as usize) < DYES.len());
        }
    }
}
