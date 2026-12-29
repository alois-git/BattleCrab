//! Summons, servitors, cubics and the pet-side effects.

use super::super::value_at;
use super::effect::Cx;
use crate::model::skill;

pub(super) fn build(cx: &Cx<'_>) -> Option<Vec<skill::effects::SkillEffect>> {
    let &Cx {
        xml_name,
        params,
        level,
        ..
    } = cx;
    let param = |key: &str| cx.param(key);

    Some(match xml_name.as_str() {
        // Places a symbol on the ground, such as Symbol of Noise (455) or Day of Doom
        // (1422).
        "SummonNpc" => vec![skill::effects::SkillEffect::SummonNpc {
            npc_id: param("npcId").unwrap_or(0.0) as i32,
            npc_count: param("npcCount").unwrap_or(1.0) as i32,
            despawn_delay: param("despawnDelay").unwrap_or(0.0) as i32,
        }],
        // Without a valid `npcId` there is no effect.
        "Summon" => {
            let npc_id = cx.int_param("npcId", 0);
            if npc_id == 0 {
                Vec::new()
            } else {
                vec![skill::effects::SkillEffect::Summon {
                    npc_id,
                    life_time: cx.int_param("lifeTime", 0),
                    consume_item_id: cx.int_param("consumeItemId", 0),
                    consume_item_count: cx.int_param("consumeItemCount", 1) as i64,
                    owner_exp_share: param("expMultiplier").unwrap_or(1.0),
                }]
            }
        }
        "SummonPet" => vec![skill::effects::SkillEffect::SummonPet],
        "SummonCubic" => vec![skill::effects::SkillEffect::SummonCubic {
            cubic_id: param("cubicId").unwrap_or(-1.0) as i32,
            // Without `cubicLvl` the cubic has the level of the skill.
            cubic_level: cx.int_param("cubicLvl", level),
            chances: skill::effects::CubicChances {
                attack: cx.int_param("cubicSkillChance", 0),
                heal: [
                    cx.int_param("cubicSkill1Chance", 0),
                    cx.int_param("cubicSkill2Chance", 0),
                    cx.int_param("cubicSkill3Chance", 0),
                ],
            },
        }],
        // A negative chance means always, which Erase relies on.
        "Unsummon" => vec![skill::effects::SkillEffect::Unsummon {
            chance: param("chance").unwrap_or(-1.0) as i32,
        }],
        // The item that the summoned player pays for Summon Friend. Skills of monsters have
        // none.
        "CallPc" => vec![skill::effects::SkillEffect::CallPc {
            item_id: cx.int_param("itemId", 0),
            item_count: value_at(params, "itemCount", level)
                .and_then(|v| v.parse().ok())
                .unwrap_or(0),
        }],
        "CallParty" => vec![skill::effects::SkillEffect::CallParty],
        "ImmobilePetBuff" => vec![skill::effects::SkillEffect::ImmobilePetBuff],
        "Grow" => vec![skill::effects::SkillEffect::Grow],
        _ => return None,
    })
}
