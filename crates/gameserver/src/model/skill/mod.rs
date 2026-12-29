//! A skill as the game data describes it: whom it reaches, what it costs, how long it takes
//! and what it does.

pub mod abnormal;
pub mod active_buff;
pub mod condition;
pub mod effect_flag;
pub mod effects;
pub mod target;
pub mod traits;

use crate::model::stats::{Stat, StatModifierType};

use condition::SkillCondition;
use effects::{SkillEffect, StatModifierEffect};
use target::{AffectObject, AffectScope, OperateType, TargetType};
use traits::TraitType;

/// What the caster does after the cast.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum NextAction {
    #[default]
    None,
    Attack,
    Cast,
}

/// One level of a skill, from `stats/skills/*.xml`.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Skill {
    pub id: i32,
    pub level: i32,
    pub name: String,
    /// The name of the icon in the client. Only the GM view of an NPC's skills uses it.
    pub icon: String,
    pub operate_type: OperateType,
    /// The skill stays on the target for `abnormal_time` instead of working only once.
    pub is_continuous: bool,
    pub target_type: TargetType,
    /// A kill with this skill gives extra XP for the damage beyond the remaining HP.
    pub over_hit: bool,
    /// How the buff looks on a creature.
    pub abnormal_visuals: Vec<i16>,
    /// Toggles with the same number exclude each other. 0 means none.
    pub toggle_group_id: i32,
    /// Who is hit besides the target.
    pub affect_scope: AffectScope,
    /// The kind of debuff, such as a stun or a fear. The target's resistance to this kind
    /// counts.
    pub trait_type: TraitType,
    /// Which of the creatures in reach are hit, such as only friends.
    pub affect_object: AffectObject,
    /// How far around the center creatures are hit. 0 means only the target.
    pub affect_range: i32,
    /// How many creatures are hit, see [`Skill::affect_limit`].
    pub affect_limit: (i32, i32),
    /// The shape of the area for the scopes that look in a direction: unused, turn in
    /// degrees, length or radius, and angle or width.
    pub fan_range: [i32; 4],
    /// 0 physical, 1 magic, 2 static, 3 dance or song, 4 triggered.
    pub magic_type: i32,
    /// The level of the skill itself. It counts when magic can fail.
    pub magic_level: i32,
    /// The base chance of a debuff, in percent. -1 means that it always works.
    pub activate_rate: i32,
    /// How strongly the difference in level changes the chance of a debuff.
    pub lvl_bonus_rate: i32,
    /// Below 0 the skill is an attack.
    pub effect_point: i32,
    pub cast_range: i32,
    pub effect_range: i32,
    /// The cast time in milliseconds, before the casting speed counts.
    pub hit_time: i32,
    /// After the cast the player attacks the target or repeats the skill, unless something
    /// else was ordered meanwhile. This is why a Power Strike does not end the fight.
    pub next_action: NextAction,
    /// While casting this skill, the caster is immune to these types of debuffs.
    pub abnormal_resists: Vec<String>,
    /// The time between launch and hit in seconds. `calc_skill_cancel_time` makes it at
    /// least 500 ms.
    pub hit_cancel_time: f64,
    /// How long the caster has to wait after the cast.
    pub cool_time: i32,
    /// The cooldown in milliseconds.
    pub reuse_delay: i32,
    /// Skills with the same positive number share a cooldown. A skill without a group must
    /// send -1, because the client takes 0 for every skill.
    pub reuse_delay_group: i32,
    /// The cooldown is fixed, so no buff can shorten it.
    pub static_reuse: bool,
    pub mp_consume: i32,
    pub mp_initial_consume: i32,
    pub hp_consume: i32,
    /// Force charges the caster needs and spends. A charge attack with 0 here
    /// spends all of them; see [`Skill::is_energy_attack`].
    pub charge_consume: i32,
    /// The damage skips the target's CP. Only Backstab (30) does this. Official C4 has no
    /// such rule, but Interlude does.
    pub damage_directly_to_hp: bool,
    /// An item with this skill works at once, without a cast.
    pub without_action: bool,
    /// A monster only uses this skill when its HP is below 30 %.
    pub is_suicide_attack: bool,
    /// The items that the cast uses up. 0 means none.
    pub item_consume_id: i32,
    pub item_consume_count: i32,
    /// How long the buff lasts, in seconds. 0 for skills that work only once.
    pub abnormal_time: i32,
    pub abnormal_level: i32,
    /// Set for the six buff herbs (2280 to 2285).
    pub abnormal_instant: bool,
    /// The type of the buff. Buffs of the same type replace each other.
    pub abnormal_type: String,
    /// Whether the player can remove the buff in the client (`RequestDispel`).
    pub can_be_dispelled: bool,
    /// The player cannot remove a debuff.
    pub is_debuff: bool,
    /// The character may have this skill even if it is in no class tree. Skills for
    /// subclasses are an example.
    pub excluded_from_check: bool,
    /// Only works on a player who is flagged or a player killer, or in a PvP or siege zone.
    pub is_pvp_only: bool,
    /// The community board also gives the buff to the player's servitors.
    pub shared_with_summon: bool,
    /// The buff stays after death. The game data has three ways to say this, and all of
    /// them set this field.
    pub stay_after_death: bool,
    /// The buff ends as soon as the creature takes damage. This is what wakes a sleeping
    /// target.
    pub removed_on_damage: bool,
    pub effects: Vec<SkillEffect>,
    /// The effects on the caster last as well. It only decides who sees the icon, see
    /// [`active_buff::ActiveBuff::displayed`].
    pub self_continuous: bool,
    /// Other players do not see this toggle being switched on.
    pub not_broadcastable: bool,
    /// Using the toggle again does not switch it off. Only another toggle of its group
    /// replaces it.
    pub necessary_toggle: bool,
    /// The skill moves the caster, such as a rush.
    pub fly: Option<target::SkillFly>,
    /// What the skill does to the caster, after it has worked on the targets.
    pub self_effects: Vec<SkillEffect>,
    /// Extra effects on the target: `pve_effects` if a player or servitor hits a monster,
    /// `pvp_effects` if it hits another player or servitor.
    pub pve_effects: Vec<SkillEffect>,
    pub pvp_effects: Vec<SkillEffect>,
    /// What happens to the targets at every tick of a channeled skill (Volcano 1419).
    pub channeling_effects: Vec<SkillEffect>,
    /// What happens when the buff ends. Anchor (1170) paralyzes the target then.
    pub end_effects: Vec<SkillEffect>,
    /// What happens when the cast starts, once its cost is paid. Some summons use up the
    /// corpse this way.
    pub start_effects: Vec<SkillEffect>,
    /// The MP that each tick costs. Without a value in the game data it is `mp_consume`.
    /// The cast ends when the MP runs out.
    pub mp_per_channeling: i32,
    /// The skill that a channeled skill puts on its targets, 0 for none. Its level is the
    /// number of players who channel it on the same target. Two Warcryers with Battle
    /// Stance (426) give Battle Force level 2.
    pub channeling_skill_id: i32,
    /// The time between two ticks, in milliseconds.
    pub channeling_tick_ms: i32,
    /// The time until the first tick, in milliseconds.
    pub channeling_start_ms: i32,
    /// The element of the skill and how much it adds. Without one, the strongest element of
    /// the attacker counts.
    pub attribute_type: Option<crate::model::stats::Element>,
    pub attribute_value: i32,
    /// The enchant level of the skill. 0 is not enchanted, and the enchant routes use 1001
    /// to 3020.
    pub sub_level: i32,
    /// The base stat of the target that lowers the chance of the debuff. `None` means that
    /// it always works.
    pub basic_property: BasicProperty,
    /// A shield never blocks this skill.
    pub ignore_shield: bool,
    pub conditions: Vec<SkillCondition>,
    pub target_conditions: Vec<SkillCondition>,
    pub passive_conditions: Vec<SkillCondition>,
}

/// The base stat that protects against a debuff. It lowers the chance and also shortens the
/// debuff.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum BasicProperty {
    #[default]
    None,
    Str,
    Dex,
    Con,
    Int,
    Wit,
    Men,
}

impl BasicProperty {
    pub fn from_xml(name: &str) -> Self {
        match name.trim() {
            "STR" => Self::Str,
            "DEX" => Self::Dex,
            "CON" => Self::Con,
            "INT" => Self::Int,
            "WIT" => Self::Wit,
            "MEN" => Self::Men,
            _ => Self::None,
        }
    }

    /// The base stat it names; `None` for `NONE`.
    pub fn base_stat(self) -> Option<crate::model::stats::BaseStat> {
        use crate::model::stats::BaseStat;
        Some(match self {
            Self::None => return None,
            Self::Str => BaseStat::Str,
            Self::Dex => BaseStat::Dex,
            Self::Con => BaseStat::Con,
            Self::Int => BaseStat::Int,
            Self::Wit => BaseStat::Wit,
            Self::Men => BaseStat::Men,
        })
    }
}

/// How a condition compares a percentage. Both include the value itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum PercentType {
    More,
    Less,
}

impl PercentType {
    pub fn test(self, current: i32, amount: i32) -> bool {
        match self {
            Self::More => current >= amount,
            Self::Less => current <= amount,
        }
    }

    pub fn from_xml(name: &str) -> Self {
        match name {
            "LESS" => Self::Less,
            _ => Self::More,
        }
    }
}

/// Whose state a condition looks at. No condition handles `Both`, so such a skill cannot be
/// cast.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum AffectType {
    Both,
    #[default]
    Caster,
    Target,
}

impl AffectType {
    pub fn from_xml(name: &str) -> Self {
        match name {
            "TARGET" => Self::Target,
            "BOTH" => Self::Both,
            _ => Self::Caster,
        }
    }
}

/// Which vital a `Remain*Per` condition reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Vital {
    Hp,
    Mp,
    Cp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum MountKind {
    Strider,
    Wyvern,
}

impl Default for Skill {
    /// A skill that does nothing. Tests start from it and set only what they need.
    fn default() -> Self {
        Self {
            trait_type: TraitType::None,
            static_reuse: false,
            id: 0,
            level: 1,
            name: String::new(),
            icon: String::from("icon.skill0000"),
            operate_type: OperateType::Active,
            is_continuous: false,
            target_type: TargetType::Self_,
            over_hit: false,
            abnormal_visuals: Vec::new(),
            toggle_group_id: 0,
            affect_scope: AffectScope::Single,
            affect_object: AffectObject::All,
            affect_range: 0,
            affect_limit: (0, 0),
            fan_range: [0; 4],
            magic_type: 0,
            magic_level: 0,
            // Always works.
            activate_rate: -1,
            lvl_bonus_rate: 0,
            effect_point: 0,
            cast_range: 0,
            effect_range: 0,
            hit_time: 0,
            next_action: NextAction::None,
            abnormal_resists: Vec::new(),
            hit_cancel_time: 0.0,
            cool_time: 0,
            reuse_delay: 0,
            // No group.
            reuse_delay_group: -1,
            mp_consume: 0,
            mp_initial_consume: 0,
            hp_consume: 0,
            charge_consume: 0,
            damage_directly_to_hp: false,
            without_action: false,
            is_suicide_attack: false,
            item_consume_id: 0,
            item_consume_count: 0,
            abnormal_time: 0,
            abnormal_level: 0,
            abnormal_instant: false,
            abnormal_type: "NONE".to_string(),
            can_be_dispelled: true,
            is_debuff: false,
            excluded_from_check: false,
            is_pvp_only: false,
            shared_with_summon: true,
            stay_after_death: false,
            removed_on_damage: false,
            effects: Vec::new(),
            self_continuous: false,
            not_broadcastable: false,
            necessary_toggle: false,
            fly: None,
            self_effects: Vec::new(),
            pve_effects: Vec::new(),
            pvp_effects: Vec::new(),
            channeling_effects: Vec::new(),
            end_effects: Vec::new(),
            start_effects: Vec::new(),
            mp_per_channeling: 0,
            channeling_skill_id: 0,
            channeling_tick_ms: 0,
            channeling_start_ms: 0,
            basic_property: BasicProperty::default(),
            ignore_shield: false,
            conditions: Vec::new(),
            target_conditions: Vec::new(),
            passive_conditions: Vec::new(),
            attribute_type: None,
            attribute_value: 0,
            sub_level: 0,
        }
    }
}

/// Which kind of place a buff takes. Buffs, songs and dances share the `MaxBuffAmount`
/// places, as in aCis.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuffSlot {
    Buff,
    Dance,
    /// Debuff, toggle, passive or healing potion: takes no place.
    Uncapped,
}

/// The abnormal type of healing potions.
pub const HEALING_POTION_ABNORMAL_TYPE: &str = "HP_RECOVER";

impl Skill {
    /// Whether the skill does direct damage.
    pub fn is_damage(&self) -> bool {
        self.effects
            .iter()
            .chain(&self.self_effects)
            .chain(&self.pve_effects)
            .chain(&self.pvp_effects)
            .chain(&self.channeling_effects)
            .chain(&self.start_effects)
            .chain(&self.end_effects)
            .any(|e| {
                matches!(
                    e,
                    SkillEffect::MagicalAttack { .. }
                        | SkillEffect::MagicalAttackMp { .. }
                        | SkillEffect::HpDrain { .. }
                        | SkillEffect::PhysicalAttack { .. }
                        | SkillEffect::PhysicalAttackHpLink { .. }
                        | SkillEffect::EnergyAttack { .. }
                        | SkillEffect::Blow { .. }
                )
            })
    }

    /// Whether a soulshot makes the skill stronger. Only skills with physical damage use
    /// one.
    pub fn uses_soulshot(&self) -> bool {
        self.effects
            .iter()
            .chain(&self.self_effects)
            .chain(&self.pve_effects)
            .chain(&self.pvp_effects)
            .chain(&self.channeling_effects)
            .chain(&self.start_effects)
            .chain(&self.end_effects)
            .any(|e| {
                matches!(
                    e,
                    SkillEffect::PhysicalAttack { .. }
                        | SkillEffect::PhysicalAttackHpLink { .. }
                        | SkillEffect::EnergyAttack { .. }
                        | SkillEffect::Blow { .. }
                )
            })
    }

    pub fn uses_spiritshot(&self) -> bool {
        self.magic_type == 1
    }

    /// Whether the skill is an attack or a debuff.
    pub fn is_bad(&self) -> bool {
        self.effect_point < 0
    }

    /// How many creatures this cast can hit, 0 for no limit.
    ///
    /// It is `min` plus a random number below `max`. The common `5-12` therefore gives 5 to
    /// 16, not 5 to 12.
    pub fn affect_limit(&self, roll: impl FnOnce(i32) -> i32) -> i32 {
        let (min, max) = self.affect_limit;
        if min > 0 || max > 0 {
            min + if max > 0 { roll(max) } else { 0 }
        } else {
            0
        }
    }

    /// `operateType A1`: an active skill that leaves no buff or debuff behind.
    pub fn is_plain_active(&self) -> bool {
        self.operate_type == OperateType::Active && !self.is_continuous
    }

    /// A static skill has a fixed cast time and cooldown.
    pub fn is_static(&self) -> bool {
        self.magic_type == 2
    }

    /// Whether the skill is a dance or a song.
    pub fn is_dance(&self) -> bool {
        self.magic_type == 3
    }

    /// Which kind of buff place the skill takes. A healing potion takes none, as on the
    /// official C4 server.
    pub fn buff_slot(&self) -> BuffSlot {
        if matches!(
            self.operate_type,
            OperateType::Passive | OperateType::Toggle
        ) || self.abnormal_type == HEALING_POTION_ABNORMAL_TYPE
            || self.is_debuff
            || self.is_bad()
        {
            BuffSlot::Uncapped
        } else if self.magic_type == 3 {
            BuffSlot::Dance
        } else {
            BuffSlot::Buff
        }
    }

    /// The id for the cooldown: the group if there is one, otherwise the skill itself.
    pub fn reuse_key(&self) -> i32 {
        if self.reuse_delay_group > 0 {
            self.reuse_delay_group
        } else {
            self.id
        }
    }

    /// Whether the skill makes a monster forget its hate. Such a skill must not make the
    /// monster attack the caster.
    pub fn has_hate_effect(&self) -> bool {
        [
            &self.effects,
            &self.self_effects,
            &self.pve_effects,
            &self.pvp_effects,
            &self.channeling_effects,
        ]
        .into_iter()
        .flatten()
        .any(|e| {
            matches!(
                e,
                SkillEffect::DeleteHate { .. } | SkillEffect::DeleteHateOfMe { .. }
            )
        })
    }

    /// The states that the skill puts on its target, see [`effect_flag`].
    pub fn effect_flags(&self) -> u32 {
        self.effects.iter().fold(0, |acc, e| {
            acc | match e {
                SkillEffect::BlockActions { .. } => effect_flag::BLOCK_ACTIONS,
                SkillEffect::Root => effect_flag::ROOTED,
                SkillEffect::Mute => effect_flag::MUTED,
                SkillEffect::PhysicalMute => effect_flag::PHYSICAL_MUTED,
                SkillEffect::DebuffBlock => effect_flag::DEBUFF_BLOCK,
                SkillEffect::Fear { .. } => effect_flag::FEAR,
                SkillEffect::Confuse { .. } => effect_flag::CONFUSED,
                SkillEffect::BlockMove | SkillEffect::ImmobilePetBuff => effect_flag::IMMOBILIZED,
                SkillEffect::Betray => effect_flag::BETRAYED,
                SkillEffect::ResurrectionSpecial { .. } => effect_flag::RESURRECTION_SPECIAL,
                SkillEffect::SilentMove => effect_flag::SILENT_MOVE,
                // While resting, aggressive monsters do not notice the player.
                SkillEffect::ChameleonRest { .. } => effect_flag::SILENT_MOVE,
                SkillEffect::FakeDeath { .. } => {
                    effect_flag::FAKE_DEATH | effect_flag::FOOLS_MONSTERS
                }
                SkillEffect::NoblesseBless => effect_flag::NOBLESS_BLESSING,
                // These effects do nothing but set their bit.
                SkillEffect::BuffBlock => effect_flag::BUFF_BLOCK,
                SkillEffect::Passive => effect_flag::PASSIVE,
                SkillEffect::DamageBlock { block_hp, block_mp } => {
                    (if *block_hp { effect_flag::HP_BLOCK } else { 0 })
                        | (if *block_mp { effect_flag::MP_BLOCK } else { 0 })
                }
                _ => 0,
            }
        })
    }

    pub fn stat_modifier_effects(&self) -> Vec<StatModifierEffect> {
        let one = |stat, amount| StatModifierEffect {
            stat,
            mode: StatModifierType::Diff,
            amount,
            armor_condition: 0,
            weapon_condition: 0,
            qualifier: None,
            two_handed: false,
            hp_percent: 0,
        };
        self.effects
            .iter()
            .flat_map(|e| match e {
                SkillEffect::StatModifier(m) => vec![*m],
                SkillEffect::PolearmSingleTarget => {
                    vec![one(Stat::PhysicalPolearmTargetSingle, 1.0)]
                }
                SkillEffect::DamageShield { amount } => {
                    vec![one(Stat::ReflectDamagePercent, *amount)]
                }
                _ => Vec::new(),
            })
            .collect()
    }
}
