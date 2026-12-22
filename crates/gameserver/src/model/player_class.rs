//! CT_0 `PlayerClass` — each class's id, mage flag, race and parent, the
//! hierarchy the village masters' subclass rules walk.

/// `ClassType`: what a village master teaches.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ClassType {
    Fighter,
    Mystic,
    Priest,
}

/// `(class id, is mage, race ordinal, parent class id or -1)`.
const CLASSES: &[(i32, bool, i32, i32)] = &[
    (0, false, 0, -1), // FIGHTER
    (1, false, 0, 0), // WARRIOR
    (2, false, 0, 1), // GLADIATOR
    (3, false, 0, 1), // WARLORD
    (4, false, 0, 0), // KNIGHT
    (5, false, 0, 4), // PALADIN
    (6, false, 0, 4), // DARK_AVENGER
    (7, false, 0, 0), // ROGUE
    (8, false, 0, 7), // TREASURE_HUNTER
    (9, false, 0, 7), // HAWKEYE
    (10, true, 0, -1), // MAGE
    (11, true, 0, 10), // WIZARD
    (12, true, 0, 11), // SORCERER
    (13, true, 0, 11), // NECROMANCER
    (14, true, 0, 11), // WARLOCK
    (15, true, 0, 10), // CLERIC
    (16, true, 0, 15), // BISHOP
    (17, true, 0, 15), // PROPHET
    (18, false, 1, -1), // ELVEN_FIGHTER
    (19, false, 1, 18), // ELVEN_KNIGHT
    (20, false, 1, 19), // TEMPLE_KNIGHT
    (21, false, 1, 19), // SWORDSINGER
    (22, false, 1, 18), // ELVEN_SCOUT
    (23, false, 1, 22), // PLAINS_WALKER
    (24, false, 1, 22), // SILVER_RANGER
    (25, true, 1, -1), // ELVEN_MAGE
    (26, true, 1, 25), // ELVEN_WIZARD
    (27, true, 1, 26), // SPELLSINGER
    (28, true, 1, 26), // ELEMENTAL_SUMMONER
    (29, true, 1, 25), // ORACLE
    (30, true, 1, 29), // ELDER
    (31, false, 2, -1), // DARK_FIGHTER
    (32, false, 2, 31), // PALUS_KNIGHT
    (33, false, 2, 32), // SHILLIEN_KNIGHT
    (34, false, 2, 32), // BLADEDANCER
    (35, false, 2, 31), // ASSASSIN
    (36, false, 2, 35), // ABYSS_WALKER
    (37, false, 2, 35), // PHANTOM_RANGER
    (38, true, 2, -1), // DARK_MAGE
    (39, true, 2, 38), // DARK_WIZARD
    (40, true, 2, 39), // SPELLHOWLER
    (41, true, 2, 39), // PHANTOM_SUMMONER
    (42, true, 2, 38), // SHILLIEN_ORACLE
    (43, true, 2, 42), // SHILLIEN_ELDER
    (44, false, 3, -1), // ORC_FIGHTER
    (45, false, 3, 44), // ORC_RAIDER
    (46, false, 3, 45), // DESTROYER
    (47, false, 3, 44), // ORC_MONK
    (48, false, 3, 47), // TYRANT
    (49, true, 3, -1), // ORC_MAGE
    (50, true, 3, 49), // ORC_SHAMAN
    (51, true, 3, 50), // OVERLORD
    (52, true, 3, 50), // WARCRYER
    (53, false, 4, -1), // DWARVEN_FIGHTER
    (54, false, 4, 53), // SCAVENGER
    (55, false, 4, 54), // BOUNTY_HUNTER
    (56, false, 4, 53), // ARTISAN
    (57, false, 4, 56), // WARSMITH
    (88, false, 0, 2), // DUELIST
    (89, false, 0, 3), // DREADNOUGHT
    (90, false, 0, 5), // PHOENIX_KNIGHT
    (91, false, 0, 6), // HELL_KNIGHT
    (92, false, 0, 9), // SAGITTARIUS
    (93, false, 0, 8), // ADVENTURER
    (94, true, 0, 12), // ARCHMAGE
    (95, true, 0, 13), // SOULTAKER
    (96, true, 0, 14), // ARCANA_LORD
    (97, true, 0, 16), // CARDINAL
    (98, true, 0, 17), // HIEROPHANT
    (99, false, 1, 20), // EVA_TEMPLAR
    (100, false, 1, 21), // SWORD_MUSE
    (101, false, 1, 23), // WIND_RIDER
    (102, false, 1, 24), // MOONLIGHT_SENTINEL
    (103, true, 1, 27), // MYSTIC_MUSE
    (104, true, 1, 28), // ELEMENTAL_MASTER
    (105, true, 1, 30), // EVA_SAINT
    (106, false, 2, 33), // SHILLIEN_TEMPLAR
    (107, false, 2, 34), // SPECTRAL_DANCER
    (108, false, 2, 36), // GHOST_HUNTER
    (109, false, 2, 37), // GHOST_SENTINEL
    (110, true, 2, 40), // STORM_SCREAMER
    (111, true, 2, 41), // SPECTRAL_MASTER
    (112, true, 2, 43), // SHILLIEN_SAINT
    (113, false, 3, 46), // TITAN
    (114, false, 3, 48), // GRAND_KHAVATARI
    (115, true, 3, 51), // DOMINATOR
    (116, true, 3, 52), // DOOMCRYER
    (117, false, 4, 55), // FORTUNE_SEEKER
    (118, false, 4, 57), // MAESTRO
];

/// `PlayerClass._priestSet`.
const PRIESTS: [i32; 11] = [15, 16, 17, 29, 30, 42, 43, 97, 98, 105, 112];

fn row(class_id: i32) -> Option<&'static (i32, bool, i32, i32)> {
    CLASSES.iter().find(|r| r.0 == class_id)
}

/// Whether `class_id` is a CT_0 player class.
pub fn exists(class_id: i32) -> bool {
    row(class_id).is_some()
}

/// `getRace().ordinal()`.
pub fn race(class_id: i32) -> Option<i32> {
    row(class_id).map(|r| r.2)
}

/// `getParent().getId()`; `None` for a root class.
pub fn parent(class_id: i32) -> Option<i32> {
    row(class_id).map(|r| r.3).filter(|&p| p >= 0)
}

/// `level()`: 0 for a root class, 3 for a third-class.
pub fn level(class_id: i32) -> i32 {
    let mut level = 0;
    let mut id = class_id;
    while let Some(p) = parent(id) {
        level += 1;
        id = p;
    }
    level
}

/// `equalsOrChildOf(other)`.
pub fn equals_or_child_of(class_id: i32, other: i32) -> bool {
    let mut id = Some(class_id);
    while let Some(c) = id {
        if c == other {
            return true;
        }
        id = parent(c);
    }
    false
}

/// `isOfType(type)`.
pub fn is_of_type(class_id: i32, class_type: ClassType) -> bool {
    let Some(&(_, is_mage, _, _)) = row(class_id) else {
        return false;
    };
    let priest = PRIESTS.contains(&class_id);
    match class_type {
        ClassType::Fighter => !is_mage,
        ClassType::Priest => is_mage && priest,
        ClassType::Mystic => is_mage && !priest,
    }
}

/// `isMage()`.
pub fn is_mage(class_id: i32) -> bool {
    row(class_id).is_some_and(|r| r.1)
}

/// The `PlayerClass` constant's name (`toString()`), e.g. `FIGHTER`; empty
/// for an id that is no class.
pub fn enum_name(class_id: i32) -> &'static str {
    match class_id {
        0 => "FIGHTER",
        1 => "WARRIOR",
        2 => "GLADIATOR",
        3 => "WARLORD",
        4 => "KNIGHT",
        5 => "PALADIN",
        6 => "DARK_AVENGER",
        7 => "ROGUE",
        8 => "TREASURE_HUNTER",
        9 => "HAWKEYE",
        10 => "MAGE",
        11 => "WIZARD",
        12 => "SORCERER",
        13 => "NECROMANCER",
        14 => "WARLOCK",
        15 => "CLERIC",
        16 => "BISHOP",
        17 => "PROPHET",
        18 => "ELVEN_FIGHTER",
        19 => "ELVEN_KNIGHT",
        20 => "TEMPLE_KNIGHT",
        21 => "SWORDSINGER",
        22 => "ELVEN_SCOUT",
        23 => "PLAINS_WALKER",
        24 => "SILVER_RANGER",
        25 => "ELVEN_MAGE",
        26 => "ELVEN_WIZARD",
        27 => "SPELLSINGER",
        28 => "ELEMENTAL_SUMMONER",
        29 => "ORACLE",
        30 => "ELDER",
        31 => "DARK_FIGHTER",
        32 => "PALUS_KNIGHT",
        33 => "SHILLIEN_KNIGHT",
        34 => "BLADEDANCER",
        35 => "ASSASSIN",
        36 => "ABYSS_WALKER",
        37 => "PHANTOM_RANGER",
        38 => "DARK_MAGE",
        39 => "DARK_WIZARD",
        40 => "SPELLHOWLER",
        41 => "PHANTOM_SUMMONER",
        42 => "SHILLIEN_ORACLE",
        43 => "SHILLIEN_ELDER",
        44 => "ORC_FIGHTER",
        45 => "ORC_RAIDER",
        46 => "DESTROYER",
        47 => "ORC_MONK",
        48 => "TYRANT",
        49 => "ORC_MAGE",
        50 => "ORC_SHAMAN",
        51 => "OVERLORD",
        52 => "WARCRYER",
        53 => "DWARVEN_FIGHTER",
        54 => "SCAVENGER",
        55 => "BOUNTY_HUNTER",
        56 => "ARTISAN",
        57 => "WARSMITH",
        88 => "DUELIST",
        89 => "DREADNOUGHT",
        90 => "PHOENIX_KNIGHT",
        91 => "HELL_KNIGHT",
        92 => "SAGITTARIUS",
        93 => "ADVENTURER",
        94 => "ARCHMAGE",
        95 => "SOULTAKER",
        96 => "ARCANA_LORD",
        97 => "CARDINAL",
        98 => "HIEROPHANT",
        99 => "EVA_TEMPLAR",
        100 => "SWORD_MUSE",
        101 => "WIND_RIDER",
        102 => "MOONLIGHT_SENTINEL",
        103 => "MYSTIC_MUSE",
        104 => "ELEMENTAL_MASTER",
        105 => "EVA_SAINT",
        106 => "SHILLIEN_TEMPLAR",
        107 => "SPECTRAL_DANCER",
        108 => "GHOST_HUNTER",
        109 => "GHOST_SENTINEL",
        110 => "STORM_SCREAMER",
        111 => "SPECTRAL_MASTER",
        112 => "SHILLIEN_SAINT",
        113 => "TITAN",
        114 => "GRAND_KHAVATARI",
        115 => "DOMINATOR",
        116 => "DOOMCRYER",
        117 => "FORTUNE_SEEKER",
        118 => "MAESTRO",
        _ => "",
    }
}

/// Every CT_0 class id, in enum order.
pub fn all() -> impl Iterator<Item = i32> {
    CLASSES.iter().map(|r| r.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hierarchy() {
        assert_eq!(level(0), 0);
        assert_eq!(level(2), 2);
        assert_eq!(level(88), 3);
        assert!(equals_or_child_of(88, 0));
        assert!(!equals_or_child_of(0, 88));
        assert!(is_of_type(16, ClassType::Priest));
        assert!(is_of_type(12, ClassType::Mystic));
        assert!(is_of_type(2, ClassType::Fighter));
        assert_eq!(race(57), Some(4));
    }
}
