//! What a creature knows and what is currently on it: the skill book, its
//! enchant/clan/option overlays, hennas, reuses and active buffs.

use bevy_ecs::component::Component;
use std::collections::HashMap;

use crate::model::skill::BuffSlot;

/// Known skills (skill_id → level), loaded from `character_skills` (or the
/// class's autoGet initial set at creation). Player-only.
#[derive(Component, Debug, Clone, Default)]
pub struct SkillBook(pub HashMap<i32, i32>);

/// The enchant sub-level per skill id (0/absent = unenchanted) — Java keeps
/// this on the `Skill` instance itself (`getSubLevel()`); the port's book is
/// (id → level), so the routes live in a parallel map. Persisted in the same
/// `character_skills` rows (`skill_sub_level`), banked per class index on a
/// subclass switch like the book. PLAN_G19_SKILL_ENCHANT.md.
#[derive(Component, Debug, Clone, Default)]
pub struct SkillEnchants(pub HashMap<i32, i32>);

/// CT_0 `Player._learningClass`: the class whose skills the trainer window last
/// listed (`Folk.showSkillList`), which `RequestAcquireSkill(Info)` learn
/// from. Absent means the player's own class. Only `AltGameSkillLearn` lets it
/// differ from the own class. Transient.
#[derive(Component, Debug, Clone, Copy)]
pub struct LearningClass(pub i32);

/// Clan skills currently granted to this member (skill_id → level), Java's
/// `Player.addSkill(clanSkill, false)` set. **Transient** — re-derived from the
/// clan on every login (see `game_loop::clans::apply_clan_skills`) and never
/// written to `character_skills` (Java passes `store=false`). Kept separate from
/// [`SkillBook`] both to preserve that no-persist contract and so leaving/
/// dispersing the clan strips exactly these. Folded into the `SkillList` packet
/// alongside the skill book. Player-only.
#[derive(Component, Debug, Clone, Default)]
pub struct ClanSkills(pub HashMap<i32, i32>);

/// Active and passive skills granted by the **augment options** on
/// currently-equipped items (skill_id → level), Java's `Options.apply` → `addSkill(skill, false)`
/// set.
///
/// **Transient**, for the same reason [`ClanSkills`] is: Java's `store = false`
/// never reaches `character_skills`, and this port persists the whole
/// [`SkillBook`] — so an option skill kept there would survive the item being
/// unequipped and re-arm on every login with nothing equipped to explain it.
/// Re-derived from the equipped items on each equip/unequip. Folded into the
/// `SkillList` packet and into the cast path's known-skill lookup, which is what
/// makes an augment active actually castable. Player-only.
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

/// Augment **activation** skills — Java `Creature._triggerSkills`, a map keyed
/// by the triggered skill's id (so re-adding the same skill replaces rather
/// than stacks, and one option's removal takes exactly one entry).
///
/// Populated by `Options.apply`/`remove` from `<attack_skill>`,
/// `<magic_skill>` and `<critical_skill>`; read on every landed auto-attack and
/// every finished cast. Transient like [`OptionSkills`]. Player-only.
#[derive(Component, Debug, Clone, Default)]
pub struct OptionTriggers(pub HashMap<i32, crate::data::option_data::OptionTrigger>);

/// The player's three worn henna dyes (Java `Player._henna[3]`), by slot →
/// dye id. Loaded from `character_hennas`, persisted in the store transaction.
/// The dyes' base-stat bonuses are folded into [`super::stats::BaseStats`] (recomputed on
/// add/remove); this component holds only the slot assignments. Player-only.
#[derive(Component, Debug, Clone, Default)]
pub struct HennaSlots(pub [Option<i32>; 3]);

impl HennaSlots {
    /// Number of filled slots (Java `3 - getHennaEmptySlots()` counts these).
    pub fn worn(&self) -> usize {
        self.0.iter().filter(|s| s.is_some()).count()
    }

    /// The worn dye ids in slot order.
    pub fn dye_ids(&self) -> impl Iterator<Item = i32> + '_ {
        self.0.iter().filter_map(|s| *s)
    }
}

/// Live cooldowns (Java `_reuseTimeStampsSkills` + `_disabledSkills`,
/// unified), keyed by `Skill::reuse_key()`. Checked lazily — no expiry tasks.
/// Persisted across relog via `character_skills_save` (Java `storeEffect`/
/// `restoreEffects`, reuse half; gated by `StoreSkillCooltime`) — see
/// `db::SkillReuseRow` + `PlayerData::restore_reuses`. Buff restore (the
/// `restore_type = 0` half) is still deferred.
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

/// Active buffs/debuffs (Java `EffectList`). Expiry is driven by the
/// `Scheduler` (`ScheduledTask::BuffExpire`), not by anything here.
#[derive(Component, Debug, Clone, Default)]
pub struct Buffs(pub Vec<crate::model::skill::active_buff::ActiveBuff>);

impl Buffs {
    /// Java `EffectList.addActive` stacking, shared by players and NPCs: a buff
    /// with no abnormal type shares its slot only with the same skill id, a
    /// typed one with any buff of the same abnormal type.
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

    /// The skill ids of the effects a landing one pushes out: the one holding
    /// its slot, then, for a buff, a song or a dance, the oldest of these while
    /// the `max_held` places are all taken. Call it only for an effect that is
    /// not refused.
    ///
    /// Example: with 2 places and `[Might, Shield]` up, a level-3 Might
    /// displaces `[Might]` (its slot frees one place), while Haste displaces
    /// `[Might]` as the oldest.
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
