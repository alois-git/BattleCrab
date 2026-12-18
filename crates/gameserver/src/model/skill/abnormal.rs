//! Java `AbnormalVisualEffect` and `AbnormalType` — the client-side *look* and
//! the stacking key of an abnormal, as lookup tables generated from the Java
//! enums. The mechanics live in [`super::effect_flag`] and the effect handlers.

/// Java `AbnormalVisualEffect` — the client-side *look* of an abnormal (the
/// stun swirl, the poison tint, the silence mark). Purely cosmetic: the
/// mechanics live in [`super::effect_flag`] and the effect handlers, while this is
/// what the client renders over the character.
///
/// CT_0's enum in Java order, `(name, mask, kind)`: Interlude sends the looks as
/// bitmasks, not ids — `kind` 0 is the normal mask every `*Info` packet carries,
/// 1 the "special" mask and 2 the event mask. A buff stores the **index** into
/// this table (see [`abnormal_visual_index`]); [`AveMasks::of`] folds a set of
/// indices back into the three masks. `VP_KEEP` shares `VP_UP`'s bit in Java.
pub const ABNORMAL_VISUAL_EFFECTS: &[(&str, u32, u8)] = &[
    ("NONE", 0x00000000, 0),
    ("DOT_BLEEDING", 0x00000001, 0),
    ("DOT_POISON", 0x00000002, 0),
    ("DOT_FIRE", 0x00000004, 0),
    ("DOT_WATER", 0x00000008, 0),
    ("DOT_WIND", 0x00000010, 0),
    ("DOT_SOIL", 0x00000020, 0),
    ("STUN", 0x00000040, 0),
    ("SLEEP", 0x00000080, 0),
    ("SILENCE", 0x00000100, 0),
    ("ROOT", 0x00000200, 0),
    ("PARALYZE", 0x00000400, 0),
    ("FLESH_STONE", 0x00000800, 0),
    ("DOT_MP", 0x00001000, 0),
    ("BIG_HEAD", 0x00002000, 0),
    ("DOT_FIRE_AREA", 0x00004000, 0),
    ("CHANGE_TEXTURE", 0x00008000, 0),
    ("BIG_BODY", 0x00010000, 0),
    ("FLOATING_ROOT", 0x00020000, 0),
    ("DANCE_STUN", 0x00040000, 0),
    ("GHOST_STUN", 0x00080000, 0),
    ("STEALTH", 0x00100000, 0),
    ("SEIZURE1", 0x00200000, 0),
    ("SEIZURE2", 0x00400000, 0),
    ("MAGIC_SQUARE", 0x00800000, 0),
    ("FREEZING", 0x01000000, 0),
    ("SHAKE", 0x02000000, 0),
    ("BLIND", 0x04000000, 0),
    ("ULTIMATE_DEFENCE", 0x08000000, 0),
    ("VP_UP", 0x10000000, 0),
    ("REAL_TARGET", 0x20000000, 0),
    ("DEATH_MARK", 0x40000000, 0),
    ("TURN_FLEE", 0x80000000, 0),
    ("VP_KEEP", 0x10000000, 0),
    ("INVINCIBILITY", 0x00000001, 1),
    ("AIR_BATTLE_SLOW", 0x00000002, 1),
    ("AIR_BATTLE_ROOT", 0x00000004, 1),
    ("CHANGE_WP", 0x00000008, 1),
    ("CHANGE_HAIR_G", 0x00000010, 1),
    ("CHANGE_HAIR_P", 0x00000020, 1),
    ("CHANGE_HAIR_B", 0x00000040, 1),
    ("STIGMA_OF_SILEN", 0x00000100, 1),
    ("SPEED_DOWN", 0x00000200, 1),
    ("FROZEN_PILLAR", 0x00000400, 1),
    ("CHANGE_VES_S", 0x00000800, 1),
    ("CHANGE_VES_C", 0x00001000, 1),
    ("CHANGE_VES_D", 0x00002000, 1),
    ("TIME_BOMB", 0x00004000, 1),
    ("MP_SHIELD", 0x00008000, 1),
    ("NAVIT_ADVENT", 0x00080000, 1),
    ("BR_NONE", 0x00000000, 2),
    ("BR_AFRO_NORMAL", 0x00000001, 2),
    ("BR_AFRO_PINK", 0x00000002, 2),
    ("BR_AFRO_GOLD", 0x00000004, 2),
    ("BR_POWER_OF_EVA", 0x00000008, 2),
    ("BR_HEADPHONE", 0x00000010, 2),
    ("BR_VESPER1", 0x00000020, 2),
    ("BR_VESPER2", 0x00000040, 2),
    ("BR_VESPER3", 0x00000080, 2),
    ("BR_SOUL_AVATAR", 0x00000100, 2),
];

/// Name → index into [`ABNORMAL_VISUAL_EFFECTS`], or `None` for a name the
/// enum doesn't have — which is simply not shown, matching Java's `valueOf`
/// failure being skipped. `NONE` maps to `None` too: it sets no bit.
pub fn abnormal_visual_index(name: &str) -> Option<i16> {
    ABNORMAL_VISUAL_EFFECTS
        .iter()
        .position(|(n, _, _)| *n == name)
        .filter(|&i| ABNORMAL_VISUAL_EFFECTS[i].1 != 0)
        .map(|i| i as i16)
}

/// `AbnormalVisualEffect.STEALTH` — GM invisibility's translucent glow, OR-ed in
/// by Java whenever `isInvisible()`.
pub const STEALTH_MASK: u32 = 0x0010_0000;

/// Java `Creature`'s three accumulators: `_abnormalVisualEffects`,
/// `_abnormalVisualEffectsSpecial` and `_abnormalVisualEffectsEvent`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AveMasks {
    pub normal: u32,
    pub special: u32,
    pub event: u32,
}

impl AveMasks {
    /// OR every listed effect into its mask (`startAbnormalVisualEffect`).
    pub fn of(indices: &[i16]) -> Self {
        let mut m = Self::default();
        for &i in indices {
            if let Some(&(_, mask, kind)) = ABNORMAL_VISUAL_EFFECTS.get(i as usize) {
                match kind {
                    1 => m.special |= mask,
                    2 => m.event |= mask,
                    _ => m.normal |= mask,
                }
            }
        }
        m
    }
}

/// `AbnormalType.getClientId()` — the id the client groups a buff icon by, as
/// written into `AbnormalStatusUpdate` and `ExAbnormalStatusUpdateFromTarget`.
///
/// Generated from Java's `AbnormalType` enum: it declares 535 constants,
/// of which **309** carry a real id and the rest are `-1` (`NONE`). Only the
/// 309 are listed; everything else — unknown names included — falls through
/// to `-1`, which is exactly Java's default for an unmapped type.
///
/// This used to map **two** names, so all but two buffs told the client `NONE`.
/// Kept in sync by `abnormal_type_client_ids_match_java`.
pub fn abnormal_type_client_id(name: &str) -> i32 {
    match name {
        "AB_HAWK_EYE" => 0,
        "ALL_ATTACK_DOWN" => 1,
        "ALL_ATTACK_UP" => 2,
        "ALL_SPEED_DOWN" => 3,
        "ALL_SPEED_UP" => 4,
        "ANTARAS_DEBUFF" => 5,
        "ARMOR_EARTH" => 6,
        "ARMOR_FIRE" => 7,
        "ARMOR_HOLY" => 8,
        "ARMOR_UNHOLY" => 9,
        "ARMOR_WATER" => 10,
        "ARMOR_WIND" => 11,
        "ATTACK_SPEED_UP_BOW" => 12,
        "ATTACK_TIME_DOWN" => 13,
        "ATTACK_TIME_UP" => 14,
        "AVOID_DOWN" => 15,
        "AVOID_UP" => 16,
        "AVOID_UP_SPECIAL" => 17,
        "BERSERKER" => 18,
        "BIG_BODY" => 19,
        "BIG_HEAD" => 20,
        "BLEEDING" => 21,
        "BOW_RANGE_UP" => 22,
        "BUFF_QUEEN_OF_CAT" => 23,
        "BUFF_UNICORN_SERAPHIM" => 24,
        "CANCEL_PROB_DOWN" => 25,
        "CASTING_TIME_DOWN" => 26,
        "CASTING_TIME_UP" => 27,
        "CHEAP_MAGIC" => 28,
        "CRITICAL_DMG_DOWN" => 29,
        "CRITICAL_DMG_UP" => 30,
        "CRITICAL_PROB_DOWN" => 31,
        "CRITICAL_PROB_UP" => 32,
        "DANCE_OF_AQUA_GUARD" => 33,
        "DANCE_OF_CONCENTRATION" => 34,
        "DANCE_OF_EARTH_GUARD" => 35,
        "DANCE_OF_FIRE" => 36,
        "DANCE_OF_FURY" => 37,
        "DANCE_OF_INSPIRATION" => 38,
        "DANCE_OF_LIGHT" => 39,
        "DANCE_OF_MYSTIC" => 40,
        "DANCE_OF_PROTECTION" => 41,
        "DANCE_OF_SHADOW" => 42,
        "DANCE_OF_SIREN" => 43,
        "DANCE_OF_VAMPIRE" => 44,
        "DANCE_OF_WARRIOR" => 45,
        "DEBUFF_NIGHTSHADE" => 46,
        "DEBUFF_SHIELD" => 47,
        "DECREASE_WEIGHT_PENALTY" => 48,
        "DERANGEMENT" => 49,
        "DETECT_WEAKNESS" => 50,
        "DMG_SHIELD" => 51,
        "DOT_ATTR" => 52,
        "DOT_MP" => 53,
        "DRAGON_BREATH" => 54,
        "DUELIST_SPIRIT" => 55,
        "FATAL_POISON" => 56,
        "FISHING_MASTERY_DOWN" => 57,
        "FLY_AWAY" => 58,
        "FOCUS_DAGGER" => 59,
        "HEAL_EFFECT_DOWN" => 60,
        "HEAL_EFFECT_UP" => 61,
        "HERO_BUFF" => 62,
        "HERO_DEBUFF" => 63,
        "HIT_DOWN" => 64,
        "HIT_UP" => 65,
        "HOLY_ATTACK" => 66,
        "HP_RECOVER" => 67,
        "HP_REGEN_DOWN" => 68,
        "HP_REGEN_UP" => 69,
        "LIFE_FORCE_ORC" => 70,
        "LIFE_FORCE_OTHERS" => 71,
        "MAGIC_CRITICAL_UP" => 72,
        "MAJESTY" => 73,
        "MAX_BREATH_UP" => 74,
        "MAX_HP_DOWN" => 75,
        "MAX_HP_UP" => 76,
        "MAX_MP_UP" => 77,
        "MA_DOWN" => 78,
        "MA_UP" => 79,
        "MA_UP_HERB" => 80,
        "MD_DOWN" => 81,
        "MD_UP" => 82,
        "MD_UP_ATTR" => 83,
        "MIGHT_MORTAL" => 84,
        "MP_COST_DOWN" => 85,
        "MP_COST_UP" => 86,
        "MP_RECOVER" => 87,
        "MP_REGEN_UP" => 88,
        "MULTI_BUFF" => 89,
        "MULTI_DEBUFF" => 90,
        "PARALYZE" => 91,
        "PA_DOWN" => 92,
        "PA_PD_UP" => 93,
        "PA_UP" => 94,
        "PA_UP_HERB" => 95,
        "PA_UP_SPECIAL" => 96,
        "PD_DOWN" => 97,
        "PD_UP" => 98,
        "PD_UP_BOW" => 99,
        "PD_UP_SPECIAL" => 100,
        "PINCH" => 101,
        "POISON" => 102,
        "POLEARM_ATTACK" => 103,
        "POSSESSION" => 104,
        "PRESERVE_ABNORMAL" => 105,
        "PUBLIC_SLOT" => 106,
        "RAGE_MIGHT" => 107,
        "REDUCE_DROP_PENALTY" => 108,
        "REFLECT_ABNORMAL" => 109,
        "RESIST_BLEEDING" => 110,
        "RESIST_DEBUFF_DISPEL" => 111,
        "RESIST_DERANGEMENT" => 112,
        "RESIST_HOLY_UNHOLY" => 113,
        "RESIST_POISON" => 114,
        "RESIST_SHOCK" => 115,
        "RESIST_SPIRITLESS" => 116,
        "REUSE_DELAY_DOWN" => 117,
        "REUSE_DELAY_UP" => 118,
        "ROOT_PHYSICALLY" => 119,
        "ROOT_MAGICALLY" => 120,
        "SHIELD_DEFENCE_UP" => 121,
        "SHIELD_PROB_UP" => 122,
        "SILENCE" => 123,
        "SILENCE_ALL" => 124,
        "SILENCE_PHYSICAL" => 125,
        "SLEEP" => 126,
        "SNIPE" => 127,
        "SONG_OF_CHAMPION" => 128,
        "SONG_OF_EARTH" => 129,
        "SONG_OF_FLAME_GUARD" => 130,
        "SONG_OF_HUNTER" => 131,
        "SONG_OF_INVOCATION" => 132,
        "SONG_OF_LIFE" => 133,
        "SONG_OF_MEDITATION" => 134,
        "SONG_OF_RENEWAL" => 135,
        "SONG_OF_STORM_GUARD" => 136,
        "SONG_OF_VENGEANCE" => 137,
        "SONG_OF_VITALITY" => 138,
        "SONG_OF_WARDING" => 139,
        "SONG_OF_WATER" => 140,
        "SONG_OF_WIND" => 141,
        "SPA_DISEASE_A" => 142,
        "SPA_DISEASE_B" => 143,
        "SPA_DISEASE_C" => 144,
        "SPA_DISEASE_D" => 145,
        "SPEED_DOWN" => 146,
        "SPEED_UP" => 147,
        "SPEED_UP_SPECIAL" => 148,
        "SSQ_TOWN_BLESSING" => 149,
        "SSQ_TOWN_CURSE" => 150,
        "STEALTH" => 151,
        "STUN" => 152,
        "THRILL_FIGHT" => 153,
        "TOUCH_OF_DEATH" => 154,
        "TOUCH_OF_LIFE" => 155,
        "TURN_FLEE" => 156,
        "TURN_PASSIVE" => 157,
        "TURN_STONE" => 158,
        "ULTIMATE_BUFF" => 159,
        "ULTIMATE_DEBUFF" => 160,
        "VALAKAS_ITEM" => 161,
        "VAMPIRIC_ATTACK" => 162,
        "WATCHER_GAZE" => 163,
        "RESURRECTION_SPECIAL" => 164,
        "COUNTER_SKILL" => 165,
        "AVOID_SKILL" => 166,
        "CP_UP" => 167,
        "CP_DOWN" => 168,
        "CP_REGEN_UP" => 169,
        "CP_REGEN_DOWN" => 170,
        "INVINCIBILITY" => 171,
        "ABNORMAL_INVINCIBILITY" => 172,
        "PHYSICAL_STANCE" => 173,
        "MAGICAL_STANCE" => 174,
        "COMBINATION" => 175,
        "ANESTHESIA" => 176,
        "CRITICAL_POISON" => 177,
        "SEIZURE_PENALTY" => 178,
        "ABNORMAL_ITEM" => 179,
        "SEIZURE_A" => 180,
        "SEIZURE_B" => 181,
        "SEIZURE_C" => 182,
        "FORCE_MEDITATION" => 183,
        "MIRAGE" => 184,
        "POTION_OF_GENESIS" => 185,
        "PVP_DMG_UP" => 186,
        "PVP_DMG_DOWN" => 187,
        "IRON_SHIELD" => 188,
        "TRANSFER_DAMAGE" => 189,
        "SONG_OF_ELEMENTAL" => 190,
        "DANCE_OF_ALIGNMENT" => 191,
        "ARCHER_SPECIAL" => 192,
        "SPOIL_BOMB" => 193,
        "FIRE_DOT" => 194,
        "WATER_DOT" => 195,
        "WIND_DOT" => 196,
        "EARTH_DOT" => 197,
        "HEAL_POWER_UP" => 198,
        "RECHARGE_UP" => 199,
        "NORMAL_ATTACK_BLOCK" => 200,
        "DISARM" => 201,
        "DEATH_MARK" => 202,
        "KAMAEL_SPECIAL" => 203,
        "TRANSFORM" => 204,
        "DARK_SEED" => 205,
        "REAL_TARGET" => 206,
        "FREEZING" => 207,
        "TIME_CHECK" => 208,
        "MA_MD_UP" => 209,
        "DEATH_CLACK" => 210,
        "HOT_GROUND" => 211,
        "EVIL_BLOOD" => 212,
        "ALL_REGEN_UP" => 213,
        "ALL_REGEN_DOWN" => 214,
        "IRON_SHIELD_I" => 215,
        "ARCHER_SPECIAL_I" => 216,
        "T_CRT_RATE_UP" => 217,
        "T_CRT_RATE_DOWN" => 218,
        "T_CRT_DMG_UP" => 219,
        "T_CRT_DMG_DOWN" => 220,
        "INSTINCT" => 221,
        "OBLIVION" => 222,
        "WEAK_CONSTITUTION" => 223,
        "THIN_SKIN" => 224,
        "ENERVATION" => 225,
        "SPITE" => 226,
        "MENTAL_IMPOVERISH" => 227,
        "ATTRIBUTE_POTION" => 228,
        "TALISMAN" => 229,
        "MULTI_DEBUFF_FIRE" => 230,
        "MULTI_DEBUFF_WATER" => 231,
        "MULTI_DEBUFF_WIND" => 232,
        "MULTI_DEBUFF_EARTH" => 233,
        "MULTI_DEBUFF_HOLY" => 234,
        "MULTI_DEBUFF_UNHOLY" => 235,
        "LIFE_FORCE_KAMAEL" => 236,
        "MA_UP_SPECIAL" => 237,
        "PK_PROTECT" => 238,
        "MAXIMUM_ABILITY" => 239,
        "TARGET_LOCK" => 240,
        "PROTECTION" => 241,
        "WILL" => 242,
        "SEED_OF_KNIGHT" => 243,
        "EXPOSE_WEAK_POINT" => 244,
        "FORCE_OF_DESTRUCTION" => 245,
        "ELEMENTAL_ARMOR" => 246,
        "SUMMON_CONDITION" => 247,
        "IMPROVE_PA_PD_UP" => 248,
        "IMPROVE_MA_MD_UP" => 249,
        "IMPROVE_HP_MP_UP" => 250,
        "IMPROVE_CRT_RATE_DMG_UP" => 251,
        "IMPROVE_SHIELD_RATE_DEFENCE_UP" => 252,
        "IMPROVE_SPEED_AVOID_UP" => 253,
        "LIMIT" => 254,
        "MULTI_DEBUFF_SOUL" => 255,
        "CURSE_LIFE_FLOW" => 256,
        "BETRAYAL_MARK" => 257,
        "TRANSFORM_HANGOVER" => 258,
        "TRANSFORM_SCRIFICE" => 259,
        "SONG_OF_WINDSTORM" => 260,
        "DANCE_OF_BLADESTORM" => 261,
        "IMPROVE_VAMPIRIC_HASTE" => 262,
        "WEAPON_MASTERY" => 263,
        "APELLA" => 264,
        "TRANSFORM_SCRIFICE_P" => 265,
        "SUB_TRIGGER_HASTE" => 266,
        "SUB_TRIGGER_DEFENCE" => 267,
        "SUB_TRIGGER_CRT_RATE_UP" => 268,
        "SUB_TRIGGER_SPIRIT" => 269,
        "MIRAGE_TRAP" => 270,
        "DEATH_PENALTY" => 271,
        "ENTRY_FOR_GAME" => 272,
        "BLOOD_CONSTRACT" => 273,
        "DWARF_BUFF" => 274,
        "EVASION_BUFF" => 275,
        "SOUL_SHIELD" => 276,
        "BR_UTHANKA_BUFF" => 277,
        "FIELD_RAID_BUFF1" => 278,
        "PD_UP_DMAGIC" => 279,
        "PREMIUM_BUFF" => 280,
        "RUNWAY_ARMOR" => 281,
        "RUNWAY_WEAPON" => 282,
        "G_EV_BUFF1" => 283,
        "MAX" => 284,
        "AIRBIND" => 365,
        "KNOCKDOWN" => 367,
        "EARTHWORM_DEBUFF" => 424,
        "SYNERGY_SIGEL" => 433,
        "SYNERGY_TIR" => 434,
        "SYNERGY_OTHEL" => 435,
        "SYNERGY_YR" => 436,
        "SYNERGY_FEOH" => 437,
        "SYNERGY_IS" => 438,
        "SYNERGY_WYNN" => 439,
        "SYNERGY_EOLH" => 440,
        "AGATHION_SONG_DANCE" => 444,
        "SYNERGY_PARTY_BUF" => 465,
        "POTION_OF_PROTECTION" => 552,
        "SYNERGY_LENKER" => 589,
        "SYNERGY_SEER" => 590,
        "INSIDE_POSITION" => 593,
        "STEEL_MIND" => 596,
        "SIGEL_SHIELD" => 597,
        "HELLBOUND_BUFF" => 598,
        "MAPHR_AURA" => 599,
        "SAYHA_AURA" => 600,
        "EVAS_DEBUFF" => 601,
        "RIGHT_SIDESTEP" => 602,
        _ => -1,
    }
}

// The debuff landing-chance formula is unit-tested in `formulas.rs`
// (`effect_land_rate_clamps_and_special_cases`); the caster-facing chance line
// and the resist roll have end-to-end tests in `game_loop::tests::skills_tests`
// (`single_target_debuff_lands_and_reports_chance` /
// `single_target_debuff_resisted_leaves_target_and_reports`).

#[cfg(test)]
mod abnormal_type_tests {
    use super::abnormal_type_client_id;

    /// The table is generated from Java's `AbnormalType` enum, so it is checked
    /// against that enum rather than against a copy of itself.
    ///
    /// Parsing the reference at test time is the point: a hand-maintained list
    /// drifts silently, and this one had drifted all the way down to **two**
    /// entries while every other buff told the client `NONE`.
    ///
    /// Skipped (not failed) when the Java tree is not beside this repo, so the
    /// suite still runs standalone.
    #[test]
    fn abnormal_type_client_ids_match_java() {
        // Walk up from this crate looking for a sibling `interlude_classic`.
        // A fixed `../../../` breaks inside a git worktree (this repo's own
        // workflow), where it resolves under `.claude/worktrees/` — and the
        // skip-if-absent branch then hides the breakage: the test passed even
        // with a deliberately wrong entry until this was fixed.
        const REL: &str = "java/org/l2jmobius/gameserver/model/skill/AbnormalType.java";
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .map(|dir| dir.join("interlude_classic").join(REL))
            .find_map(|p| std::fs::read_to_string(p).ok());
        let Some(src) = src else {
            eprintln!("skipping: no sibling interlude_classic checkout found");
            return;
        };
        let body = &src[src.find("NONE(-1)").expect("the enum starts at NONE")
            ..src
                .find("private final int _clientId")
                .expect("the field follows")];

        let mut checked = 0usize;
        let mut with_id = 0usize;
        for line in body.lines() {
            let l = line.trim();
            let Some(open) = l.find('(') else { continue };
            let name = &l[..open];
            if name.is_empty()
                || !name
                    .chars()
                    .all(|c| c.is_ascii_uppercase() || c == '_' || c.is_ascii_digit())
            {
                continue;
            }
            let Some(close) = l[open..].find(')') else {
                continue;
            };
            let Ok(expected) = l[open + 1..open + close].parse::<i32>() else {
                continue;
            };
            assert_eq!(
                abnormal_type_client_id(name),
                expected,
                "{name} disagrees with Java's AbnormalType"
            );
            checked += 1;
            if expected != -1 {
                with_id += 1;
            }
        }
        assert!(
            checked > 500 && with_id > 300,
            "sanity: parsed {checked} constants, {with_id} with a real id — \
             a parse that silently matched nothing would pass every assertion above"
        );
        assert_eq!(
            abnormal_type_client_id("NOT_A_REAL_ABNORMAL"),
            -1,
            "an unmapped name falls through to NONE, as Java's default does"
        );
    }
}
