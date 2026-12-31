//! Sorts the active skills of each NPC by how the AI uses them.
//!
//! The AI goes through these groups in order: heal, buff, immobilize, mute, short range,
//! long range, general. Sorting them at load saves work, because the AI runs every second.
//!
//! A skill with several effects belongs to the first kind that fits, so the order of the
//! checks matters. An attack that also stuns counts as an attack.

use std::collections::HashMap;

use crate::model::skill::effects::SkillEffect;
use crate::model::skill::target::OperateType;

use super::npc_data::NpcData;
use super::skill_data::SkillData;

/// What the AI uses a skill for. See [`crate::game_loop::npc::cast`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum AiSkillScope {
    Buff,
    Debuff,
    Negative,
    Attack,
    Immobilize,
    Heal,
    Res,
    /// "Chance of trouble": mutes and debuffs that can interrupt a target's cast.
    Cot,
    Universal,
    LongRange,
    ShortRange,
    General,
    Suicide,
}

/// The skills of one NPC as `(id, level)`, by use.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct NpcAiSkills {
    buckets: HashMap<AiSkillScope, Vec<(i32, i32)>>,
}

impl NpcAiSkills {
    pub fn get(&self, scope: AiSkillScope) -> &[(i32, i32)] {
        self.buckets.get(&scope).map_or(&[], Vec::as_slice)
    }

    pub fn is_empty(&self) -> bool {
        self.buckets.is_empty()
    }

    pub fn remove(&mut self, skills: &[(i32, i32)]) {
        if skills.is_empty() {
            return;
        }
        for bucket in self.buckets.values_mut() {
            bucket.retain(|skill| !skills.contains(skill));
        }
    }

    fn push(&mut self, scope: AiSkillScope, skill: (i32, i32)) {
        self.buckets.entry(scope).or_default().push(skill);
    }
}

/// The skills of each monster by NPC id. Monsters with only passive skills, which are most
/// of them, have no entry.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct NpcAiSkillIndex {
    by_npc: HashMap<i32, NpcAiSkills>,
}

impl NpcAiSkillIndex {
    pub fn build(npc_data: &NpcData, skill_data: &SkillData) -> Self {
        let mut by_npc = HashMap::new();
        for template in npc_data.all() {
            let mut ai = NpcAiSkills::default();
            for &(skill_id, level) in &template.skill_list {
                let Some(skill) = skill_data.get(skill_id, level) else {
                    continue;
                };
                if skill.operate_type == OperateType::Passive {
                    continue;
                }
                for scope in classify(skill) {
                    ai.push(scope, (skill_id, level));
                }
            }
            if !ai.is_empty() {
                by_npc.insert(template.id, ai);
            }
        }
        Self { by_npc }
    }

    pub fn get(&self, npc_id: i32) -> Option<&NpcAiSkills> {
        self.by_npc.get(&npc_id)
    }

    /// Number of templates with at least one AI-usable skill (for the boot log
    /// and the coverage test).
    pub fn len(&self) -> usize {
        self.by_npc.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_npc.is_empty()
    }
}

/// The groups that the skill belongs to. The first check that fits wins, so their order
/// matters.
fn classify(skill: &crate::model::skill::Skill) -> Vec<AiSkillScope> {
    use AiSkillScope as S;

    // A suicide attack has no other use. The Hall Keeper Suicidal Soldier (18333) of the
    // Four Sepulchers has one.
    if skill.is_suicide_attack {
        return vec![S::Suicide];
    }
    let mut scopes = vec![S::General];

    // Skills up to 150 count as short range.
    let range_scope = if skill.cast_range <= 150 {
        S::ShortRange
    } else {
        S::LongRange
    };

    let has =
        |e: &[fn(&SkillEffect) -> bool]| skill.effects.iter().any(|se| e.iter().any(|f| f(se)));

    if skill.is_continuous {
        if !skill.is_debuff {
            scopes.push(S::Buff);
        } else {
            scopes.push(S::Debuff);
            scopes.push(S::Cot);
            scopes.push(range_scope);
        }
    } else if has(&[is_dispel]) {
        scopes.push(S::Negative);
        scopes.push(range_scope);
    } else if has(&[is_heal]) {
        scopes.push(S::Heal);
    } else if has(&[is_attack]) {
        scopes.push(S::Attack);
        scopes.push(S::Universal);
        scopes.push(range_scope);
    } else if has(&[is_block_actions, is_root]) {
        scopes.push(S::Immobilize);
        scopes.push(range_scope);
    } else if has(&[is_mute]) {
        scopes.push(S::Cot);
        scopes.push(range_scope);
    } else if has(&[is_dot]) {
        scopes.push(range_scope);
    } else {
        scopes.push(S::Universal);
    }

    scopes
}

fn is_dispel(e: &SkillEffect) -> bool {
    matches!(
        e,
        SkillEffect::DispelBySlot { .. } | SkillEffect::DispelBySlotProbability { .. }
    )
}
fn is_heal(e: &SkillEffect) -> bool {
    matches!(
        e,
        SkillEffect::Heal { .. } | SkillEffect::HealOverTime { .. }
    )
}
fn is_attack(e: &SkillEffect) -> bool {
    matches!(
        e,
        SkillEffect::PhysicalAttack { .. }
            | SkillEffect::MagicalAttack { .. }
            | SkillEffect::MagicalAttackByDistance { .. }
            | SkillEffect::HpDrain { .. }
            | SkillEffect::Blow { .. }
    )
}
fn is_block_actions(e: &SkillEffect) -> bool {
    matches!(e, SkillEffect::BlockActions { .. })
}
fn is_root(e: &SkillEffect) -> bool {
    matches!(e, SkillEffect::Root)
}
fn is_mute(e: &SkillEffect) -> bool {
    matches!(e, SkillEffect::Mute | SkillEffect::PhysicalMute)
}
fn is_dot(e: &SkillEffect) -> bool {
    matches!(
        e,
        SkillEffect::DamOverTime { .. } | SkillEffect::ManaDamOverTime { .. }
    )
}
