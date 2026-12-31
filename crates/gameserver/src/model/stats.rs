//! The base stats, and every stat that items, skills and buffs can change.

use enum_ordinalize::Ordinalize;

/// The six base stats. Skill Mastery stores one of them as a number, see
/// [`from_name`](Self::from_name).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Ordinalize, serde::Serialize, serde::Deserialize,
)]
#[repr(i32)]
#[ordinalize(ordinal(pub const fn ordinal, doc = "The number that `SkillMastery` stores."))]
#[ordinalize(from_ordinal(pub const fn from_ordinal, doc = "Inverse of [`BaseStat::ordinal`] — `None` for a number no stat has."))]
pub enum BaseStat {
    Str = 0,
    Dex = 1,
    Con = 2,
    Int = 3,
    Wit = 4,
    Men = 5,
}

impl BaseStat {
    /// Reads the name of a base stat. Always go through the name: the numbers in this enum
    /// are in a different order from those in the game data.
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "STR" => Self::Str,
            "DEX" => Self::Dex,
            "CON" => Self::Con,
            "INT" => Self::Int,
            "WIT" => Self::Wit,
            "MEN" => Self::Men,
            _ => return None,
        })
    }

    /// The name of the block in `data/stats/statBonus.xml`.
    pub fn xml_tag(self) -> &'static str {
        match self {
            BaseStat::Str => "STR",
            BaseStat::Dex => "DEX",
            BaseStat::Con => "CON",
            BaseStat::Int => "INT",
            BaseStat::Wit => "WIT",
            BaseStat::Men => "MEN",
        }
    }
}

/// Something about a creature that can be changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Stat {
    PhysicalAttack,
    PhysicalDefence,
    MagicalAttack,
    MagicalDefence,
    PhysicalAttackSpeed,
    MagicAttackSpeed,
    CriticalRate,
    MagicCriticalRate,
    EvasionRate,
    MagicEvasionRate,
    AccuracyCombat,
    AccuracyMagic,
    RunSpeed,
    WalkSpeed,
    SwimRunSpeed,
    SwimWalkSpeed,
    RegenerateHpRate,
    RegenerateMpRate,
    RegenerateCpRate,
    MaxHp,
    MaxMp,
    MaxCp,
    /// The chance that a hit interrupts a cast. Concentration lowers it.
    AttackCancel,
    /// The chance to block with a shield.
    ShieldDefenceRate,
    /// The defense that a shield adds when it blocks.
    ShieldDefence,
    /// Added to the 120° in front of the player that a shield covers. Aegis (316) adds 360,
    /// which covers every side.
    ShieldDefenceAngle,
    /// How many creatures one attack can hit. Polearm Mastery (216) raises it from 1 to 5.
    AttackCountMax,
    /// How much healing the target receives: `amount × HealEffect + HealEffectAdd`.
    HealEffect,
    /// Multiplies the chance that a debuff works on the creature. Below 1 it is resistant
    /// (Guts: 0.5), above 1 it is vulnerable (Touch of Death: 1.3).
    ResistAbnormalDebuff,
    /// Which base stat drives Skill Mastery, stored as its number: STR for skill 330, INT
    /// for skill 331. -1 means no mastery.
    SkillMastery,
    /// Multiplies the chance of Skill Mastery. Focus Skill Mastery (334) raises it.
    SkillMasteryRate,
    /// How many cubics a player can have at once, at least 1. Cubic Mastery (143) raises
    /// it.
    MaxCubic,
    /// Added to the damage of Pumping and Reeling. Fishing Expertise (1315) gives it.
    FishingExpertise,
    MaxBuffSlots,
    DamageZoneVuln,
    /// How much of the damage a servitor nearby takes for its owner, in percent. Transfer
    /// Pain (1262) gives it.
    TransferDamageSummonPercent,
    /// The chance that a melee skill is countered, in percent: Shield of Revenge (439) 20
    /// %, Counterattack (447) 90 %.
    VengeanceSkillPhysicalDamage,
    /// How much more or less damage players do to players (`Pvp`) and to monsters (`Pve`).
    /// There is one stat each for normal attacks, physical skills and magic. The damage is
    /// multiplied by `1 + (attacker − target)`, but at least by 0.05.
    PvpPhysicalAttackDamage,
    PvpPhysicalSkillDamage,
    PvpMagicalSkillDamage,
    /// Above 0, a polearm hits only one target. Focus Attack (317) sets it.
    PhysicalPolearmTargetSingle,
    /// Multiplies the XP lost at death. Which one counts depends on the killer: a raid
    /// boss, a monster or a player.
    ReduceExpLostByMob,
    ReduceExpLostByPvp,
    /// Multiplies the chance of a death penalty, again by the killer. Fortune of Noblesse
    /// (1325) sets it to 0 for raid bosses.
    ReduceDeathPenaltyByRaid,
    ReduceDeathPenaltyByMob,
    ReduceDeathPenaltyByPvp,
    Breath,
    /// A negative value makes a fall count as less high, see
    /// [`fall_damage`](crate::game_loop::space::falling::fall_damage).
    Fall,
    /// How much a character can carry, and how much extra weight does not count towards the
    /// weight penalty.
    WeightLimit,
    WeightPenalty,
    /// Multiplies the chance that a buff is canceled. Ultimate Defense lowers it to 0.2.
    ResistDispelBuff,
    /// Multiplies the damage of a critical hit. Death Whisper raises it.
    CriticalDamage,
    /// Added to the damage of a critical hit.
    CriticalDamageAdd,
    /// The resistance to magic. It multiplies the chance that magic fails, so a value above
    /// 1 protects. Anti Magic (146) gives it.
    MagicSuccessRes,
    /// Multiplies the damage of a magic critical hit. Prophecy of Wind (1357) raises it.
    MagicCriticalDamage,
    /// The chance to send a debuff back to its caster, in percent. There is one for
    /// physical skills and one for magic. Physical Mirror (350) and Magical Mirror (351)
    /// give it.
    ReflectSkillPhysic,
    ReflectSkillMagic,
    /// How much of the damage taken goes back to the attacker, in percent. Reflect Damage
    /// (86) gives it.
    ReflectDamagePercent,
    /// How much of the melee damage dealt comes back as HP. 0.08 means 8 %. Vampiric Rage
    /// (1268) gives it.
    AbsorbDamagePercent,
    /// Added to the MP that a recharge skill gives to this creature. Higher Mana Gain (285)
    /// gives it.
    ManaCharge,
    /// More slots in the inventory. Expand Inventory (1372) gives them.
    InventoryNormal,
    /// More slots in the private warehouse. Expand Warehouse (1371) gives them.
    StoragePrivate,
    /// More lines in a private store. Expand Trade (1370) gives them.
    TradeSell,
    TradeBuy,
    /// More recipes in the books. Expand Dwarven Craft (1368) and Expand Common Craft
    /// (1369) give them.
    RecipeDwarven,
    RecipeCommon,
    /// Added to the range of the weapon. Long Shot (113) raises it, Rapid Fire (413) lowers
    /// it.
    PhysicalAttackRange,
    /// Multiplies the chance that a dagger blow hits. Focus Death (355) raises it.
    BlowRate,
    /// The attack power of each element. Holy Weapon (1043) gives 20 holy.
    FirePower,
    WaterPower,
    WindPower,
    EarthPower,
    HolyPower,
    DarkPower,
    /// The defense against each element. It comes from the NPC template and from skills
    /// like Resist Fire.
    FireRes,
    WaterRes,
    WindRes,
    EarthRes,
    HolyRes,
    DarkRes,
}

/// The six elements, in the order of the client's numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Element {
    Fire,
    Water,
    Wind,
    Earth,
    Holy,
    Dark,
}

impl Element {
    pub const ALL: [Element; 6] = [
        Element::Fire,
        Element::Water,
        Element::Wind,
        Element::Earth,
        Element::Holy,
        Element::Dark,
    ];

    pub fn from_xml(name: &str) -> Option<Self> {
        Some(match name {
            "FIRE" => Element::Fire,
            "WATER" => Element::Water,
            "WIND" => Element::Wind,
            "EARTH" => Element::Earth,
            "HOLY" => Element::Holy,
            "DARK" => Element::Dark,
            _ => return None,
        })
    }

    /// Index into per-element arrays (client-id order).
    pub fn index(self) -> usize {
        match self {
            Element::Fire => 0,
            Element::Water => 1,
            Element::Wind => 2,
            Element::Earth => 3,
            Element::Holy => 4,
            Element::Dark => 5,
        }
    }

    /// The attack or the defense stat of this element.
    pub fn attribute_stat(self, defence: bool) -> Stat {
        let (power, res) = match self {
            Element::Fire => (Stat::FirePower, Stat::FireRes),
            Element::Water => (Stat::WaterPower, Stat::WaterRes),
            Element::Wind => (Stat::WindPower, Stat::WindRes),
            Element::Earth => (Stat::EarthPower, Stat::EarthRes),
            Element::Holy => (Stat::HolyPower, Stat::HolyRes),
            Element::Dark => (Stat::DarkPower, Stat::DarkRes),
        };
        if defence { res } else { power }
    }
}

impl Stat {
    pub fn is_element_resistance(self) -> bool {
        use Stat::{DarkRes, EarthRes, FireRes, HolyRes, WaterRes, WindRes};
        matches!(
            self,
            FireRes | WaterRes | WindRes | EarthRes | HolyRes | DarkRes
        )
    }

    /// Reads the name of a stat in a `<stat>` element. `None` for a name that is not used
    /// there.
    pub fn from_xml(name: &str) -> Option<Self> {
        Some(match name {
            "REGENERATE_HP_RATE" => Stat::RegenerateHpRate,
            "REGENERATE_MP_RATE" => Stat::RegenerateMpRate,
            "REGENERATE_CP_RATE" => Stat::RegenerateCpRate,
            "EVASION_RATE" => Stat::EvasionRate,
            _ => return None,
        })
    }
}

/// How a creature moves at the moment. Some effects depend on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum MoveType {
    Walking,
    Running,
    /// Sitting also gives a bonus to regeneration.
    Sitting,
    Standing,
}

impl MoveType {
    pub fn from_xml(name: &str) -> Option<Self> {
        Some(match name {
            // The game data has two spellings for these.
            "WALKING" | "WALK" => MoveType::Walking,
            "RUNNING" | "RUN" => MoveType::Running,
            "SITTING" => MoveType::Sitting,
            "STANDING" => MoveType::Standing,
            _ => return None,
        })
    }
}

/// When an effect counts. Both kinds are checked at the moment of use, because the state
/// changes all the time.
///
/// - `MoveType`: while the creature moves in this way. The values are added.
/// - `Position`: when the attacker stands at this side. The values are multiplied.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum StatQualifier {
    /// Counts only while the creature moves in this way.
    MoveType(MoveType),
    /// Counts only while the attacker stands on this side of the target (Focus Death 355).
    Position(crate::model::movement::Position),
}

/// An effect either adds a fixed amount or multiplies by `1 + amount / 100`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum StatModifierType {
    Diff,
    Per,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Skill Mastery stores a base stat as a number, so both directions must agree.
    #[test]
    fn base_stat_ordinals_round_trip() {
        for name in ["STR", "DEX", "CON", "INT", "WIT", "MEN"] {
            let stat = BaseStat::from_name(name).expect(name);
            assert_eq!(BaseStat::from_ordinal(stat.ordinal()), Some(stat), "{name}");
        }
        // The game data has INT as number 1. Here it must be DEX.
        assert_eq!(BaseStat::from_ordinal(1), Some(BaseStat::Dex));
        assert_eq!(BaseStat::Men.ordinal(), 5);
        assert_eq!(BaseStat::from_ordinal(6), None);
        assert_eq!(BaseStat::from_ordinal(-1), None);
    }
}
