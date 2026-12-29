//! Java `ISkillCondition` (`handlers/skillconditionhandlers/*`) — the
//! `<condition name="…">` gates a cast has to pass, as a closed enum.

use super::{AffectType, MountKind, PercentType, Vital};

/// One parsed `<condition name="…">` — Java's `ISkillCondition` implementations
/// (`handlers/skillconditionhandlers/*`), as a closed enum rather than 121
/// one-method classes.
///
/// Only the conditions with a source on this dist are here. The evaluator lives
/// in `game_loop::skills::conditions`; a variant added here without a match arm
/// there will not compile, which is the point.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum SkillCondition {
    /// `EquipWeapon` — the *equipped* weapon's type must be in the mask.
    /// Java tests `weapon.getItemMask() & mask`, so a skill listing several
    /// types accepts any of them.
    EquipWeapon { mask: u32 },
    /// `EquipShield` — the secondary slot holds an `ArmorType.SHIELD`.
    EquipShield,
    /// `Op1hWeapon` / `Op2hWeapon` — the equipped weapon is of a listed type
    /// **and** its body part is (or is not) `SLOT_LR_HAND`. Java returns on the
    /// first type match rather than continuing, so a weapon of a listed type
    /// held in the wrong number of hands fails rather than falling through.
    HandedWeapon { mask: u32, two_handed: bool },
    /// `OpEncumbered` — *free* inventory slots and weight, each as a
    /// percentage, must both be at least the declared amount. Java's
    /// `calcPercent` is `100 - current*100/max`, i.e. the headroom, and it uses
    /// the **non-quest** inventory size.
    Encumbered {
        weight_percent: i32,
        slots_percent: i32,
    },
    /// `RemainHpPer` / `RemainMpPer` / `RemainCpPer`.
    RemainVital {
        vital: Vital,
        amount: i32,
        percent: PercentType,
        affect: AffectType,
    },
    /// `EnergySaved` — the caster holds at least `amount` force charges.
    EnergySaved { amount: i32 },
    /// `OpEnergyMax` — the *inverse*: refuses once the caster is **at** the
    /// cap, with its own "force has reached maximum capacity" message. This is
    /// what stops a charge skill from being cast at full charges.
    EnergyMax { amount: i32 },
    /// `TargetRace` — `Creature.getRace()`, so it reads the NPC template's race
    /// for a monster and the character race for a player.
    TargetRace { race: crate::enums::Race },
    /// `TargetMyParty` — target is a player in the caster's party. With no
    /// party, only `includeMe` self-targeting passes; with one, `includeMe`
    /// decides whether the caster may pick themselves.
    TargetMyParty { include_me: bool },
    /// `ConsumeBody` — a *spawned dead* monster or summon corpse.
    ConsumeBody,
    /// `OpCanEscape` — `!caster.cannotEscape()` (the `CANNOT_ESCAPE` flag).
    CanEscape,
    /// `OpResurrection` — the target is a dead, un-blocked, not-already-asked
    /// player (or the caster themselves, which always passes).
    Resurrection,
    /// `OpCallPc` — Summon Friend's caster-side gate.
    CallPc,
    /// `CanSummon` — servitor summoning.
    CanSummon,
    /// `CanSummonSiegeGolem`.
    CanSummonSiegeGolem,
    /// `CanUseInBattlefield`, `OpSiegeHammer` **and** `CanUseSwoopCannon` —
    /// three Java classes with one body: the caster is inside a `SIEGE` zone.
    InsideSiegeZone,
    /// `BuildCamp` — the outpost/headquarters gate.
    BuildCamp,
    /// `PossessHolything` — may this caster engrave the castle's Holy
    /// Artifact: a living, uncursed clan leader on the attacker side of the
    /// siege they stand in, aimed at that castle's artifact from close by.
    PossessHolything,
    /// `OpStrider` / `OpWyvern` — the caster is riding that mount.
    Mounted { kind: MountKind },
    /// `CheckLevel` — a level band, on caster or target.
    CheckLevel {
        min: i32,
        max: i32,
        affect: AffectType,
    },
    /// `CheckSex`.
    CheckSex { is_female: bool },
    /// `OpTargetNpc` — the target is an NPC (or a door) whose id is listed.
    ///
    /// Java re-reads `caster.getTarget()` for a player caster instead of using
    /// the resolved target it was handed — for a `SELF`-targeted skill like
    /// Nectar (2005) those differ, and it is the *selection* that counts.
    TargetNpc { npc_ids: Vec<i32> },
    /// `OpAlignment` — caster's or target's karma standing. `LAWFUL` is
    /// `karma == 0`, `CHAOTIC` is `karma > 0`.
    Alignment { affect: AffectType, chaotic: bool },
    /// `OpCheckClassList` — the subject is a player whose class is in (or,
    /// `!is_within`, not in) the list.
    CheckClassList {
        class_ids: Vec<i32>,
        affect: AffectType,
        is_within: bool,
    },
    /// `OpAffectedBySkill` — the caster carries this skill's buff, at
    /// `skill_level` or better when that is positive.
    AffectedBySkill { skill_id: i32, skill_level: i32 },
    /// CT_0 `TargetNotAffectedBySkill` — the target neither carries this
    /// skill's buff nor knows the skill (at `skill_level` or better when that
    /// is positive). Recharge (1013) on a fellow Recharge-user is refused.
    TargetNotAffectedBySkill { skill_id: i32, skill_level: i32 },
    /// CT_0 `OpElementSeed` — the caster holds at least `amount` live element
    /// seeds of `element` (or of all elements together when `None`).
    ElementSeed {
        element: Option<crate::model::stats::Element>,
        amount: i32,
    },
    /// CT_0 `OpInZoneList` — the caster stands in one of these zones
    /// (`is_within`), or in none of them (`!is_within`): Return 1050 and
    /// Party Recall 1255 are refused inside the `no_escape_*` zones.
    InZoneList { zone_ids: Vec<i32>, is_within: bool },
    /// `OpSweeper` — the spoil-owner / corpse-age gate of Sweeper (42). The
    /// checks run during target resolution (`cast::target`'s `NpcBody` arm),
    /// which keys off this condition, so evaluating it here passes.
    Sweeper,
}
