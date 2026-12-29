//! What a creature knows and what is currently on it: the skill book, its
//! enchant/clan/option overlays, hennas, reuses and active buffs.

use bevy_ecs::component::Component;
use std::collections::HashMap;

use crate::model::skill::BuffSlot;

/// Known skills (skill_id → level), loaded from `character_skills` (or the
/// class's autoGet initial set at creation). Player-only.
#[derive(Component, Debug, Clone, Default)]
pub struct SkillBook(pub HashMap<i32, i32>);

/// The enchant step of each skill by skill id. A skill that is not enchanted has no entry.
/// Each subclass has its own.
#[derive(Component, Debug, Clone, Default)]
pub struct SkillEnchants(pub HashMap<i32, i32>);

/// The class whose skills the trainer's window shows. It only differs from the player's own
/// class if `AltGameSkillLearn` is on. Without this component, it is the player's class.
#[derive(Component, Debug, Clone, Copy)]
pub struct LearningClass(pub i32);

/// The clan skills this member has, as skill id and level. They are never saved with the
/// player, so that they disappear when the player leaves the clan.
#[derive(Component, Debug, Clone, Default)]
pub struct ClanSkills(pub HashMap<i32, i32>);

/// The skills that come from the augmentations of worn items. They are never saved with the
/// player, or they would stay after the item is taken off.
#[derive(Component, Debug, Clone, Default)]
pub struct OptionSkills(pub HashMap<i32, i32>);

/// STR, CON, INT or MEN of the augmentation options in effect, by option id.
/// Never stored: it follows the worn weapon. Player-only.
#[derive(Component, Debug, Clone, Default)]
pub struct OptionBaseStats(pub HashMap<i32, (crate::model::stats::BaseStat, i32)>);

/// The Seal of Strife skill a signed-up player holds during the seal
/// validation (The Victor of War or The Vanquished of War), never stored.
/// Folded into the `SkillList` packet. Player-only.
#[derive(Component, Debug, Clone, Copy)]
pub struct SealOfStrifeSkill(pub i32);

/// Skills of an augmentation that can go off by themselves on a hit or after a cast. The
/// key is the skill id, so the same skill counts only once.
#[derive(Component, Debug, Clone, Default)]
pub struct OptionTriggers(pub HashMap<i32, crate::data::option_data::OptionTrigger>);

/// The dyes the player wears. Their bonuses are included in [`super::stats::BaseStats`].
#[derive(Component, Debug, Clone, Default)]
pub struct HennaSlots(pub [Option<i32>; 3]);

impl HennaSlots {
    pub fn worn(&self) -> usize {
        self.0.iter().filter(|s| s.is_some()).count()
    }

    /// The worn dye ids in slot order.
    pub fn dye_ids(&self) -> impl Iterator<Item = i32> + '_ {
        self.0.iter().filter_map(|s| *s)
    }
}

/// The skills on cooldown, by `Skill::reuse_key()`. An entry can be over, so check its
/// time. They are saved if `StoreSkillCooltime` is on.
#[derive(Component, Debug, Clone, Default)]
pub struct Reuses(pub HashMap<i32, crate::model::SkillReuse>);

/// The buffs a herb hides until it ends. They give no bonus meanwhile, but
/// their time runs on.
#[derive(Component, Debug, Clone, Default)]
pub struct HiddenBuffs(pub Vec<HiddenBuff>);

#[derive(Debug, Clone)]
pub struct HiddenBuff {
    pub skill_id: i32,
    pub skill_level: i32,
    pub abnormal_type: String,
    pub abnormal_level: i32,
    pub expires_at_tick: u64,
}

/// The active buffs and debuffs. The scheduler removes them when their time is up
/// (`ScheduledTask::BuffExpire`).
#[derive(Component, Debug, Clone, Default)]
pub struct Buffs(pub Vec<crate::model::skill::active_buff::ActiveBuff>);

impl Buffs {
    /// The buff whose place a new one would take. It has the same abnormal type. A buff
    /// without a type only replaces the same skill.
    fn slot_holder(&self, skill_id: i32, abnormal_type: &str) -> Option<usize> {
        let untyped = abnormal_type.is_empty() || abnormal_type == "NONE";
        self.0.iter().position(|held| {
            if untyped {
                held.skill_id == skill_id
            } else {
                held.abnormal_type == abnormal_type
            }
        })
    }

    /// The buff a landing buff of this skill would have to replace.
    pub fn rival_of(
        &self,
        skill: &crate::model::skill::Skill,
    ) -> Option<&crate::model::skill::active_buff::ActiveBuff> {
        self.slot_holder(skill.id, &skill.abnormal_type)
            .map(|i| &self.0[i])
    }

    /// Whether a buff of this skill would be refused: the buff already holding
    /// its slot has a higher abnormal level (an equal or higher one replaces).
    pub fn refuses(&self, skill: &crate::model::skill::Skill) -> bool {
        self.rival_of(skill)
            .is_some_and(|held| skill.abnormal_level < held.abnormal_level)
    }

    /// Clear `buff`'s slot for it: drop the buff it replaces and return true,
    /// or return false when the slot holder outranks it (the buff is refused).
    pub fn make_room_for(&mut self, buff: &crate::model::skill::active_buff::ActiveBuff) -> bool {
        let Some(i) = self.slot_holder(buff.skill_id, &buff.abnormal_type) else {
            return true;
        };
        if buff.abnormal_level < self.0[i].abnormal_level {
            return false;
        }
        self.0.remove(i);
        true
    }

    /// The skills that a new effect removes: the one in its place, and then the oldest
    /// buffs or songs while all `max_held` places are taken. Do not call it for an effect
    /// that is refused.
    ///
    /// For example, there are 2 places and Might and Shield are active. A stronger Might
    /// replaces only Might. Haste also removes Might, because it is the oldest.
    pub fn displaced_by(
        &self,
        skill_id: i32,
        abnormal_type: &str,
        slot: BuffSlot,
        max_held: usize,
    ) -> Vec<i32> {
        let holder = self.slot_holder(skill_id, abnormal_type);
        let mut displaced: Vec<i32> = holder.map(|i| self.0[i].skill_id).into_iter().collect();
        if slot == BuffSlot::Uncapped {
            return displaced;
        }
        let others = || {
            self.0
                .iter()
                .enumerate()
                .filter(|&(i, held)| held.takes_a_place() && Some(i) != holder)
                .map(|(_, held)| held)
        };
        let to_free = (others().count() + 1).saturating_sub(max_held);
        displaced.extend(others().take(to_free).map(|held| held.skill_id));
        displaced
    }
}
