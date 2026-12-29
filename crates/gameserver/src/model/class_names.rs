//! Java `enums/ClassId` names — the spelling the datapack uses wherever it
//! names a class (`<classId>WARCRYER</classId>`), against the numeric id the
//! rest of the port carries on `Player.class_id`.

/// `ClassId.valueOf(name).getId()`. The enum carries the later-chronicle
/// classes too (the skill data names them); `None` is a name it lacks.
pub fn class_id_by_name(name: &str) -> Option<i32> {
    CLASS_IDS
        .iter()
        .find(|(n, _)| *n == name)
        .map(|&(_, id)| id)
}

const CLASS_IDS: &[(&str, i32)] = &[
    ("FIGHTER", 0),
    ("WARRIOR", 1),
    ("GLADIATOR", 2),
    ("WARLORD", 3),
    ("KNIGHT", 4),
    ("PALADIN", 5),
    ("DARK_AVENGER", 6),
    ("ROGUE", 7),
    ("TREASURE_HUNTER", 8),
    ("HAWKEYE", 9),
    ("MAGE", 10),
    ("WIZARD", 11),
    ("SORCERER", 12),
    ("NECROMANCER", 13),
    ("WARLOCK", 14),
    ("CLERIC", 15),
    ("BISHOP", 16),
    ("PROPHET", 17),
    ("ELVEN_FIGHTER", 18),
    ("ELVEN_KNIGHT", 19),
    ("TEMPLE_KNIGHT", 20),
    ("SWORDSINGER", 21),
    ("ELVEN_SCOUT", 22),
    ("PLAINS_WALKER", 23),
    ("SILVER_RANGER", 24),
    ("ELVEN_MAGE", 25),
    ("ELVEN_WIZARD", 26),
    ("SPELLSINGER", 27),
    ("ELEMENTAL_SUMMONER", 28),
    ("ORACLE", 29),
    ("ELDER", 30),
    ("DARK_FIGHTER", 31),
    ("PALUS_KNIGHT", 32),
    ("SHILLIEN_KNIGHT", 33),
    ("BLADEDANCER", 34),
    ("ASSASSIN", 35),
    ("ABYSS_WALKER", 36),
    ("PHANTOM_RANGER", 37),
    ("DARK_MAGE", 38),
    ("DARK_WIZARD", 39),
    ("SPELLHOWLER", 40),
    ("PHANTOM_SUMMONER", 41),
    ("SHILLIEN_ORACLE", 42),
    ("SHILLIEN_ELDER", 43),
    ("ORC_FIGHTER", 44),
    ("ORC_RAIDER", 45),
    ("DESTROYER", 46),
    ("ORC_MONK", 47),
    ("TYRANT", 48),
    ("ORC_MAGE", 49),
    ("ORC_SHAMAN", 50),
    ("OVERLORD", 51),
    ("WARCRYER", 52),
    ("DWARVEN_FIGHTER", 53),
    ("SCAVENGER", 54),
    ("BOUNTY_HUNTER", 55),
    ("ARTISAN", 56),
    ("WARSMITH", 57),
    ("DUELIST", 88),
    ("DREADNOUGHT", 89),
    ("PHOENIX_KNIGHT", 90),
    ("HELL_KNIGHT", 91),
    ("SAGITTARIUS", 92),
    ("ADVENTURER", 93),
    ("ARCHMAGE", 94),
    ("SOULTAKER", 95),
    ("ARCANA_LORD", 96),
    ("CARDINAL", 97),
    ("HIEROPHANT", 98),
    ("EVA_TEMPLAR", 99),
    ("SWORD_MUSE", 100),
    ("WIND_RIDER", 101),
    ("MOONLIGHT_SENTINEL", 102),
    ("MYSTIC_MUSE", 103),
    ("ELEMENTAL_MASTER", 104),
    ("EVA_SAINT", 105),
    ("SHILLIEN_TEMPLAR", 106),
    ("SPECTRAL_DANCER", 107),
    ("GHOST_HUNTER", 108),
    ("GHOST_SENTINEL", 109),
    ("STORM_SCREAMER", 110),
    ("SPECTRAL_MASTER", 111),
    ("SHILLIEN_SAINT", 112),
    ("TITAN", 113),
    ("GRAND_KHAVATARI", 114),
    ("DOMINATOR", 115),
    ("DOOMCRYER", 116),
    ("FORTUNE_SEEKER", 117),
    ("MAESTRO", 118),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_resolve_to_java_ids() {
        assert_eq!(class_id_by_name("FIGHTER"), Some(0));
        assert_eq!(class_id_by_name("WARCRYER"), Some(52));
        assert_eq!(class_id_by_name("NOT_A_CLASS"), None);
    }
}
