//! The conditions a skill can have before it may be cast (`<condition name="…">`).

use super::{AffectType, MountKind, PercentType, Vital};

/// A condition of a skill. `game_loop::skills::conditions` checks them.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum SkillCondition {
    /// The equipped weapon is one of these types.
    EquipWeapon { mask: u32 },
    /// The player holds a shield.
    EquipShield,
    /// The equipped weapon is one of these types and is held in one or two hands, as
    /// `two_handed` says.
    HandedWeapon { mask: u32, two_handed: bool },
    /// At least this much of the inventory slots and of the weight limit is still free, in
    /// percent. Quest items do not count.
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
    /// The caster has at least this many charges.
    EnergySaved { amount: i32 },
    /// The player does not have the maximum number of charges yet. This stops a charge
    /// skill from being used for nothing.
    EnergyMax { amount: i32 },
    /// The target has this race. This works for players and NPCs.
    TargetRace { race: crate::enums::Race },
    /// The target is in the caster's party. `include_me` decides whether the caster may be
    /// the target, and without a party nobody else can.
    TargetMyParty { include_me: bool },
    /// The target is the corpse of a monster or a servitor.
    ConsumeBody,
    /// Nothing keeps the caster from escaping.
    CanEscape,
    /// The target can be resurrected: it is dead and has no open offer. The caster always
    /// passes.
    Resurrection,
    /// The caster may use Summon Friend here.
    CallPc,
    /// The caster may summon a servitor.
    CanSummon,
    /// The caster may summon a siege golem.
    CanSummonSiegeGolem,
    /// The caster is in a siege zone.
    InsideSiegeZone,
    /// The caster may build a headquarters here.
    BuildCamp,
    /// The caster can capture the castle: a living clan leader on the attackers' side,
    /// without a cursed weapon, close to the artifact of this castle.
    PossessHolything,
    /// The caster rides this mount.
    Mounted { kind: MountKind },
    /// The caster or the target has a level in this range.
    CheckLevel {
        min: i32,
        max: i32,
        affect: AffectType,
    },
    /// `CheckSex`.
    CheckSex { is_female: bool },
    /// The target is one of these NPCs or doors. For a player, the selected target counts,
    /// even if the skill itself works on the caster.
    TargetNpc { npc_ids: Vec<i32> },
    /// Whether the caster or the target has karma.
    Alignment { affect: AffectType, chaotic: bool },
    /// The class of the caster or the target is in this list, or not in it if `is_within`
    /// is `false`.
    CheckClassList {
        class_ids: Vec<i32>,
        affect: AffectType,
        is_within: bool,
    },
    /// The caster has this buff, at `skill_level` or higher if it is above 0.
    AffectedBySkill { skill_id: i32, skill_level: i32 },
    /// The target does not have this skill's buff and has not learned the skill at this
    /// level. Recharge (1013) cannot be used on someone who has it too.
    TargetNotAffectedBySkill { skill_id: i32, skill_level: i32 },
    /// The caster has at least `amount` seeds of this element, or of all elements together
    /// if there is none.
    ElementSeed {
        element: Option<crate::model::stats::Element>,
        amount: i32,
    },
    /// The caster is inside one of these zones, or outside all of them if `is_within` is
    /// `false`.
    InZoneList { zone_ids: Vec<i32>, is_within: bool },
    /// The caster may sweep this corpse. This is checked when the target is chosen, so the
    /// condition itself always passes.
    Sweeper,
}
