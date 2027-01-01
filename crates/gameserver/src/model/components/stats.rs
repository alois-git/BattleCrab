//! The cached stat block a per-tick sweep reads: vitals, speeds, combat
//! stats, and the modifier set they are finalized from.

use bevy_ecs::component::Component;
use std::collections::HashMap;

/// HP and MP of a creature, and whether it is dead. CP are in [`PlayerVitals`].
#[derive(Component, Debug, Clone, Copy)]
pub struct Vitals {
    pub max_hp: i32,
    pub cur_hp: f64,
    pub max_mp: i32,
    pub cur_mp: f64,
    /// A dead NPC stays as a corpse until it disappears.
    pub dead: bool,
}

impl Vitals {
    pub fn hp_full(max_hp: i32, max_mp: i32) -> Self {
        Self {
            max_hp,
            cur_hp: max_hp as f64,
            max_mp,
            cur_mp: max_mp as f64,
            dead: false,
        }
    }
}

/// The CP, which only players have.
#[derive(Component, Debug, Clone, Copy)]
pub struct PlayerVitals {
    pub max_cp: i32,
    pub cur_cp: f64,
}

/// The speeds of a creature. For players they include all bonuses. For NPCs they come from
/// the template.
#[derive(Component, Debug, Clone, Copy)]
pub struct Speeds {
    /// How much a swamp slows the creature, or 1.0. It is updated on entering and leaving
    /// the zone.
    pub swamp_multiplier: f64,
    pub run_spd: f64,
    pub walk_spd: f64,
    pub swim_run_spd: f64,
    pub swim_walk_spd: f64,
    pub move_multiplier: f64,
    /// The running speed of the template, without any bonus. It is only used for
    /// [`Speeds::client_move_multiplier`].
    pub base_run_spd: f64,
    /// The same for walking and swimming.
    pub base_walk_spd: f64,
    pub base_swim_run_spd: f64,
    pub base_swim_walk_spd: f64,
    /// Players start running. NPCs walk until they attack.
    pub running: bool,
    /// Whether the creature is in water. The swimming speeds then apply.
    pub swimming: bool,
}

impl Speeds {
    /// The current speed. In water it is the swimming speed.
    pub fn move_speed(&self) -> f64 {
        let (run, walk) = if self.swimming {
            (self.swim_run_spd, self.swim_walk_spd)
        } else {
            (self.run_spd, self.walk_spd)
        };
        (if self.running { run } else { walk }) * self.move_multiplier
    }

    /// The current speed divided by the speed of the template. The client plays the
    /// movement animation at this rate. Without it, a character with Wind Walk would glide
    /// over the ground.
    ///
    /// It is 1.0 if the template has no speed for this kind of movement.
    pub fn client_move_multiplier(&self) -> f64 {
        let base = match (self.swimming, self.running) {
            (true, true) => self.base_swim_run_spd,
            (true, false) => self.base_swim_walk_spd,
            (false, true) => self.base_run_spd,
            (false, false) => self.base_walk_spd,
        };
        if base <= 0.0 {
            return 1.0;
        }
        self.move_speed() * (1.0 / base)
    }

    /// The four speeds of `UserInfo` and `CharInfo`. The client multiplies them by
    /// [`Speeds::client_move_multiplier`], so they are divided by it here. Otherwise a
    /// bonus would count twice.
    ///
    /// In water, the first two are the swimming speeds as well, because the client uses
    /// them for its own prediction.
    pub fn client_speed_fields(&self) -> [i16; 4] {
        let mult = self.client_move_multiplier();
        let div = |v: f64| {
            if mult > 0.0 {
                (v / mult).round() as i16
            } else {
                v as i16
            }
        };
        let (run, walk) = if self.swimming {
            (self.swim_run_spd, self.swim_walk_spd)
        } else {
            (self.run_spd, self.walk_spd)
        };
        [
            div(run),
            div(walk),
            div(self.swim_run_spd),
            div(self.swim_walk_spd),
        ]
    }
}

/// The final combat stats of a creature. For NPCs they are calculated once, when they
/// spawn.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct CombatStats {
    pub p_atk: f64,
    pub m_atk: f64,
    pub p_def: f64,
    pub m_def: f64,
    pub p_atk_spd: i32,
    pub m_atk_spd: i32,
    /// In per mille.
    pub crit_hit: f64,
    pub m_crit_hit: f64,
    pub evasion: i32,
    pub accuracy: i32,
    pub magic_evasion: i32,
    pub magic_accuracy: i32,
    pub atk_range: i32,
    /// Weapon `randomDamage` (class templates all declare `baseRndDam = 10`;
    /// NPC templates carry their own).
    pub random_dmg: i32,
    /// The bonus of soulshots and spiritshots minus one, see [`Self::shots_bonus`]. The
    /// default 0.0 therefore means no bonus.
    pub shots_bonus_add: f64,
}

impl CombatStats {
    /// The attack speed divided by 333. The client plays the attack animation at this rate.
    pub fn client_atk_speed_multiplier(&self) -> f64 {
        self.p_atk_spd as f64 / 333.0
    }

    /// The factor for the damage of shots. An enchanted weapon adds 0.3 % per level.
    pub fn shots_bonus(&self) -> f64 {
        1.0 + self.shots_bonus_add
    }
}

/// The six base stats of a player. For an NPC they are in its template.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct BaseStats {
    pub str_: i32,
    pub dex: i32,
    pub con: i32,
    pub int_: i32,
    pub wit: i32,
    pub men: i32,
}

impl BaseStats {
    /// The attributes of a class, without dyes and equipment.
    pub fn of_class(template: &crate::data::player_template::PlayerTemplate) -> Self {
        crate::model::stat_finalize::compose_base_stats_from(
            template,
            &Default::default(),
            &Default::default(),
        )
    }

    pub(crate) fn add(&mut self, stat: crate::model::stats::BaseStat, amount: i32) {
        use crate::model::stats::BaseStat;
        *match stat {
            BaseStat::Str => &mut self.str_,
            BaseStat::Dex => &mut self.dex,
            BaseStat::Con => &mut self.con,
            BaseStat::Int => &mut self.int_,
            BaseStat::Wit => &mut self.wit,
            BaseStat::Men => &mut self.men,
        } += amount;
    }
}

/// The bonuses from buffs and equipment, before they are included in `CombatStats` and
/// `Speeds`.
#[derive(Component, Debug, Clone, Default)]
pub struct StatModifiers {
    pub add: HashMap<crate::model::stats::Stat, f64>,
    pub mul: HashMap<crate::model::stats::Stat, f64>,
    /// Values that a GM has fixed with `//setparam`. They replace the calculated value
    /// until `//unsetparam`.
    pub fixed: HashMap<crate::model::stats::Stat, f64>,
    /// The chance in percent to dodge a skill, by the `magicType` of the skill. 0 is a
    /// physical skill.
    pub skill_evasion: HashMap<i32, f64>,
    /// Bonuses that are added only while standing, walking or running. They are kept apart
    /// from `add`, because they change without a new calculation of the stats.
    pub by_move_type: HashMap<(crate::model::stats::Stat, crate::model::stats::MoveType), f64>,
    /// Factors that count only when the attacker stands in front, beside or behind the
    /// target.
    pub by_position: HashMap<(crate::model::stats::Stat, crate::model::movement::Position), f64>,
}

impl StatModifiers {
    /// The bonus for the current kind of movement, 0 if there is none.
    pub fn move_type_value(
        &self,
        stat: crate::model::stats::Stat,
        move_type: crate::model::stats::MoveType,
    ) -> f64 {
        self.by_move_type
            .get(&(stat, move_type))
            .copied()
            .unwrap_or(0.0)
    }

    /// The factor for the position of the attacker, 1.0 if there is none.
    pub fn position_value(
        &self,
        stat: crate::model::stats::Stat,
        position: crate::model::movement::Position,
    ) -> f64 {
        self.by_position
            .get(&(stat, position))
            .copied()
            .unwrap_or(1.0)
    }
}

/// How well a creature resists certain kinds of debuffs, such as stun or poison.
#[derive(Component, Debug, Clone, Default)]
pub struct DefenceTraits {
    /// The resistance to each trait. 0.30 means 30 %.
    pub resist: HashMap<crate::model::skill::traits::TraitType, f64>,
    /// The kinds that never work on this creature.
    pub invulnerable: std::collections::HashSet<crate::model::skill::traits::TraitType>,
}

/// How strong a creature is against certain kinds of targets, as from Detect Beast
/// Weakness. Without an entry, the value is 1.0. The formulas subtract the target's
/// resistance from it.
#[derive(Component, Debug, Clone, Default)]
pub struct AttackTraits {
    /// The factor for each trait. 1.3 means 30 % more.
    pub values: HashMap<crate::model::skill::traits::TraitType, f64>,
}

/// The known passive skills whose traits are in [`AttackTraits`] and
/// [`DefenceTraits`] now, as `(skill_id, level)`. Needed to take the traits out
/// again when the skill goes away, for example with a boss jewel.
#[derive(Component, Debug, Clone, Default, PartialEq)]
pub struct PassiveTraitSkills(pub Vec<(i32, i32)>);

/// Factors for the MP cost and the reuse time of skills, by `magicType`: 0 physical, 1
/// magic, 3 dance.
///
/// Buffs multiply into these factors and divide out again when they end. Two buffs of -10 %
/// therefore give 0.81.
#[derive(Component, Debug, Clone, Default)]
pub struct SkillRateStats {
    /// magicType → MP-consume factor (0.70 = costs 30 % less).
    pub mp_consume: HashMap<i32, f64>,
    /// magicType → reuse factor (0.80 = 20 % shorter cooldown).
    pub reuse: HashMap<i32, f64>,
    /// The same factors from passive skills. They are calculated again from the beginning
    /// when the skills or the equipment change, so they cannot share the maps above.
    pub passive_mp_consume: HashMap<i32, f64>,
    pub passive_reuse: HashMap<i32, f64>,
}

/// How much the weight of the inventory slows the player down.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct WeightPenalty {
    /// 0 to 4, the level of the weight penalty (skill 4270).
    pub level: i32,
    /// The player carries more than the maximum. The penalty already starts at half of it.
    pub overloaded: bool,
}

#[derive(Component, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ExpertisePenalty {
    /// 0-4, shown to the client.
    pub weapon: i32,
    pub armor: i32,
    /// How many worn pieces are above the character's grade. Each one slows him.
    pub armor_pieces: i32,
}
